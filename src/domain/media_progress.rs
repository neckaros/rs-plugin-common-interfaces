use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsMediaProgress {
    pub media_ref: String,
    pub user_ref: String,
    pub progress: u64,
    pub modified: i64,
}

/// Payload of the `media_progress` event.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediasProgressMessage {
    pub library: String,
    pub progress: RsMediaProgress,
}
