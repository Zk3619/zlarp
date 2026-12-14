//! Native Rust port of Veyra GameSub's landmark recognition and time aligned
//! subtitle data path. It reads the published resource files directly and
//! never calls Veyra's Python or C++ runtimes.

mod audio;
pub mod diag;
mod index;
mod matching;
mod police;
mod prepare;
mod resources;
mod sqlite;

pub use audio::{Fingerprint, audio_views, fingerprints, neighbor_hashes};
pub use index::{CompactIndex, Posting};
pub use matching::{Match, SubtitleEngine, SubtitleEvent};
pub use police::{
    DctTemplates, PoliceMetadata, PoliceResetRecognizer, PoliceSnapshot, SpectralTemplates,
};
pub use prepare::{PreparationReport, prepare_distribution};
pub use resources::{
    ConversationCatalog, ConversationClip, ConversationPlacement, ConversationSlot, Cue,
    EngineConfig, Library, LyricLine, MusicSnapshot, Resource, ResourceManifest, Track,
};
