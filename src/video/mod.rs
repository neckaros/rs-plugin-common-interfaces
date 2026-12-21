use serde::{Deserialize, Serialize};
use strum_macros::EnumString;

use crate::{PluginCredential, RsRequest};

#[cfg(feature = "rusqlite")]
pub mod rusqlite;

fn text_contains(text: &str, contains: &str) -> bool {
    text.contains(&format!(".{}.", contains))
        || text.starts_with(contains)
        || text.ends_with(contains)
}

#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    PartialEq,
    strum_macros::Display,
    strum_macros::EnumString,
    Default,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum RsVideoFormat {
    Mp4,
    M4v,
    Mov,
    Mkv,
    WebM,
    Wmv,
    Avi,
    #[default]
    Other,
}

impl RsVideoFormat {
    pub fn from_filename(filename: &str) -> Self {
        let filename = filename.to_lowercase();
        if filename.ends_with(".mkv") {
            Self::Mkv
        } else if filename.ends_with(".mp4") {
            Self::Mp4
        } else if filename.ends_with(".m4v") {
            Self::M4v
        } else if filename.ends_with(".mov") {
            Self::Mov
        } else if filename.ends_with(".webm") {
            Self::WebM
        } else if filename.ends_with(".wmv") {
            Self::Wmv
        } else if filename.ends_with(".avi") {
            Self::Avi
        } else {
            Self::Other
        }
    }

    pub fn as_mime(&self) -> &str {
        match self {
            RsVideoFormat::Mp4 => "video/mp4",
            RsVideoFormat::M4v => "video/x-m4v",
            RsVideoFormat::Mov => "video/quicktime",
            RsVideoFormat::Mkv => "application/x-matroska",
            RsVideoFormat::WebM => "video/webm",
            RsVideoFormat::Wmv => "video/x-ms-wmv",
            RsVideoFormat::Avi => "video/x-msvideo",
            RsVideoFormat::Other => "application/octet-stream",
        }
    }
    pub fn from_mime(mime: &str) -> Option<Self> {
        match mime {
            "video/mp4" => Some(RsVideoFormat::Mp4),
            "video/x-m4v" => Some(RsVideoFormat::M4v),
            "video/quicktime" => Some(RsVideoFormat::Mov),
            "application/x-matroska" => Some(RsVideoFormat::Mkv),
            "video/webm" => Some(RsVideoFormat::WebM),
            "video/x-ms-wmv" => Some(RsVideoFormat::Wmv),
            "video/x-msvideo" => Some(RsVideoFormat::Avi),
            "application/octet-stream" => Some(RsVideoFormat::Other),
            _ => None,
        }
    }
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
pub enum RsResolution {
    #[strum(serialize = "4K")]
    UHD,
    #[strum(serialize = "1080p")]
    FullHD,
    #[strum(serialize = "720p")]
    HD,
    #[strum(default)]
    Custom(String),
    #[default]
    Unknown,
}

impl RsResolution {
    pub fn from_filename(filename: &str) -> Self {
        let modified_filename = filename.replace([' ', '-', '_'], ".").to_lowercase();
        if text_contains(&modified_filename, "1080p") {
            RsResolution::FullHD
        } else if text_contains(&modified_filename, "720p") {
            RsResolution::HD
        } else if text_contains(&modified_filename, "4k")
            || text_contains(&modified_filename, "2160p")
        {
            RsResolution::UHD
        } else {
            RsResolution::Unknown
        }
    }
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
pub enum RsVideoCodec {
    H265,
    H264,
    AV1,
    XVID,
    #[strum(default)]
    Custom(String),
    #[default]
    Unknown,
}

impl RsVideoCodec {
    pub fn from_filename(filename: &str) -> Self {
        let modified_filename = filename.replace([' ', '-', '_'], ".").to_lowercase();
        if text_contains(&modified_filename, "x265")
            || text_contains(&modified_filename, "x.265")
            || text_contains(&modified_filename, "hevc")
            || text_contains(&modified_filename, "h265")
            || text_contains(&modified_filename, "h.265")
        {
            RsVideoCodec::H265
        } else if text_contains(&modified_filename, "h264")
            || text_contains(&modified_filename, "h.264")
            || text_contains(&modified_filename, "x.264")
            || text_contains(&modified_filename, "x264")
        {
            RsVideoCodec::H264
        } else if text_contains(&modified_filename, "av1") {
            RsVideoCodec::AV1
        } else if text_contains(&modified_filename, "xvid") {
            RsVideoCodec::XVID
        } else {
            RsVideoCodec::Unknown
        }
    }
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
pub enum RsAudio {
    #[strum(serialize = "Atmos")]
    Atmos,
    #[strum(serialize = "DDP5.1")]
    DDP51,
    #[strum(serialize = "DTSHD")]
    DTSHD,
    #[strum(serialize = "DTSX")]
    DTSX,
    #[strum(serialize = "DTS")]
    DTS,
    #[strum(serialize = "AC35.1")]
    AC351,
    #[strum(serialize = "AAC5.1")]
    AAC51,
    AAC,
    MP3,
    #[strum(default)]
    Custom(String),
    #[default]
    Unknown,
}

impl RsAudio {
    pub fn from_filename(filename: &str) -> Self {
        let modified_filename = filename.replace([' ', '-', '_'], ".").to_lowercase();
        if text_contains(&modified_filename, "atmos") {
            RsAudio::Atmos
        } else if text_contains(&modified_filename, "ddp5.1")
            || text_contains(&modified_filename, "ddp51")
            || text_contains(&modified_filename, "dolby.digital.plus.5.1")
            || text_contains(&modified_filename, "dd51")
        {
            RsAudio::DDP51
        } else if text_contains(&modified_filename, "dtshd") {
            RsAudio::DTSHD
        } else if text_contains(&modified_filename, "dtsx") {
            RsAudio::DTSX
        } else if text_contains(&modified_filename, "dts") {
            RsAudio::DTS
        } else if text_contains(&modified_filename, "ac35.1")
            || text_contains(&modified_filename, "ac3.5.1")
        {
            RsAudio::AC351
        } else if text_contains(&modified_filename, "aac5.1")
            || text_contains(&modified_filename, "aac51")
        {
            RsAudio::AAC51
        } else if text_contains(&modified_filename, "aac") {
            RsAudio::AAC
        } else if text_contains(&modified_filename, "mp3") {
            RsAudio::MP3
        } else {
            RsAudio::Unknown
        }
    }

    pub fn list_from_filename(filename: &str) -> Vec<Self> {
        let mut result = vec![];
        let modified_filename = filename.replace([' ', '-', '_'], ".").to_lowercase();
        if text_contains(&modified_filename, "atmos") {
            result.push(RsAudio::Atmos);
        }
        if text_contains(&modified_filename, "ddp5.1") {
            result.push(RsAudio::DDP51);
        }
        if text_contains(&modified_filename, "dtshd") {
            result.push(RsAudio::DTSHD);
        }
        if text_contains(&modified_filename, "dtsx") {
            result.push(RsAudio::DTSX);
        }
        if text_contains(&modified_filename, "dts") {
            result.push(RsAudio::DTS);
        }
        if text_contains(&modified_filename, "ac35.1")
            || text_contains(&modified_filename, "ac3.5.1")
        {
            result.push(RsAudio::AC351);
        }
        result
    }
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum VideoOverlayPosition {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
    BottomCenter,
    TopCenter,
    Center,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum VideoAlignment {
    #[default]
    Center,
    Left,
    Right,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum VideoOverlayType {
    #[default]
    Watermark,

    File,
}

impl VideoOverlayPosition {
    pub fn as_filter(&self, margin: f64) -> String {
        match self {
            VideoOverlayPosition::TopLeft => format!("main_w*{}:main_h*{}", margin, margin),
            VideoOverlayPosition::TopRight => format!("(main_w-w):min(main_h,main_w)*{}", margin),
            VideoOverlayPosition::BottomLeft => format!("main_w*{}:(main_h-h)", margin),
            VideoOverlayPosition::BottomRight => "(main_w-w):(main_h-h)".to_string(),
            VideoOverlayPosition::BottomCenter => format!("main_w*{}:(main_h-h)", margin), //TODO
            VideoOverlayPosition::TopCenter => format!("main_w*{}:main_h*{}", margin, margin), //TODO
            VideoOverlayPosition::Center => format!("main_w*{}:main_h*{}", margin, margin), //TODO
        }
    }
    pub fn as_ass_alignment(&self) -> String {
        match self {
            VideoOverlayPosition::TopLeft => String::from("7"),
            VideoOverlayPosition::TopCenter => String::from("8"),
            VideoOverlayPosition::TopRight => String::from("9"),
            VideoOverlayPosition::Center => String::from("5"),
            VideoOverlayPosition::BottomLeft => String::from("1"),
            VideoOverlayPosition::BottomCenter => String::from("2"),
            VideoOverlayPosition::BottomRight => String::from("3"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct VideoConvertInterval {
    pub start: f64,
    pub duration: Option<f64>,
    /// will default to current input
    pub input: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]

pub struct VideoOverlay {
    #[serde(rename = "type")]
    pub kind: VideoOverlayType,
    pub path: String,
    #[serde(default)]
    pub position: VideoOverlayPosition,
    pub margin: Option<f64>,
    pub ratio: f32,
    pub opacity: f32,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoTextOverlay {
    pub text: String,
    pub font_color: Option<String>,
    pub font: Option<String>,
    #[serde(default)]
    pub position: VideoOverlayPosition,
    pub margin_vertical: Option<i32>,
    pub margin_horizontal: Option<i32>,
    pub margin_right: Option<i32>,
    pub margin_bottom: Option<i32>,
    pub font_size: i32,
    pub opacity: Option<f32>,
    pub shadow_color: Option<String>,
    pub shado_opacity: Option<f32>,
    pub start: Option<u32>,
    pub end: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoConvertRequest {
    pub id: String,
    pub format: RsVideoFormat,
    pub codec: Option<RsVideoCodec>,
    pub crf: Option<u16>,
    /// Target quality: the VMAF score (0 to 100) the converted video must keep against
    /// its source, 95 being "no visible difference" at a normal viewing distance. When
    /// set, the converter picks the highest `crf` that keeps it (measured on samples)
    /// and `crf` is ignored. A converter that cannot measure it uses `crf`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vmaf: Option<f32>,
    /// The least the converted file must save, in percent of the source's size (0 to
    /// 100): a conversion saving less ends `canceled`, keeping only the source (no new
    /// media), its last progress giving the percent it saved (`ConvertProgress::gain`).
    /// Checked on the converted file, and before converting when the converter measures a
    /// `vmaf` (estimated from its samples, without `denoise`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_gain: Option<f32>,
    /// Noise removed from the picture before encoding: a smaller file, smoother picture.
    /// With a `vmaf`, applied to the conversion only, after the `crf` is found without it
    /// (the measure compares to the source, noise included).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub denoise: Option<VideoDenoise>,
    #[serde(default)]
    pub no_audio: bool,
    pub width: Option<String>,
    pub height: Option<String>,
    pub framerate: Option<u16>,
    pub crop_width: Option<u16>,
    pub crop_height: Option<u16>,
    pub aspect_ratio: Option<String>,
    pub aspect_ratio_alignment: Option<VideoAlignment>,
    pub overlay: Option<VideoOverlay>,
    pub texts: Option<Vec<VideoTextOverlay>>,
    #[serde(default)]
    pub intervals: Vec<VideoConvertInterval>,
}

/// How much noise a conversion removes ([`VideoConvertRequest::denoise`]).
#[derive(
    Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, strum_macros::Display, EnumString,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum VideoDenoise {
    Light,
    Medium,
    Strong,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsVideoTranscodeJob {
    pub source: RsRequest,
    pub request: VideoConvertRequest,
}
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsVideoTranscodeJobPluginRequest {
    pub job: RsVideoTranscodeJob,
    pub credentials: PluginCredential,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsVideoTranscodeJobPluginAction {
    pub job_id: String,
    pub credentials: PluginCredential,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsVideoTranscodeJobStatus {
    pub id: String,
    pub status: RsVideoTranscodeStatus,
    /// The whole job's progress: from 0 to 1 (older services give 0 to 100).
    pub progress: f32,
    /// Seconds left until the job ends, when the service can tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<u64>,
}

#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    PartialEq,
    strum_macros::Display,
    strum_macros::EnumString,
    Default,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum RsVideoTranscodeStatus {
    #[default]
    Pending,
    Downloading,
    Queued,
    Processing,
    Completed,
    Failed,
    Canceled,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsVideoCapabilities {
    pub video_codecs: Vec<RsVideoCodec>,
    pub video_codecs_hw: Vec<RsVideoCodec>,
    pub audio_codecs: Vec<RsAudio>,
    pub video_formats: Vec<RsVideoFormat>,
    pub max_duration: Option<u32>,
    pub max_concurrent_jobs: Option<u16>,
}

/// A plugin that converts videos, as a library lists them
/// (`GET /libraries/{id}/plugins/videoconvert`): a client offers it as a converter
/// (`POST .../medias/{id}/convert/plugin/{plugin id}`).
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoConvertPlugin {
    pub id: String,
    pub name: String,
    /// The name of the credential it uses, if any.
    pub credential: Option<String>,
    /// What it can make, when the list says (`GET .../videoconvert/{plugin id}/capabilities`
    /// otherwise).
    pub capabilities: Option<RsVideoCapabilities>,
}

#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    PartialEq,
    strum_macros::Display,
    strum_macros::EnumString,
    Default,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum RsVideoTranscodeCancelResponse {
    #[default]
    NotFound,
    Cancelled,
    Error,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_capabilities_serializes_max_concurrent_jobs() {
        let caps = RsVideoCapabilities {
            max_concurrent_jobs: Some(0),
            ..Default::default()
        };

        let json = serde_json::to_string(&caps).unwrap();
        assert!(json.contains("\"maxConcurrentJobs\":0"));
    }

    #[test]
    fn convert_request_vmaf_is_optional() {
        let request: VideoConvertRequest =
            serde_json::from_str(r#"{"id":"a","format":"mp4","crf":28}"#).unwrap();
        assert_eq!(request.vmaf, None);
        assert!(!serde_json::to_string(&request).unwrap().contains("vmaf"));

        let request: VideoConvertRequest =
            serde_json::from_str(r#"{"id":"a","format":"mp4","vmaf":95.5}"#).unwrap();
        assert_eq!(request.vmaf, Some(95.5));
        assert!(serde_json::to_string(&request).unwrap().contains("\"vmaf\":95.5"));
    }
}
