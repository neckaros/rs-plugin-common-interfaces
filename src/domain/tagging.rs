//! The background tagging of a library's medias by its image classification models
//! (`/libraries/{id}/medias/tagging/...` on the Redseat server).

use serde::{Deserialize, Serialize};

/// Where a tagging model stands on the server.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TaggingModelState {
    /// Its files are on disk: it runs.
    Available,
    /// A built-in model whose files are downloading: medias wait for it.
    Downloading,
    /// A built-in model not downloaded yet (downloaded on first use), or a model
    /// installed by hand whose file is gone.
    Missing,
}

/// How many photos and videos of a library one model has tagged.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaTaggingCounts {
    /// Photos and videos in the library.
    pub total: u64,
    /// Tagged by the model, in any of its versions.
    pub done: u64,
    /// Of `done`: tagged by an older version of the model. The medias recorded as
    /// tagged before the server tracked versions are not counted: they stay as they
    /// are. Tagged again only when asked
    /// (`POST /libraries/{id}/medias/tagging/models/{plugin}/retag`). Read as 0 from
    /// a server without it.
    #[serde(default)]
    pub outdated: u64,
    /// Still to tag, including failed medias that will be tried again.
    pub pending: u64,
    /// Gave up after too many failures.
    pub failed: u64,
    /// Not tagged, added before the model's start date in the library: left alone.
    pub skipped: u64,
}

/// One image classification model assigned to a library.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaTaggingModelStatus {
    /// Its plugin row.
    pub plugin: String,
    /// Its plugin path (`tagger:wd-v3`, `wd-v1-4-tags.onnx`): what the server keys
    /// what the model did by.
    pub path: String,
    pub name: String,
    /// The version medias are tagged with: an id of the files and description of a
    /// built-in model, `custom` for a model installed by hand.
    pub version: String,
    /// Only medias added after it (ms) are tagged by the model in this library: the
    /// "only for new medias" choice made when it was assigned. Left out: every media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    pub model: TaggingModelState,
    #[serde(flatten)]
    pub counts: MediaTaggingCounts,
}

/// The background tagging of a library (`/libraries/{id}/medias/tagging/status`).
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaTaggingStatus {
    /// A tagging pass is running on this server (any library).
    pub running: bool,
    /// The models assigned to the library, by plugin path.
    pub models: Vec<MediaTaggingModelStatus>,
}

/// The answer to starting a pass (`/libraries/{id}/medias/tagging/process`).
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum MediaTaggingProcessStatus {
    /// Queued to start at once.
    Started,
    /// A pass is already running: it handles this library, or the next one does.
    AlreadyRunning,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaTaggingProcessResult {
    pub status: MediaTaggingProcessStatus,
    pub message: String,
}

/// Where a tagging pass of one model over one library stands.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TaggingPassState {
    /// Sent before the model is loaded.
    Started,
    /// Sent after each media.
    Running,
    Completed,
    /// Left because the model was taken off the library, or the library removed.
    Stopped,
    /// Left early after too many failures in a row; a later pass carries on.
    Interrupted,
    /// Could not run, for example because the model cannot be loaded.
    Failed,
}

/// Payload of the `tagging_progress` event. A pass of a model sends `started` once,
/// `running` after each media, then exactly one of `completed`, `stopped`,
/// `interrupted` or `failed`.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TaggingProgressMessage {
    pub library: String,
    /// The model's plugin path.
    pub model: String,
    pub state: TaggingPassState,
    /// Medias tried so far in this pass.
    pub processed: u64,
    /// Of which tagged; the others failed.
    pub tagged: u64,
    /// Medias this pass covers: those pending when it started, kept in step with
    /// uploads and deletions since. Never below `processed`.
    pub total: u64,
}
