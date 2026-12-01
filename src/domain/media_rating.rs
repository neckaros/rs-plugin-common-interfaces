use serde::{Deserialize, Serialize};

use crate::ElementType;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsMediaRating {
    #[serde(rename = "type", default)]
    pub kind: ElementType,
    #[serde(alias = "mediaRef")]
    pub ref_id: String,
    pub user_ref: String,
    pub rating: f64,
    pub modified: i64,
}

/// Payload of the `media_rating` event.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediasRatingMessage {
    pub library: String,
    pub rating: RsMediaRating,
}
