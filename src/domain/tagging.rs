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

/// Where one id of a model (`<prefix>:<tag id>`) stands in a library.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ModelTagState {
    /// Held by a tag the model made, untouched by a person (`generated`).
    Generated,
    /// Held by a tag a person made theirs (not generated) still directly in the
    /// model's folder: `ai/<model id>/` for a built-in model, `ai/` for a model
    /// installed by hand.
    Validated,
    /// Held by a tag anywhere else: merged or moved into a person's tag.
    Merged,
    /// In the model's tag list, held by no tag of the library.
    Absent,
}

/// The tag of a library holding a model's id.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagHolder {
    pub id: String,
    pub name: String,
    /// The path of its folder, as a tag's `path` (`/ai/wd-v3/`).
    pub path: String,
}

/// One id of a model in a library
/// (`GET /libraries/{id}/medias/tagging/models/{plugin}/tags`): one row per tag
/// holding it, or one row with no tag when it is absent.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTag {
    /// The model's id of the tag (`wd-v3:444`).
    pub id: String,
    /// Its name in the model's tag list, as an AI tag made from it is named. Left out
    /// when the list can't be read or does not have the id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub state: ModelTagState,
    /// The tag holding the id; left out when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<ModelTagHolder>,
    /// How many medias the holding tag has (all of them, not only the model's); 0
    /// when absent.
    pub medias: u64,
    /// Moving this id to another tag merges its holding tag into that tag (its medias,
    /// names and ids follow, then it is deleted): the model's own tag (`generated` or
    /// `validated`), holding only that id, without child tags. Otherwise only the id
    /// moves. False when absent; read as false from a server without it.
    #[serde(default)]
    pub merges: bool,
}

/// The rows of each state.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagCounts {
    pub generated: u64,
    pub validated: u64,
    pub merged: u64,
    /// Counted only when the absent ids are asked for (`all=true`).
    pub absent: u64,
}

/// The query of `GET /libraries/{id}/medias/tagging/models/{plugin}/tags`.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagsQuery {
    /// Case-insensitive part of the model's name of the tag, of the holding tag's name
    /// or of its path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<ModelTagState>,
    /// Adds the ids of the model's whole tag list that no tag holds (`absent`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// 100 by default, 500 at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A page of a model's ids in a library, most medias first, then by name.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagsPage {
    pub tags: Vec<ModelTag>,
    /// The rows matching the query, over every page.
    pub total: u64,
    /// The rows of each state for the whole model, with `q` applied but not `state`.
    pub counts: ModelTagCounts,
    /// The model's tag list could be read: without it rows have no `name` and there
    /// are no absent ones.
    pub list_available: bool,
}

/// The body of `PUT /libraries/{id}/medias/tagging/models/{plugin}/tags/{model tag id}`:
/// the tag the model's id moves to. The model's own tag holding only that id is merged
/// into it; otherwise only the id moves.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagMove {
    pub tag: String,
}

/// The body of `POST /libraries/{id}/medias/tagging/models/{plugin}/tags/copy`: give
/// the model the choices people made on the tags of another model, matched by name.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagsCopyRequest {
    /// The plugin id of the model whose choices are copied.
    pub from: String,
    /// Answers what would be done, writing nothing.
    #[serde(default)]
    pub dry_run: bool,
}

/// One tag of a person's holding an id of the source model, in a copy's answer.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagCopyItem {
    pub tag: ModelTagHolder,
    /// The id of the source model the tag holds.
    pub source_id: String,
    /// The id of the target model with the same name; left out when unmatched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,
    /// The name matched, or tried when unmatched; left out when there was none to try.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Of a conflict: the tag that has or gets the target id instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflict_with: Option<ModelTagHolder>,
}

/// The answer of a copy of another model's choices.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelTagsCopyResult {
    /// The target id added to the person's tag.
    pub copied: Vec<ModelTagCopyItem>,
    /// The target model's own tag holding the target id merged into the person's tag.
    pub merged: Vec<ModelTagCopyItem>,
    /// Skipped: another tag of a person has the target id, or gets it.
    pub conflicts: Vec<ModelTagCopyItem>,
    /// No id of the target model has the name.
    pub unmatched: Vec<ModelTagCopyItem>,
    /// The source model is still assigned to the library: neither model then replaces
    /// the other's scores on the tags they share, so the copy belongs after taking the
    /// old model off the library.
    pub source_assigned: bool,
    /// Written; false for a dry run.
    pub applied: bool,
}
