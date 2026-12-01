use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsMediaProgress {
    pub media_ref: String,
    pub user_ref: String,
    pub progress: u64,
    pub modified: i64,
}
