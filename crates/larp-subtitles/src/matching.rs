use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result};

use crate::police::{PoliceSnapshot, apply_reset, metadata_snapshot};
use crate::{
    ConversationPlacement, Fingerprint, Library, MusicSnapshot, ResourceManifest, audio_views,
    fingerprints,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub channel: String,
    pub audio_id: String,
    /// Playhead time at `captured_at`.
    pub position: f64,
    pub captured_at: f64,
    pub votes: u32,
    pub confidence: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SubtitleEvent {
    pub channel: String,
    pub priority: i32,
    pub audio_id: String,
    pub title: String,
    pub position: f64,
    pub source: String,
    pub translation: String,
    pub speaker: String,
    pub music: Option<MusicSnapshot>,
    pub police: Option<PoliceSnapshot>,
    pub police_reset: Option<String>,
}

#[derive(Default)]
struct State {
    current: Option<Match>,
    expires: f64,
    pending: Option<Match>,
    pending_hits: u32,
    silent_since: Option<f64>,
    conversation: ConversationState,
    police: PoliceSnapshot,
}

#[derive(Default)]
struct ConversationState {
    scenes: Vec<ConversationScene>,
    anchor: Option<Match>,
    used_bridge: bool,
    prediction: Option<BridgePrediction>,
}

#[derive(Clone)]
struct BridgePrediction {
    start: f64,
    duration: f64,
    audio_id: String,
}

#[derive(Clone, Default)]
struct ConversationScene {
    topic: String,
    position: usize,
    voices: HashMap<String, HashSet<String>>,
}

impl ConversationState {
    fn observe(&mut self, library: &Library, found: &Match) {
        let Some(catalog) = library.conversations.as_ref() else {
            return;
        };
        let Some(clip) = catalog.clips.get(&found.audio_id) else {
            return;
        };
        let placements = catalog
            .placements
            .get(&clip.acoustic_id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut continuing = Vec::new();
        for scene in &self.scenes {
            for placement in placements {
                if placement.topic != scene.topic || placement.position < scene.position {
                    continue;
                }
                let allowed = scene.voices.get(&placement.role);
                if allowed
                    .is_some_and(|voices| !voices.is_empty() && !voices.contains(&placement.voice))
                {
                    continue;
                }
                let mut next = scene.clone();
                next.position = placement.position;
                next.voices.insert(
                    placement.role.clone(),
                    HashSet::from([placement.voice.clone()]),
                );
                continuing.push(next);
            }
        }
        if continuing.is_empty() {
            continuing.extend(placements.iter().map(scene_from));
        }
        let mut merged = HashMap::<(String, usize), ConversationScene>::new();
        for scene in continuing {
            let key = (scene.topic.clone(), scene.position);
            let target = merged.entry(key).or_insert_with(|| scene.clone());
            for (role, voices) in scene.voices {
                target.voices.entry(role).or_default().extend(voices);
            }
        }
        self.scenes = if merged.len() <= 64 {
            merged.into_values().collect()
        } else {
            Vec::new()
        };
        let new_play = self.anchor.as_ref().is_none_or(|old| {
            old.audio_id != found.audio_id
                || ((old.captured_at - old.position) - (found.captured_at - found.position)).abs()
                    > library.resource.config.jump as f64
        });
        if new_play {
            self.used_bridge = false;
            self.prediction = None;
        }
        self.anchor = Some(found.clone());
    }

    fn candidates(&self, library: &Library, now: f64) -> Vec<String> {
        let Some(anchor) = self.anchor.as_ref() else {
            return Vec::new();
        };
        if !(0.0..=12.0).contains(&(now - anchor.captured_at)) {
            return Vec::new();
        }
        let Some(catalog) = library.conversations.as_ref() else {
            return Vec::new();
        };
        let mut result = HashSet::new();
        for scene in &self.scenes {
            let Some(slots) = catalog.topics.get(&scene.topic) else {
                continue;
            };
            for index in scene.position..scene.position.saturating_add(3).min(slots.len()) {
                let slot = &slots[index];
                let allowed = scene.voices.get(&slot.role);
                for context in &slot.contexts {
                    for id in catalog.contexts.get(context).into_iter().flatten() {
                        let Some(clip) = catalog.clips.get(id) else {
                            continue;
                        };
                        if allowed
                            .is_none_or(|voices| voices.is_empty() || voices.contains(&clip.voice))
                        {
                            result.insert(id.clone());
                        }
                    }
                }
            }
        }
        if result.len() <= 256 {
            result.into_iter().collect()
        } else {
            Vec::new()
        }
    }

    fn predict(
        &mut self,
        library: &Library,
        samples: &[f32],
        now: f64,
    ) -> Option<BridgePrediction> {
        if let Some(prediction) = self.prediction.as_ref() {
            if now < prediction.start + prediction.duration {
                return Some(prediction.clone());
            }
            self.prediction = None;
        }
        if self.used_bridge || self.scenes.is_empty() {
            return None;
        }
        let anchor = self.anchor.as_ref()?;
        if !(0.0..=2.6).contains(&(now - anchor.captured_at)) {
            return None;
        }
        let catalog = library.conversations.as_ref()?;
        let mut candidates = HashSet::new();
        for scene in &self.scenes {
            let slots = catalog.topics.get(&scene.topic)?;
            let next = scene.position + 1;
            if next >= slots.len() || slots[next].role == slots[scene.position].role {
                return None;
            }
            let slot = &slots[next];
            let allowed = scene.voices.get(&slot.role);
            for context in &slot.contexts {
                for id in catalog.contexts.get(context).into_iter().flatten() {
                    let Some(clip) = catalog.clips.get(id) else {
                        continue;
                    };
                    if allowed
                        .is_none_or(|voices| voices.is_empty() || voices.contains(&clip.voice))
                    {
                        candidates.insert(id.clone());
                    }
                }
            }
        }
        if candidates.is_empty() || candidates.len() > 256 {
            return None;
        }
        let ids = candidates.into_iter().collect::<Vec<_>>();
        let audio_id = library.conversation_text_consensus(&ids)?;
        let clip = library.track(&audio_id)?;
        if clip.duration > 4.0 {
            return None;
        }
        let anchor_track = library.track(&anchor.audio_id)?;
        let boundary = anchor.captured_at - anchor.position + anchor_track.duration;
        if now < boundary || now - boundary > 4.0 {
            return None;
        }
        let rate = library.resource.config.rate;
        let time_origin = now - samples.len() as f64 / rate as f64;
        let begin = (boundary.max(time_origin) - time_origin)
            .mul_add(rate as f64, 0.0)
            .round()
            .max(0.0) as usize;
        let step = ((rate as usize) / 50).max(1);
        let mut previous_active = false;
        let mut onset = None;
        for offset in (begin..samples.len().saturating_sub(step) + 1).step_by(step) {
            let energy = samples[offset..offset + step]
                .iter()
                .map(|sample| f64::from(*sample).powi(2))
                .sum::<f64>()
                / step as f64;
            let active =
                10.0 * energy.max(1e-12).log10() >= library.resource.config.silence_db as f64;
            if active && previous_active {
                onset = Some(offset);
                break;
            }
            previous_active = active;
        }
        let start = time_origin + onset? as f64 / rate as f64;
        let prediction = BridgePrediction {
            start,
            duration: clip.duration.max(0.8),
            audio_id,
        };
        self.used_bridge = true;
        self.prediction = Some(prediction.clone());
        Some(prediction)
    }
}

fn scene_from(placement: &ConversationPlacement) -> ConversationScene {
    ConversationScene {
        topic: placement.topic.clone(),
        position: placement.position,
        voices: HashMap::from([(
            placement.role.clone(),
            HashSet::from([placement.voice.clone()]),
        )]),
    }
}

/// Independent per-channel recognition and timeline state. Each configured
/// Veyra resource keeps its own vote threshold, clock, cue database and expiry.
pub struct SubtitleEngine {
    libraries: Vec<Library>,
    states: Vec<State>,
}

impl SubtitleEngine {
    pub fn open(root: &std::path::Path, language: &str) -> Result<Self> {
        if root.join("prepare-needed.txt").is_file() {
            crate::prepare_distribution(root)
                .context("preparing checksummed GameSub distribution")?;
        }
        let manifest = ResourceManifest::load(root, language)?;
        let libraries = manifest
            .resources
            .into_iter()
            .map(Library::open)
            .collect::<Result<Vec<_>>>()
            .context("opening LocalizationPlus data resources")?;
        let states = (0..libraries.len()).map(|_| State::default()).collect();
        Ok(Self { libraries, states })
    }

    /// Longest configured recognition window. The audio frontend retains this
    /// much history so six-second music matching is not reduced to the
    /// shorter dialogue window.
    pub fn capture_window_seconds(&self) -> f32 {
        self.libraries
            .iter()
            .map(|library| library.resource.config.window)
            .fold(0.0, f32::max)
    }

    pub fn capture_warmup_seconds(&self) -> f32 {
        self.libraries
            .iter()
            .map(|library| library.resource.config.warmup)
            .fold(f32::INFINITY, f32::min)
    }

    /// Match Veyra's faster dialogue capture cadence when an NPC scene catalog
    /// is installed, while respecting the slower per-resource query config.
    pub fn capture_step_seconds(&self) -> f32 {
        let configured = self
            .libraries
            .iter()
            .map(|library| library.resource.config.interval)
            .fold(f32::INFINITY, f32::min);
        if self
            .libraries
            .iter()
            .any(|library| library.resource.id == "npc" && library.conversations.is_some())
        {
            configured.min(0.125)
        } else {
            configured
        }
    }

    /// Process one exclusive-end audio window, already converted to mono
    /// float PCM at 11025 Hz. Returns currently active cues in resource order.
    pub fn step(&mut self, samples: &[f32], captured_at: f64) -> Vec<SubtitleEvent> {
        self.step_interleaved(samples, 1, captured_at)
    }

    /// Process interleaved PCM. NPC matching independently probes the mono
    /// mix and each distinct source channel, then rejects conflicting results.
    /// Other resources keep Veyra's mono matching path.
    pub fn step_interleaved(
        &mut self,
        samples: &[f32],
        channels: usize,
        captured_at: f64,
    ) -> Vec<SubtitleEvent> {
        if channels == 0 || channels > 8 {
            return Vec::new();
        }
        let frame_count = samples.len() / channels;
        let samples = &samples[..frame_count * channels];
        let mut events = Vec::new();
        for (library, state) in self.libraries.iter_mut().zip(&mut self.states) {
            let cfg = &library.resource.config;
            let wanted = (cfg.window * cfg.rate as f32).round() as usize;
            let views = audio_views(
                &samples[frame_count.saturating_sub(wanted) * channels..],
                channels,
            );
            let audio = &views[0].1;
            if audio.len() < (cfg.warmup * cfg.rate as f32).round() as usize {
                continue;
            }
            let reset_event = if library.resource.id == "police_unified" {
                library
                    .police_reset
                    .as_mut()
                    .and_then(|recognizer| recognizer.observe(audio, cfg.rate, captured_at))
            } else {
                None
            };
            if reset_event.is_some() {
                state.current = None;
                state.pending = None;
                state.pending_hits = 0;
                state.expires = 0.0;
                apply_reset(&mut state.police);
                events.push(SubtitleEvent {
                    channel: library.resource.id.clone(),
                    priority: library.resource.priority,
                    audio_id: String::new(),
                    title: "警情重置".to_owned(),
                    position: 0.0,
                    source: String::new(),
                    translation: String::new(),
                    speaker: String::new(),
                    music: None,
                    police: Some(state.police.clone()),
                    police_reset: reset_event,
                });
                continue;
            }
            let tail = &audio[audio
                .len()
                .saturating_sub((cfg.interval.min(0.35) * cfg.rate as f32).round() as usize)..];
            let npc_speech = library.resource.id == "npc" && library.conversations.is_some();
            let threshold = if state
                .conversation
                .anchor
                .as_ref()
                .is_some_and(|anchor| captured_at - anchor.captured_at <= 2.6)
            {
                -48.0
            } else {
                -42.0
            };
            let speech_active = !npc_speech
                || views
                    .iter()
                    .any(|(_, view)| audible_speech(view, cfg.rate, threshold));
            let silent = if npc_speech {
                !speech_active
            } else {
                rms_db(tail) <= cfg.silence_db as f64
            };
            if silent {
                if library.resource.id == "music" && state.current.is_some() {
                    let since = *state.silent_since.get_or_insert(captured_at);
                    if captured_at - since > 1.5 || captured_at >= state.expires {
                        state.current = None;
                        state.pending = None;
                        state.pending_hits = 0;
                        state.expires = 0.0;
                        continue;
                    }
                } else {
                    state.current = None;
                    state.pending = None;
                    state.pending_hits = 0;
                    state.expires = 0.0;
                    continue;
                }
            } else {
                state.silent_since = None;
            }
            if let Some(index) = &library.index {
                let scoped_ids = if library.resource.id == "npc" && library.conversations.is_some()
                {
                    state.conversation.candidates(library, captured_at)
                } else {
                    Vec::new()
                };
                let scope = scoped_ids
                    .iter()
                    .filter_map(|id| library.track(id).map(|track| track.number))
                    .collect::<HashSet<_>>();
                let search_views = if npc_speech {
                    views
                        .iter()
                        .map(|(_, view)| view.as_slice())
                        .collect::<Vec<_>>()
                } else {
                    vec![audio.as_slice()]
                };
                let mut view_matches = search_views
                    .into_iter()
                    .filter_map(|view| {
                        find_view_match(
                            library,
                            index,
                            view,
                            captured_at,
                            &scope,
                            state.current.as_ref(),
                        )
                        .map(|found| (view, found))
                    })
                    .collect::<Vec<_>>();
                let conflict = npc_speech
                    && view_matches.first().is_some_and(|(_, first)| {
                        view_matches.iter().skip(1).any(|(_, candidate)| {
                            candidate.audio_id != first.audio_id
                                || (candidate.position - first.position).abs()
                                    > cfg.track_error as f64
                        })
                    });
                let mut found = if conflict {
                    None
                } else {
                    view_matches
                        .drain(..)
                        .map(|(_, found)| found)
                        .max_by(|left, right| {
                            left.confidence
                                .total_cmp(&right.confidence)
                                .then_with(|| left.votes.cmp(&right.votes))
                        })
                };
                if library.resource.id == "police_unified" {
                    found = found.filter(|candidate| {
                        let Some(track) = library.track(&candidate.audio_id) else {
                            return false;
                        };
                        let dct = library.police_dct.as_ref().is_some_and(|reference| {
                            reference.confirms(track.number, candidate.position, audio, cfg.rate)
                        });
                        let pending = state.pending.as_ref().is_some_and(|old| {
                            old.audio_id == candidate.audio_id
                                && (candidate.position
                                    - old.position
                                    - (captured_at - old.captured_at))
                                    .abs()
                                    <= cfg.track_error as f64
                        });
                        let spectral = pending
                            && library.police_spectral.as_ref().is_some_and(|reference| {
                                reference.confirms(
                                    track.number,
                                    candidate.position,
                                    audio,
                                    cfg.rate,
                                )
                            });
                        dct || spectral
                    });
                }
                if let (Some(current), Some(candidate)) = (state.current.as_ref(), found.as_mut()) {
                    if current.audio_id == candidate.audio_id {
                        let expected = current.position + (captured_at - current.captured_at);
                        candidate.position = (expected
                            + (candidate.position - expected)
                                .clamp(-(cfg.slew as f64), cfg.slew as f64))
                        .max(0.0);
                    }
                }
                if let Some(found) = found {
                    let same_pending = state.pending.as_ref().is_some_and(|p| {
                        p.audio_id == found.audio_id
                            && (found.position - p.position - (captured_at - p.captured_at)).abs()
                                < cfg.jump as f64
                            && captured_at > p.captured_at
                            && captured_at - p.captured_at <= (cfg.interval * 1.6) as f64
                    });
                    if same_pending {
                        state.pending_hits += 1;
                    } else {
                        state.pending_hits = 1;
                    }
                    state.pending = Some(found.clone());

                    let expected = state.current.as_ref().is_some_and(|old| {
                        old.audio_id == found.audio_id
                            && captured_at <= state.expires
                            && (found.position - (old.position + captured_at - old.captured_at))
                                .abs()
                                < cfg.jump as f64
                    });
                    if expected || state.pending_hits >= cfg.confirm {
                        state.current = Some(found.clone());
                        state.expires = captured_at
                            + if library.resource.id == "music" {
                                5.0
                            } else if library.resource.id == "npc"
                                && library.conversations.is_some()
                            {
                                2.0
                            } else {
                                cfg.coast as f64
                            };
                        if library.resource.id == "npc" {
                            state.conversation.observe(library, &found);
                        }
                        if library.resource.id == "police_unified" {
                            let meta_path = library.resource.police_metadata.clone();
                            let asset_id = library
                                .track(&found.audio_id)
                                .map(|track| track.title.clone());
                            if let (Some(metadata), Some(path), Some(asset_id)) = (
                                library.police_metadata.as_mut(),
                                meta_path.as_deref(),
                                asset_id.as_deref(),
                            ) {
                                if let Ok(Some(row)) = metadata.get(path, asset_id) {
                                    metadata_snapshot(&row, &mut state.police);
                                }
                            }
                        }
                        state.pending = None;
                        state.pending_hits = 0;
                    }
                } else if captured_at >= state.expires {
                    state.current = None;
                    state.pending = None;
                    state.pending_hits = 0;
                }
            }
            let mut event = state.current.as_ref().and_then(|current| {
                let track = library.track(&current.audio_id)?;
                let position = (current.position + (captured_at - current.captured_at))
                    .clamp(0.0, track.duration);
                let music = (library.resource.id == "music")
                    .then(|| library.music_snapshot(&current.audio_id, position))
                    .flatten();
                if let Some(cue) = library.cue_at(&current.audio_id, position) {
                    if cue.source.trim().is_empty()
                        && cue.translation.trim().is_empty()
                        && music.is_none()
                    {
                        return None;
                    }
                    Some(SubtitleEvent {
                        channel: library.resource.id.clone(),
                        priority: library.resource.priority,
                        audio_id: current.audio_id.clone(),
                        title: track.title.clone(),
                        position,
                        source: cue.source.clone(),
                        translation: cue.translation.clone(),
                        speaker: cue.speaker.clone(),
                        music,
                        police: (library.resource.id == "police_unified")
                            .then(|| state.police.clone()),
                        police_reset: None,
                    })
                } else {
                    if let Some(music) = music {
                        Some(SubtitleEvent {
                            channel: library.resource.id.clone(),
                            priority: library.resource.priority,
                            audio_id: current.audio_id.clone(),
                            title: track.title.clone(),
                            position,
                            source: String::new(),
                            translation: String::new(),
                            speaker: String::new(),
                            music: Some(music),
                            police: None,
                            police_reset: None,
                        })
                    } else if library.resource.id == "police_unified"
                        && (!state.police.summary.is_empty() || !state.police.state.is_empty())
                    {
                        Some(SubtitleEvent {
                            channel: library.resource.id.clone(),
                            priority: library.resource.priority,
                            audio_id: current.audio_id.clone(),
                            title: track.title.clone(),
                            position,
                            source: String::new(),
                            translation: String::new(),
                            speaker: String::new(),
                            music: None,
                            police: Some(state.police.clone()),
                            police_reset: None,
                        })
                    } else {
                        None
                    }
                }
            });
            if event.is_none() && library.resource.id == "npc" && !silent {
                if let Some(prediction) = state.conversation.predict(library, audio, captured_at) {
                    let position = captured_at - prediction.start;
                    if (0.0..prediction.duration).contains(&position) {
                        if let Some(cue) = library.cue_at(&prediction.audio_id, position) {
                            if !cue.source.trim().is_empty() || !cue.translation.trim().is_empty() {
                                event = Some(SubtitleEvent {
                                    channel: "npc".to_owned(),
                                    priority: library.resource.priority,
                                    audio_id: prediction.audio_id,
                                    title: "NPC闲聊".to_owned(),
                                    position,
                                    source: cue.source.clone(),
                                    translation: cue.translation.clone(),
                                    speaker: cue.speaker.clone(),
                                    music: None,
                                    police: None,
                                    police_reset: None,
                                });
                            }
                        }
                    }
                }
            }
            if let Some(event) = event {
                events.push(event);
            }
        }
        events
    }

    pub fn channels(&self) -> impl Iterator<Item = &str> {
        self.libraries.iter().map(|lib| lib.resource.id.as_str())
    }
}

fn find_view_match(
    library: &Library,
    index: &crate::CompactIndex,
    audio: &[f32],
    captured_at: f64,
    scope: &HashSet<u32>,
    current: Option<&Match>,
) -> Option<Match> {
    let cfg = &library.resource.config;
    let mut found = find_match(
        library,
        index,
        audio,
        captured_at,
        cfg.density,
        cfg.min_votes,
        cfg.margin,
    )
    .or_else(|| {
        (cfg.overlap_density > cfg.density)
            .then(|| {
                find_match(
                    library,
                    index,
                    audio,
                    captured_at,
                    cfg.overlap_density,
                    cfg.min_votes + 3,
                    2.5,
                )
            })
            .flatten()
    });
    if found.is_none() && !scope.is_empty() {
        found = find_match_scoped(
            library,
            index,
            audio,
            captured_at,
            cfg.density,
            4,
            1.6,
            Some(scope),
        );
    }
    if found.is_none() {
        if let Some(current) = current {
            let expected = current.position + (captured_at - current.captured_at);
            found = find_match(
                library,
                index,
                audio,
                captured_at,
                cfg.density,
                cfg.track_votes,
                1.0,
            )
            .filter(|candidate| {
                candidate.audio_id == current.audio_id
                    && (candidate.position - expected).abs() <= cfg.track_error as f64
            });
        }
    }
    if let (Some(current), Some(candidate)) = (current, found.as_mut()) {
        if current.audio_id == candidate.audio_id {
            let expected = current.position + (captured_at - current.captured_at);
            candidate.position = (expected
                + (candidate.position - expected).clamp(-(cfg.slew as f64), cfg.slew as f64))
            .max(0.0);
        }
    }
    found
}

fn find_match(
    library: &Library,
    index: &crate::CompactIndex,
    samples: &[f32],
    end: f64,
    density: f32,
    minimum_votes: u32,
    margin: f32,
) -> Option<Match> {
    find_match_scoped(
        library,
        index,
        samples,
        end,
        density,
        minimum_votes,
        margin,
        None,
    )
}

fn find_match_scoped(
    library: &Library,
    index: &crate::CompactIndex,
    samples: &[f32],
    end: f64,
    density: f32,
    minimum_votes: u32,
    margin: f32,
    scope: Option<&HashSet<u32>>,
) -> Option<Match> {
    let cfg = &library.resource.config;
    let duration = samples.len() as f64 / cfg.rate as f64;
    if duration < 0.35 {
        return None;
    }
    crate::diag::probe();
    let mut query = HashMap::<u32, HashSet<u32>>::new();
    for shift in [0usize, 128] {
        if shift < samples.len() {
            for Fingerprint { frame, hash } in fingerprints(&samples[shift..], density) {
                query
                    .entry(hash)
                    .or_default()
                    .insert(frame + (shift / 256) as u32);
            }
        }
    }
    let query_hash_count = query.len();
    if query.is_empty() {
        crate::diag::empty_query(0);
        return None;
    }
    crate::diag::query_hashes(query_hash_count);

    let mut scores = HashMap::<(u32, i32), Vec<(u32, u32)>>::new();
    let mut posting_total = 0usize;
    for (&hash, times) in &query {
        for posting in index.postings(hash) {
            if scope.is_some_and(|allowed| !allowed.contains(&posting.track)) {
                continue;
            }
            posting_total += 1;
            for &time in times {
                let offset = posting.frame as i32 - time as i32;
                scores
                    .entry((posting.track, offset))
                    .or_default()
                    .push((hash, time));
            }
        }
    }
    crate::diag::posting_hits(posting_total);
    if scores.is_empty() {
        crate::diag::no_scores(query_hash_count);
        return None;
    }
    // ±1 frame tolerance handles capture/STFT phase alignment. Keep the
    // original evidence pairs so repeated postings cannot manufacture votes.
    // Neighbour buckets are folded into one reusable buffer: allocating a
    // HashSet per score bucket dominated the whole match when the index had
    // millions of postings.
    let gate = (minimum_votes / 2) as usize;
    let mut candidates = Vec::<(u32, u32, i32, usize, usize)>::new();
    let mut cluster = Vec::<(u32, u32)>::new();
    for (&(track, offset), hits) in &scores {
        // Distinct hashes cannot exceed the raw evidence in the three buckets,
        // so most noise positions are rejected before touching the buffer.
        let raw = hits.len()
            + scores
                .get(&(track, offset - 1))
                .map_or(0, std::vec::Vec::len)
            + scores
                .get(&(track, offset + 1))
                .map_or(0, std::vec::Vec::len);
        if raw < gate {
            continue;
        }
        cluster.clear();
        cluster.extend_from_slice(hits);
        if let Some(left) = scores.get(&(track, offset - 1)) {
            cluster.extend_from_slice(left);
        }
        if let Some(right) = scores.get(&(track, offset + 1)) {
            cluster.extend_from_slice(right);
        }
        cluster.sort_unstable();
        cluster.dedup();
        let mut count = 0usize;
        let mut previous = u32::MAX;
        for &(hash, _) in &cluster {
            if hash != previous {
                count += 1;
                previous = hash;
            }
        }
        crate::diag::candidate(query_hash_count, count as u32);
        if count < gate {
            continue;
        }
        let times = cluster
            .iter()
            .map(|(_, t)| *t)
            .collect::<HashSet<_>>();
        let (Some(first), Some(last)) = (times.iter().min(), times.iter().max()) else {
            continue;
        };
        if (*last - *first) as f64 * 256.0 / (cfg.rate as f64) < 0.22 {
            crate::diag::reject_span();
            continue;
        }
        let fresh_frame = ((duration - cfg.fresh as f64) * cfg.rate as f64 / 256.0).max(0.0) as u32;
        let endpoints: HashSet<_> = cluster
            .iter()
            .map(|(h, t)| *t + (h & 63))
            .filter(|t| *t >= fresh_frame)
            .collect();
        if library.resource.id == "npc" && library.conversations.is_some() {
            let recent_start = duration - 0.6;
            let query_recent = query
                .iter()
                .flat_map(|(&hash, times)| times.iter().map(move |&time| (hash, time)))
                .filter(|(hash, time)| {
                    (*time + (*hash & 63)) as f64 * 256.0 / cfg.rate as f64 >= recent_start
                })
                .collect::<HashSet<_>>();
            let recent_hits = cluster
                .iter()
                .filter(|(hash, time)| {
                    (*time + (*hash & 63)) as f64 * 256.0 / cfg.rate as f64 >= recent_start
                })
                .copied()
                .collect::<HashSet<_>>();
            let fresh_hashes = recent_hits
                .iter()
                .map(|(hash, _)| *hash)
                .collect::<HashSet<_>>()
                .len();
            let fresh_endpoints = recent_hits
                .iter()
                .map(|(hash, time)| *time + (*hash & 63))
                .collect::<HashSet<_>>();
            let span = fresh_endpoints
                .iter()
                .max()
                .zip(fresh_endpoints.iter().min())
                .map_or(0.0, |(max, min)| {
                    (*max - *min) as f64 * 256.0 / cfg.rate as f64
                });
            let age = fresh_endpoints.iter().max().map_or(duration, |last| {
                duration - *last as f64 * 256.0 / cfg.rate as f64
            });
            let coverage = recent_hits.len() as f64 / query_recent.len().max(1) as f64;
            if fresh_hashes < 6
                || fresh_endpoints.len() < 3
                || coverage < 0.10
                || span < 0.12
                || age > 0.20
            {
                continue;
            }
        }
        if endpoints.len() < 2 {
            crate::diag::reject_endpoints();
            continue;
        }
        let Some(track_meta) = library.tracks.iter().find(|row| row.number == track) else {
            continue;
        };
        let position =
            (offset as f64 * 256.0 / cfg.rate as f64 + duration).clamp(0.0, track_meta.duration);
        if position > track_meta.duration + 0.12 {
            crate::diag::reject_position();
            continue;
        }
        candidates.push((
            count as u32,
            track,
            offset,
            endpoints.len(),
            (*last - *first) as usize,
        ));
    }
    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    let (votes, track, offset, endpoints_len, _) = *candidates.first()?;
    let second = candidates
        .iter()
        .skip(1)
        .find(|candidate| candidate.1 != track || (candidate.2 - offset).unsigned_abs() > 4)
        .map_or(0, |c| c.0);
    crate::diag::top_candidate(track, offset, second, endpoints_len);
    let mut selected_track = track;
    if votes < minimum_votes {
        crate::diag::reject_votes();
        return None;
    }
    if (votes as f32) < margin * second.max(1) as f32 {
        crate::diag::reject_margin();
        let mut possible = candidates
            .iter()
            .filter(|candidate| {
                candidate.0 >= minimum_votes && (candidate.0 as f32) * margin >= votes as f32
            })
            .map(|candidate| candidate.1)
            .collect::<Vec<_>>();
        possible.sort_unstable();
        possible.dedup();
        // Two positions in one physical recording are not alias ambiguity;
        // they remain unresolved and cannot establish a playhead.
        let multiple_positions = candidates.iter().any(|a| {
            candidates.iter().any(|b| {
                a.1 == b.1
                    && (a.2 - b.2).unsigned_abs() > 4
                    && a.0 >= minimum_votes
                    && b.0 >= minimum_votes
            })
        });
        if multiple_positions {
            return None;
        }
        let audio_id = library.conversation_consensus(&possible)?;
        selected_track = library
            .tracks
            .iter()
            .find(|row| row.audio_id == audio_id)?
            .number;
    }
    let track_meta = library
        .tracks
        .iter()
        .find(|row| row.number == selected_track)?;
    let position =
        (offset as f64 * 256.0 / cfg.rate as f64 + duration).clamp(0.0, track_meta.duration);
    Some(Match {
        channel: library.resource.id.clone(),
        audio_id: track_meta.audio_id.clone(),
        position,
        captured_at: end,
        votes,
        confidence: (votes as f32 / (2.0 * minimum_votes as f32)).min(1.0),
    })
}

fn rms_db(samples: &[f32]) -> f64 {
    if samples.is_empty() {
        return f64::NEG_INFINITY;
    }
    let rms = (samples
        .iter()
        .map(|x| f64::from(*x) * f64::from(*x))
        .sum::<f64>()
        / samples.len() as f64)
        .sqrt();
    20.0 * rms.max(1.0e-12).log10()
}

fn audible_speech(samples: &[f32], rate: u32, threshold_db: f64) -> bool {
    let tail_len = samples.len().min((rate as f32 * 0.5).round() as usize);
    let tail = &samples[samples.len() - tail_len..];
    let width = ((rate as usize) / 50).max(1);
    let blocks = tail.len() / width;
    let mut longest = 0;
    let mut active_run = 0;
    for block in tail[tail.len().saturating_sub(blocks * width)..].chunks_exact(width) {
        let mean = block.iter().map(|x| f64::from(*x)).sum::<f64>() / block.len() as f64;
        let variance = block
            .iter()
            .map(|x| (f64::from(*x) - mean).powi(2))
            .sum::<f64>()
            / block.len() as f64;
        let db = 10.0 * variance.max(1e-12).log10();
        if db >= threshold_db {
            active_run += 1;
            longest = longest.max(active_run);
        } else {
            active_run = 0;
        }
    }
    longest >= 3
}
