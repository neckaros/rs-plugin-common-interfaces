//! The programs the Redseat server downloads and runs (FFmpeg, yt-dlp, gallery-dl), as
//! it tells them to its admins (`GET /tools`), who may update each
//! (`POST /tools/{id}/update`).

use serde::{Deserialize, Serialize};

/// A program the server downloads and runs.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ServerToolId {
    /// FFmpeg, with FFprobe: thumbnails, conversions and streams of videos.
    Ffmpeg,
    /// yt-dlp: videos of web pages.
    YtDlp,
    /// gallery-dl, with its list of sites: posts and files of social sites.
    GalleryDl,
    /// One a newer server added.
    #[serde(other)]
    Unknown,
}

impl ServerToolId {
    /// Its name in JSON and in the routes.
    pub fn as_str(self) -> &'static str {
        match self {
            ServerToolId::Ffmpeg => "ffmpeg",
            ServerToolId::YtDlp => "ytDlp",
            ServerToolId::GalleryDl => "galleryDl",
            ServerToolId::Unknown => "unknown",
        }
    }
}

/// Why an update failed. The version installed before is kept and still used.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ServerToolError {
    /// The newest version could not be downloaded.
    Download,
    /// The version downloaded doesn't run on the server.
    Run,
    /// The version downloaded could not take the place of the one installed.
    Install,
    /// The version installed was still running after a few minutes: it can't be replaced
    /// meanwhile.
    Busy,
    /// Another reason, of a newer server.
    #[serde(other)]
    Unknown,
}

/// A program the server downloads and runs, an entry of `GET /tools` and the answer of
/// `POST /tools/{id}/update`, which returns at once: the update goes on in the
/// background, `updating` until it ends.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServerTool {
    pub id: ServerToolId,
    /// The version installed, as the program says it (`n9.1-55-g7b14643730-20261222`,
    /// `2026.12.12`). None when it is not installed, or doesn't run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// When the version installed was put in place, in milliseconds since 1970. None
    /// when it is not installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed: Option<i64>,
    /// Whether an update an admin asked for is under way.
    #[serde(default)]
    pub updating: bool,
    /// Why the last update an admin asked for failed; none while another runs or once
    /// one worked. Forgotten when the server restarts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ServerToolError>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_tool_is_written_in_camel_case_without_what_is_not_known() {
        let tool = ServerTool {
            id: ServerToolId::YtDlp,
            version: None,
            installed: None,
            updating: true,
            error: None,
        };
        let json = json!({ "id": "ytDlp", "updating": true });
        assert_eq!(serde_json::to_value(&tool).unwrap(), json);
        assert_eq!(serde_json::from_value::<ServerTool>(json).unwrap(), tool);
    }

    #[test]
    fn the_name_of_a_tool_is_the_one_of_its_json() {
        for id in [
            ServerToolId::Ffmpeg,
            ServerToolId::YtDlp,
            ServerToolId::GalleryDl,
            ServerToolId::Unknown,
        ] {
            assert_eq!(serde_json::to_value(id).unwrap(), id.as_str());
        }
    }

    #[test]
    fn what_a_newer_server_adds_is_read_as_unknown() {
        let tool: ServerTool =
            serde_json::from_value(json!({ "id": "newTool", "error": "newReason" })).unwrap();
        assert_eq!(tool.id, ServerToolId::Unknown);
        assert_eq!(tool.error, Some(ServerToolError::Unknown));
    }
}
