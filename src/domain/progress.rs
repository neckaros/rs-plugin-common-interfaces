use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, PartialOrd, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsProgress {
    pub id: String,
    pub total: Option<u64>,
    pub current: Option<u64>,
    pub filename: Option<String>,
    #[serde(rename = "type")]
    pub kind: RsProgressType,
    /// The media a download becomes: the id the server gave it when it accepted the
    /// download (`RsRequest::media_id`), on every event of it. A `Duplicate` names the
    /// media the library has already instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, PartialOrd, Default)]
#[serde(rename_all = "camelCase")]
pub enum RsProgressType {
    Download,
    #[default]
    Transfert,
    Analysing,
    Finished,
    Duplicate(String),
    Failed(String),
}

impl RsProgress {
    pub fn percent(&self) -> Option<f32> {
        if let (Some(total), Some(current)) = (self.total, self.current) {
            if total == 0 {
                return None;
            }
            Some(current as f32 / total as f32)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_progress_serializes_as_failed_payload() {
        let progress = RsProgress {
            id: "upload-1".to_string(),
            total: Some(1),
            current: Some(1),
            filename: Some("photo.jpg".to_string()),
            kind: RsProgressType::Failed("network error".to_string()),
            media: None,
        };

        let json = serde_json::to_string(&progress).unwrap();
        assert!(json.contains("\"failed\":\"network error\""));
        assert!(!json.contains("media"));
    }

    #[test]
    fn progress_names_the_media_it_becomes() {
        let progress = RsProgress {
            id: "upload-1".to_string(),
            kind: RsProgressType::Finished,
            media: Some("media-1".to_string()),
            ..Default::default()
        };
        let json = serde_json::to_string(&progress).unwrap();
        assert!(json.contains("\"media\":\"media-1\""), "{json}");
        // An older server's event, without it, still reads.
        let older: RsProgress = serde_json::from_str(
            r#"{"id":"u","total":null,"current":null,"filename":null,"type":"finished"}"#,
        )
        .unwrap();
        assert_eq!(older.media, None);
    }

    #[test]
    fn percent_ignores_zero_total() {
        let progress = RsProgress {
            total: Some(0),
            current: Some(0),
            ..Default::default()
        };

        assert_eq!(progress.percent(), None);
    }
}
