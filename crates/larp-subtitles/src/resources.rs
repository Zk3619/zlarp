use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::{
    CompactIndex,
    police::{DctTemplates, PoliceMetadata, PoliceResetRecognizer, SpectralTemplates},
    sqlite::{Database, Value, integer, real, text},
};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct EngineConfig {
    pub rate: u32,
    pub density: f32,
    pub window: f32,
    pub interval: f32,
    pub warmup: f32,
    pub min_votes: u32,
    pub margin: f32,
    pub max_postings: u32,
    pub fresh: f32,
    pub coast: f32,
    pub silence_db: f32,
    pub confirm: u32,
    pub jump: f32,
    pub slew: f32,
    pub track_votes: u32,
    pub track_error: f32,
    pub track_memory: f32,
    pub overlap_density: f32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            rate: 11025,
            density: 70.0,
            window: 2.35,
            interval: 0.5,
            warmup: 1.5,
            // Veyra's native streaming engine calls new_session(min_votes=6)
            // (stream_native.py / stream_provider.py). Match that budget so
            // the packed32 indexes read by this crate use the same threshold.
            min_votes: 6,
            margin: 1.55,
            max_postings: 240,
            fresh: 0.6,
            coast: 0.8,
            silence_db: -65.0,
            confirm: 2,
            jump: 0.65,
            slew: 0.07,
            track_votes: 5,
            track_error: 0.24,
            track_memory: 2.0,
            overlap_density: 140.0,
        }
    }
}

impl EngineConfig {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            (6000..=48000).contains(&self.rate),
            "resource sample rate must be 6000..48000 Hz"
        );
        ensure!(
            self.interval > 0.0
                && self.interval <= self.warmup
                && self.warmup <= self.window
                && self.window <= 12.0,
            "resource interval/warmup/window values are inconsistent"
        );
        ensure!(
            self.density > 0.0 && self.min_votes >= 2 && self.margin > 1.0 && self.max_postings > 0,
            "resource fingerprint matching values are invalid"
        );
        ensure!(
            self.fresh > 0.0 && self.fresh <= self.window && self.coast >= self.fresh,
            "resource cue timing values are invalid"
        );
        ensure!(
            self.confirm > 0
                && self.track_votes >= 3
                && self.track_error > 0.0
                && self.track_error <= self.jump
                && self.track_memory >= self.interval
                && self.silence_db < 0.0
                && self.slew > 0.0
                && self.slew <= self.jump
                && (0.0..=300.0).contains(&self.overlap_density),
            "resource tracking values are invalid"
        );
        Ok(())
    }

    pub fn signature(&self) -> String {
        format!("[1, {}, {}, 512, 256]", self.rate, self.density)
    }
}

#[derive(Clone, Debug)]
pub struct Resource {
    pub id: String,
    pub backend: String,
    pub root: PathBuf,
    pub database: PathBuf,
    pub subtitles: Option<PathBuf>,
    pub index: Option<PathBuf>,
    pub conversations: Option<PathBuf>,
    pub priority: i32,
    pub revision: String,
    pub track_index: Option<PathBuf>,
    pub templates: Option<PathBuf>,
    pub spectral_templates: Option<PathBuf>,
    pub police_metadata: Option<PathBuf>,
    pub police_reset_audio: Option<PathBuf>,
    pub config: EngineConfig,
}

#[derive(Debug, Deserialize)]
struct ManifestDocument {
    version: u32,
    resources: Vec<ManifestRow>,
}
#[derive(Debug, Deserialize)]
struct ManifestRow {
    id: String,
    #[serde(default = "enabled_by_default")]
    enabled: bool,
    #[serde(default = "landmark_backend")]
    backend: String,
    database: String,
    subtitles: Option<serde_json::Value>,
    index: Option<String>,
    conversations: Option<String>,
    #[serde(default)]
    priority: i32,
    #[serde(default)]
    revision: String,
    track_index: Option<String>,
    templates: Option<String>,
    spectral_templates: Option<String>,
    police_metadata: Option<String>,
    police_reset_audio: Option<String>,
    config: Option<serde_json::Value>,
}
fn enabled_by_default() -> bool {
    true
}
fn landmark_backend() -> String {
    "landmark".to_owned()
}

#[derive(Clone, Debug)]
pub struct ResourceManifest {
    pub resources: Vec<Resource>,
}

impl ResourceManifest {
    pub fn load(directory: &Path, language: &str) -> Result<Self> {
        let manifest_path = directory.join("resources.json");
        let document: ManifestDocument = serde_json::from_slice(
            &fs::read(&manifest_path)
                .with_context(|| format!("reading {}", manifest_path.display()))?,
        )
        .with_context(|| format!("parsing {}", manifest_path.display()))?;
        ensure!(
            document.version == 1,
            "GameSub resources.json must have version=1"
        );
        let mut ids = std::collections::HashSet::new();
        let mut resources = Vec::new();
        for row in document.resources.into_iter().filter(|r| r.enabled) {
            ensure!(
                !row.id.trim().is_empty() && ids.insert(row.id.clone()),
                "GameSub resource IDs must be unique and nonempty"
            );
            ensure!(
                matches!(
                    row.backend.as_str(),
                    "landmark" | "compact" | "police_target" | "police_unified"
                ),
                "unsupported GameSub backend '{}'",
                row.backend
            );
            let resolve = |value: &str| manifest_path.parent().unwrap_or(directory).join(value);
            let database = resolve(&row.database);
            ensure!(
                database.is_file(),
                "{} is missing metadata database {}",
                row.id,
                database.display()
            );
            let subtitles = row
                .subtitles
                .as_ref()
                .and_then(|v| choose_language(v, language))
                .map(resolve);
            if let Some(path) = &subtitles {
                ensure!(
                    path.is_file(),
                    "{} is missing subtitle database {}",
                    row.id,
                    path.display()
                );
            }
            let index = row.index.as_deref().map(resolve);
            if let Some(path) = &index {
                let suffix = path.file_name().unwrap_or_default().to_string_lossy();
                if suffix.ends_with(".index.json") {
                    let base = suffix.trim_end_matches("index.json");
                    for ext in ["counts.npy", "offsets.npy", "packed.npy"] {
                        let companion = path.with_file_name(format!("{base}{ext}"));
                        ensure!(
                            companion.is_file(),
                            "{} is missing posting array {}",
                            row.id,
                            companion.display()
                        );
                    }
                }
            }
            let track_index = row.track_index.as_deref().map(resolve);
            if let Some(path) = &track_index {
                let suffix = path.file_name().unwrap_or_default().to_string_lossy();
                let base = suffix.trim_end_matches("index.json");
                for ext in ["offsets.npy", "packed.npy"] {
                    let companion = path.with_file_name(format!("{base}{ext}"));
                    ensure!(
                        companion.is_file(),
                        "{} is missing track posting array {}",
                        row.id,
                        companion.display()
                    );
                }
            }
            let templates = row.templates.as_deref().map(resolve);
            let spectral_templates = row.spectral_templates.as_deref().map(resolve);
            for (label, path) in [
                ("DCT templates", templates.as_ref()),
                ("spectral templates", spectral_templates.as_ref()),
            ] {
                if let Some(path) = path {
                    ensure!(
                        path.is_file(),
                        "{} is missing {} metadata {}",
                        row.id,
                        label,
                        path.display()
                    );
                    let file = path.file_name().unwrap_or_default().to_string_lossy();
                    let prefix = file.trim_end_matches("templates.json");
                    for ext in ["entries.npy", "packets.bin"] {
                        let companion = path.with_file_name(format!("{prefix}{ext}"));
                        ensure!(
                            companion.is_file(),
                            "{} is missing {} data {}",
                            row.id,
                            label,
                            companion.display()
                        );
                    }
                }
            }
            let police_metadata = row.police_metadata.as_deref().map(resolve);
            if let Some(path) = &police_metadata {
                ensure!(
                    path.is_file(),
                    "{} is missing police metadata {}",
                    row.id,
                    path.display()
                );
            }
            let police_reset_audio = row.police_reset_audio.as_deref().map(resolve);
            if let Some(path) = &police_reset_audio {
                ensure!(
                    path.is_file(),
                    "{} is missing police reset audio {}",
                    row.id,
                    path.display()
                );
            }
            let conversations = row.conversations.as_deref().map(resolve);
            if let Some(path) = &conversations {
                ensure!(
                    path.is_file(),
                    "{} is missing conversation catalog {}",
                    row.id,
                    path.display()
                );
            }
            let mut config = match row.config {
                Some(serde_json::Value::String(path)) => serde_json::from_slice::<EngineConfig>(
                    &fs::read(resolve(&path))
                        .with_context(|| format!("reading engine config for {}", row.id))?,
                )?,
                Some(value) => serde_json::from_value(value)?,
                None => EngineConfig::default(),
            };
            // The full package's per-channel engine files are authoritative.
            let engine = directory.join(&row.id).join("engine.json");
            if engine.is_file() {
                config = serde_json::from_slice(&fs::read(engine)?)?;
            }
            config.validate()?;
            resources.push(Resource {
                id: row.id,
                backend: row.backend,
                root: directory.to_owned(),
                database,
                subtitles,
                index,
                conversations,
                priority: row.priority,
                revision: row.revision,
                track_index,
                templates,
                spectral_templates,
                police_metadata,
                police_reset_audio,
                config,
            });
        }
        ensure!(
            !resources.is_empty() && resources.len() <= 8,
            "enable between one and eight GameSub resources"
        );
        Ok(Self { resources })
    }
}

fn choose_language<'a>(value: &'a serde_json::Value, language: &str) -> Option<&'a str> {
    match value {
        serde_json::Value::String(path) => Some(path),
        serde_json::Value::Object(paths) => paths
            .get(language)
            .or_else(|| paths.get("default"))?
            .as_str(),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Track {
    pub number: u32,
    pub audio_id: String,
    pub title: String,
    pub duration: f64,
    pub info: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub source: String,
    pub translation: String,
    pub speaker: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LyricLine {
    pub index: usize,
    pub start: f64,
    pub end: f64,
    pub source: String,
    pub translation: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MusicSnapshot {
    pub title: String,
    pub artist: String,
    pub instrumental: bool,
    pub current_index: Option<usize>,
    pub cues: Vec<LyricLine>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConversationSlot {
    pub number: u32,
    pub role: String,
    pub contexts: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConversationClip {
    pub context: String,
    pub voice: String,
    pub acoustic_id: String,
}

#[derive(Clone, Debug)]
pub struct ConversationPlacement {
    pub topic: String,
    pub position: usize,
    pub role: String,
    pub voice: String,
}

#[derive(Clone, Debug)]
pub struct ConversationCatalog {
    pub clips: HashMap<String, ConversationClip>,
    pub acoustic_aliases: HashMap<String, Vec<String>>,
    pub topics: HashMap<String, Vec<ConversationSlot>>,
    pub placements: HashMap<String, Vec<ConversationPlacement>>,
    pub clip_placements: HashMap<String, Vec<ConversationPlacement>>,
    pub contexts: HashMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct ConversationDocument {
    version: u32,
    resource_id: String,
    audio_revision: String,
    topics: Vec<ConversationTopic>,
    clips: HashMap<String, ConversationClip>,
}

#[derive(Deserialize)]
struct ConversationTopic {
    id: String,
    slots: Vec<ConversationSlot>,
}

impl ConversationCatalog {
    fn load(
        path: &Path,
        resource_id: &str,
        metadata_path: &Path,
        tracks: &[Track],
    ) -> Result<Self> {
        let document: ConversationDocument = serde_json::from_slice(&fs::read(path)?)
            .with_context(|| format!("parsing NPC conversation catalog {}", path.display()))?;
        ensure!(
            document.version == 1,
            "unsupported NPC conversation catalog version"
        );
        ensure!(
            document.resource_id == resource_id,
            "NPC conversation resource_id mismatch"
        );
        let metadata = read_meta(metadata_path)?;
        ensure!(
            metadata.get("audio_revision") == Some(&document.audio_revision),
            "NPC conversation audio_revision mismatch"
        );
        let ids: std::collections::HashSet<_> =
            tracks.iter().map(|track| track.audio_id.as_str()).collect();
        ensure!(
            document.clips.len() == ids.len()
                && document.clips.keys().all(|id| ids.contains(id.as_str())),
            "NPC conversation clip IDs do not exactly cover the audio tracks"
        );
        let mut acoustic_aliases = HashMap::<String, Vec<String>>::new();
        for (audio_id, clip) in &document.clips {
            ensure!(
                !clip.context.is_empty() && !clip.voice.is_empty(),
                "NPC conversation clip has empty context or voice"
            );
            ensure!(
                ids.contains(clip.acoustic_id.as_str()),
                "NPC conversation references an unknown acoustic alias"
            );
            acoustic_aliases
                .entry(clip.acoustic_id.clone())
                .or_default()
                .push(audio_id.clone());
        }
        for aliases in acoustic_aliases.values_mut() {
            aliases.sort();
        }
        let mut topics = HashMap::new();
        for topic in document.topics {
            ensure!(
                !topic.id.is_empty() && !topic.slots.is_empty(),
                "NPC conversation topic is empty"
            );
            ensure!(
                topic
                    .slots
                    .iter()
                    .enumerate()
                    .all(|(i, slot)| slot.number == i as u32 + 1),
                "NPC conversation slots must be consecutive starting at one"
            );
            ensure!(
                topics.insert(topic.id, topic.slots).is_none(),
                "duplicate NPC conversation topic"
            );
        }
        let mut contexts = HashMap::<String, Vec<String>>::new();
        for (audio_id, clip) in &document.clips {
            contexts
                .entry(clip.context.clone())
                .or_default()
                .push(audio_id.clone());
        }
        let mut placements = HashMap::<String, Vec<ConversationPlacement>>::new();
        let mut clip_placements = HashMap::<String, Vec<ConversationPlacement>>::new();
        for (topic, slots) in &topics {
            for (position, slot) in slots.iter().enumerate() {
                for context in &slot.contexts {
                    for audio_id in contexts.get(context).into_iter().flatten() {
                        let clip = &document.clips[audio_id];
                        let placement = ConversationPlacement {
                            topic: topic.clone(),
                            position,
                            role: slot.role.clone(),
                            voice: clip.voice.clone(),
                        };
                        placements
                            .entry(clip.acoustic_id.clone())
                            .or_default()
                            .push(placement.clone());
                        clip_placements
                            .entry(audio_id.clone())
                            .or_default()
                            .push(placement);
                    }
                }
            }
        }
        Ok(Self {
            clips: document.clips,
            acoustic_aliases,
            topics,
            placements,
            clip_placements,
            contexts,
        })
    }

    pub fn consensus(
        &self,
        ids: &[String],
        cues: &HashMap<String, Vec<Cue>>,
        tracks: &[Track],
    ) -> Option<String> {
        let mut candidates = ids.to_vec();
        candidates.sort_by_key(|id| {
            tracks
                .iter()
                .find(|track| &track.audio_id == id)
                .map(|track| (track.title.clone(), id.clone()))
        });
        candidates.dedup();
        if candidates.is_empty() {
            return None;
        }
        let key = |id: &str| {
            let rows = cues.get(id)?;
            if rows.is_empty()
                || rows
                    .iter()
                    .any(|cue| cue.source.trim().is_empty() || cue.translation.trim().is_empty())
            {
                return None;
            }
            Some((
                text_key(
                    &rows
                        .iter()
                        .map(|cue| cue.source.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
                text_key(
                    &rows
                        .iter()
                        .map(|cue| cue.translation.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
            ))
        };
        let expected = key(&candidates[0])?;
        candidates
            .iter()
            .all(|id| key(id).as_ref() == Some(&expected))
            .then(|| candidates[candidates.len() / 2].clone())
    }
}

fn text_key(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

pub struct Library {
    pub resource: Resource,
    pub index: Option<CompactIndex>,
    pub tracks: Vec<Track>,
    pub cues: HashMap<String, Vec<Cue>>,
    pub conversations: Option<ConversationCatalog>,
    pub police_metadata: Option<PoliceMetadata>,
    pub police_reset: Option<PoliceResetRecognizer>,
    pub police_dct: Option<DctTemplates>,
    pub police_spectral: Option<SpectralTemplates>,
    by_id: HashMap<String, usize>,
}

impl Library {
    pub fn open(resource: Resource) -> Result<Self> {
        let tracks = read_tracks(&resource.database, resource.id == "music")?;
        ensure!(
            !tracks.is_empty(),
            "GameSub resource '{}' contains no tracks",
            resource.id
        );
        let by_id: HashMap<_, _> = tracks
            .iter()
            .enumerate()
            .map(|(i, t)| (t.audio_id.clone(), i))
            .collect();
        // Resource releases can keep the `landmark` backend label for legacy
        // clients while publishing the newer compact posting index. The file
        // declaration is authoritative: load an index whenever one is named.
        let index = resource
            .index
            .as_ref()
            .map(|path| {
                CompactIndex::open(
                    path,
                    &resource.database,
                    &resource.config.signature(),
                    resource.config.max_postings,
                )
            })
            .transpose()?;
        let cues = if let Some(path) = resource.subtitles.as_ref() {
            read_cues(path, &resource.id, &resource.database)?
        } else {
            HashMap::new()
        };
        let conversations = resource
            .conversations
            .as_deref()
            .map(|path| ConversationCatalog::load(path, &resource.id, &resource.database, &tracks))
            .transpose()?;
        let police_metadata = resource
            .police_metadata
            .as_deref()
            .map(PoliceMetadata::open)
            .transpose()?;
        let police_reset = resource
            .police_reset_audio
            .as_deref()
            .map(PoliceResetRecognizer::open)
            .transpose()?;
        let police_dct = resource
            .templates
            .as_deref()
            .map(|path| {
                DctTemplates::open(
                    path,
                    &resource.id,
                    &resource.revision,
                    &resource.config.signature(),
                )
            })
            .transpose()?;
        let police_spectral = resource
            .spectral_templates
            .as_deref()
            .map(|path| {
                SpectralTemplates::open(
                    path,
                    &resource.id,
                    &resource.revision,
                    &resource.config.signature(),
                )
            })
            .transpose()?;
        Ok(Self {
            resource,
            index,
            tracks,
            cues,
            conversations,
            police_metadata,
            police_reset,
            police_dct,
            police_spectral,
            by_id,
        })
    }

    pub fn conversation_consensus(&self, track_numbers: &[u32]) -> Option<String> {
        let catalog = self.conversations.as_ref()?;
        let ids = track_numbers
            .iter()
            .filter_map(|number| self.tracks.iter().find(|track| track.number == *number))
            .map(|track| track.audio_id.clone())
            .collect::<Vec<_>>();
        catalog.consensus(&ids, &self.cues, &self.tracks)
    }

    pub fn conversation_text_consensus(&self, ids: &[String]) -> Option<String> {
        self.conversations
            .as_ref()?
            .consensus(ids, &self.cues, &self.tracks)
    }

    pub fn track(&self, audio_id: &str) -> Option<&Track> {
        self.by_id.get(audio_id).map(|&i| &self.tracks[i])
    }

    pub fn cue_at(&self, audio_id: &str, seconds: f64) -> Option<&Cue> {
        let cues = self.cues.get(audio_id)?;
        let after = cues.partition_point(|cue| cue.start <= seconds);
        cues[..after].iter().rev().find(|cue| seconds < cue.end)
    }

    /// Reproduce Veyra's bounded lyric window, including the adjacent lines
    /// shown while an instrumental gap is playing.
    pub fn music_snapshot(&self, audio_id: &str, seconds: f64) -> Option<MusicSnapshot> {
        let track = self.track(audio_id)?;
        let info: serde_json::Value = serde_json::from_str(track.info.as_deref()?).ok()?;
        let categories = info.get("categories")?.as_array()?;
        if !categories
            .iter()
            .any(|value| value.as_str() == Some("music"))
        {
            return None;
        }
        let title = info.get("title")?.as_str()?.trim();
        if title.is_empty() {
            return None;
        }
        let artist = info
            .get("artist")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .trim();
        let rows = self
            .cues
            .get(audio_id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let following = rows.partition_point(|cue| cue.start <= seconds);
        let has_text =
            |cue: &Cue| !cue.source.trim().is_empty() || !cue.translation.trim().is_empty();
        let current = (0..following)
            .rev()
            .find(|&i| seconds < rows[i].end && has_text(&rows[i]));
        let indices: Vec<usize> = if let Some(i) = current {
            (i.saturating_sub(1)..(i + 2).min(rows.len())).collect()
        } else {
            let before = (0..following).rev().find(|&i| has_text(&rows[i]));
            let after = (following..rows.len()).find(|&i| has_text(&rows[i]));
            [before, after].into_iter().flatten().collect()
        };
        let cues = indices
            .into_iter()
            .map(|i| {
                let cue = &rows[i];
                LyricLine {
                    index: i,
                    start: cue.start,
                    end: cue.end,
                    source: cue.source.clone(),
                    translation: cue.translation.clone(),
                }
            })
            .collect();
        Some(MusicSnapshot {
            title: title.to_owned(),
            artist: artist.to_owned(),
            instrumental: info
                .get("instrumental")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
            current_index: current,
            cues,
        })
    }
}

fn read_tracks(path: &Path, retain_info: bool) -> Result<Vec<Track>> {
    let mut db = Database::open(path)?;
    let rows = db.table("tracks")?;
    let mut tracks = Vec::with_capacity(rows.len());
    for row in rows {
        // Database::table prepends the SQLite rowid. SQLite may keep a NULL
        // placeholder for Veyra's `n INTEGER PRIMARY KEY` in the record body.
        ensure!(
            row.len() >= 5,
            "track row has too few fields in {}",
            path.display()
        );
        let shift = usize::from(matches!(row.get(1), Some(Value::Null)));
        let number = integer(&row[0]).context("track rowid is not an integer")?;
        let id = string(&row[1 + shift]).context("track id is not text")?;
        let title = string(&row[2 + shift]).context("track title is not text")?;
        let duration = real(&row[3 + shift]).context("track duration is not numeric")?;
        ensure!(
            number >= 0 && duration.is_finite() && duration >= 0.0,
            "invalid track row in {}",
            path.display()
        );
        tracks.push(Track {
            number: number as u32,
            audio_id: id,
            title,
            duration,
            info: retain_info
                .then(|| {
                    row.get(4 + shift)
                        .and_then(|value| text(value))
                        .map(str::to_owned)
                })
                .flatten(),
        });
    }
    tracks.sort_by_key(|track| track.number);
    Ok(tracks)
}

fn read_cues(
    path: &Path,
    resource_id: &str,
    metadata_path: &Path,
) -> Result<HashMap<String, Vec<Cue>>> {
    let metadata = read_meta(metadata_path)?;
    let mut db = Database::open(path)?;
    let subtitle_meta = read_meta_from(&mut db)?;
    ensure!(
        subtitle_meta
            .get("resource_id")
            .is_some_and(|s| s == resource_id),
        "subtitle resource_id does not match fingerprint database"
    );
    ensure!(
        subtitle_meta.get("audio_revision") == metadata.get("audio_revision"),
        "subtitle audio_revision does not match fingerprint database"
    );
    let rows = db.table("subtitle_cue")?;
    let mut cues: HashMap<String, Vec<Cue>> = HashMap::new();
    for row in rows {
        ensure!(
            row.len() >= 7,
            "subtitle cue row has too few fields in {}",
            path.display()
        );
        let id = string(&row[1])?;
        let start = real(&row[2]).context("cue start is not numeric")?;
        let end = real(&row[3]).context("cue end is not numeric")?;
        let source = optional_string(&row[4]);
        let translation = optional_string(&row[5]);
        let speaker = optional_string(&row[6]);
        ensure!(
            start.is_finite() && end.is_finite() && start >= 0.0 && end > start,
            "invalid subtitle cue in {}",
            path.display()
        );
        cues.entry(id).or_default().push(Cue {
            start,
            end,
            source,
            translation,
            speaker,
        });
    }
    for list in cues.values_mut() {
        list.sort_by(|a, b| a.start.total_cmp(&b.start));
    }
    Ok(cues)
}

fn read_meta(path: &Path) -> Result<HashMap<String, String>> {
    let mut db = Database::open(path)?;
    read_meta_from(&mut db)
}

fn read_meta_from(db: &mut Database) -> Result<HashMap<String, String>> {
    let rows = db.table("meta")?;
    let mut values = HashMap::new();
    for row in rows {
        ensure!(row.len() >= 3, "invalid SQLite metadata row");
        values.insert(string(&row[1])?, string(&row[2])?);
    }
    Ok(values)
}
fn string(value: &Value) -> Result<String> {
    text(value)
        .map(str::to_owned)
        .context("expected text in GameSub database")
}
fn optional_string(value: &Value) -> String {
    text(value).unwrap_or("").to_owned()
}

#[cfg(test)]
mod tests {
    use super::choose_language;

    #[test]
    fn subtitle_language_uses_declared_default_when_missing() {
        let paths = serde_json::json!({
            "zh-Hans": "subtitles.zh-Hans.sqlite",
            "default": "subtitles.zh-Hans.sqlite"
        });
        assert_eq!(
            choose_language(&paths, "zh-Hans"),
            Some("subtitles.zh-Hans.sqlite")
        );
        assert_eq!(
            choose_language(&paths, "zh-Hant"),
            Some("subtitles.zh-Hans.sqlite")
        );
    }
}
