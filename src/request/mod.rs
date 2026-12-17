use std::{collections::HashMap, str::FromStr};

use crate::domain::media::{FileEpisode, MediaForUpdate};
use crate::lookup::RsLookupMatchType;
use crate::{CustomParamTypes, PluginCredential, RsFileType, RsVideoFormat};
use crate::{RsAudio, RsResolution, RsVideoCodec};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum_macros::EnumString;
use urlencoding::decode;

pub mod error;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsCookie {
    pub domain: String,
    pub http_only: bool,
    pub path: String,
    pub secure: bool,
    pub expiration: Option<f64>,
    pub name: String,
    pub value: String,
}

impl FromStr for RsCookie {
    type Err = error::RequestError;
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        //let [domain, httpOnly, path, secure, expiration, name, value ] = line.split(';');
        let mut splitted = line.split(';');
        Ok(RsCookie {
            domain: splitted
                .next()
                .ok_or(error::RequestError::UnableToParseCookieString(
                    "domain".to_owned(),
                    line.to_owned(),
                ))?
                .to_owned(),
            http_only: "true"
                == splitted
                    .next()
                    .ok_or(error::RequestError::UnableToParseCookieString(
                        "http_only".to_owned(),
                        line.to_owned(),
                    ))?,
            path: splitted
                .next()
                .ok_or(error::RequestError::UnableToParseCookieString(
                    "path".to_owned(),
                    line.to_owned(),
                ))?
                .to_owned(),
            secure: "true"
                == splitted
                    .next()
                    .ok_or(error::RequestError::UnableToParseCookieString(
                        "secure".to_owned(),
                        line.to_owned(),
                    ))?,
            expiration: {
                let t = splitted
                    .next()
                    .ok_or(error::RequestError::UnableToParseCookieString(
                        "expiration".to_owned(),
                        line.to_owned(),
                    ))?
                    .to_owned();
                if t.is_empty() {
                    None
                } else {
                    Some(t.parse().map_err(|_| {
                        error::RequestError::UnableToParseCookieString(
                            "expiration parsing".to_owned(),
                            line.to_owned(),
                        )
                    })?)
                }
            },
            name: splitted
                .next()
                .ok_or(error::RequestError::UnableToParseCookieString(
                    "name".to_owned(),
                    line.to_owned(),
                ))?
                .to_owned(),
            value: splitted
                .next()
                .ok_or(error::RequestError::UnableToParseCookieString(
                    "value".to_owned(),
                    line.to_owned(),
                ))?
                .to_owned(),
        })
    }
}

impl RsCookie {
    pub fn netscape(&self) -> String {
        let second = if self.domain.starts_with('.') {
            "TRUE"
        } else {
            "FALSE"
        };
        let secure = if self.secure { "TRUE" } else { "FALSE" };
        let expiration = if let Some(expiration) = self.expiration {
            (expiration as u32).to_string()
        } else {
            "".to_owned()
        };
        //return [domain, domain.startsWith('.') ? 'TRUE' : 'FALSE', path, secure ? 'TRUE' : 'FALSE', expiration.split('.')[0], name, value].join('\t')
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.domain, second, self.path, secure, expiration, self.name, self.value
        )
    }

    pub fn header(&self) -> String {
        format!("{}={}", self.name, self.value)
    }
}

pub trait RsCookies {
    fn header_value(&self) -> String;
    fn headers(&self) -> (String, String);
}

impl RsCookies for Vec<RsCookie> {
    fn header_value(&self) -> String {
        self.iter()
            .map(|t| t.header())
            .collect::<Vec<String>>()
            .join("; ")
    }

    fn headers(&self) -> (String, String) {
        (
            "cookie".to_owned(),
            self.iter()
                .map(|t| t.header())
                .collect::<Vec<String>>()
                .join("; "),
        )
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRequest {
    pub upload_id: Option<String>,
    /// The id the media will have once downloaded into a library: the server sets it
    /// when it accepts the download (a client's is replaced), answers it at once, and
    /// gives it on every progress event of the download (`RsProgress::media`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_id: Option<String>,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default)]
    pub status: RsRequestStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_name: Option<String>,

    /// The link stays valid and can be stored: true for a page link or a magnet, false for
    /// a signed or expiring file link, or a search result's token link. Checked only when
    /// the server stores a link (a virtual library); a plugin that can turn its links into
    /// permanent ones implements `request_permanent`.
    #[serde(default)]
    pub permanent: bool,
    /// With [`RsRequestStatus::RequireUser`]: what a person must do, and where.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub require_user: Option<RsRequireUser>,
    /// If true can be played/downloaded instantly (streamable link, no need to add to service first)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instant: Option<bool>,

    pub json_body: Option<Value>,
    #[serde(default)]
    pub method: RsRequestMethod,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub referer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<(String, String)>>,
    /// some downloader like YTDL require detailed cookies. You can create Header equivalent  with `headers` fn on the vector
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookies: Option<Vec<RsCookie>>,
    /// A video read from a streaming manifest (DASH or HLS) by the server's yt-dlp,
    /// instead of opening `url`; with the request's `headers`, `cookies` and `referer`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<RsRequestManifest>,
    /// If must choose between multiple files. Recall plugin with a `selected_file` containing one of the name in this list to get link
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<RsRequestFiles>>,
    /// How many files it has, when its source knows it without listing them in `files` (a
    /// post of several photos, found online).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_count: Option<u32>,
    /// one of the `files` selected for download
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_file: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub people: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub albums: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub episode: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub movie: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book: Option<FileEpisode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<RsResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_format: Option<RsVideoFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub videocodec: Option<RsVideoCodec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<RsAudio>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<u64>,

    #[serde(default)]
    pub ignore_origin_duplicate: bool,

    // Download-specific fields
    /// The thumbnail, as a request. A client loads its `url` directly, unless it needs
    /// headers (a `referer`, `cookies` or `headers`), which a client can't send: then it
    /// shows it through the Redseat server
    /// (`GET /libraries/{id}/plugins/requests/thumbnail?request={JSON}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<Box<RsRequest>>,
    /// Of a thumbnail: the id of the small copy of it the Redseat server keeps, set by
    /// the server. Then a client shows it through the server, sending the thumbnail as
    /// it is: the copy answers even once `url` has expired.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_picture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// When the file was made (a post's date), in milliseconds since the epoch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<RsFileType>,

    // Lookup fields (text to search in database, NOT IDs)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags_lookup: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub people_lookup: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub albums_lookup: Option<Vec<String>>,
}

impl RsRequest {
    /// A plain request for `url`: a thumbnail any client loads directly, for one.
    pub fn from_url(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Default::default()
        }
    }

    /// Whether loading it needs headers a client can't send (a referer, cookies or
    /// headers): then a client shows a thumbnail through the Redseat server.
    pub fn needs_headers(&self) -> bool {
        self.referer.is_some()
            || self.cookies.as_ref().is_some_and(|c| !c.is_empty())
            || self.headers.as_ref().is_some_and(|h| !h.is_empty())
    }

    /// The request of its manifest's fallback file: the same request (headers, cookies,
    /// names) for the `fallback` link, without the manifest. `None` without one.
    pub fn manifest_fallback(&self) -> Option<RsRequest> {
        let url = self.manifest.as_ref()?.fallback.clone()?;
        Some(RsRequest {
            url,
            manifest: None,
            ..self.clone()
        })
    }

    pub fn set_cookies(&mut self, cookies: Vec<RsCookie>) {
        let mut existing = if let Some(headers) = &self.headers {
            headers.to_owned()
        } else {
            vec![]
        };
        existing.push(cookies.headers());
        self.headers = Some(existing);
    }

    pub fn filename_or_extract_from_url(&self) -> Option<String> {
        if self.filename.is_some() {
            self.filename.clone()
        } else {
            self.url
                .split('/')
                .last()
                .and_then(|segment| {
                    segment
                        .split('?')
                        .next()
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string())
                })
                .and_then(|potential| {
                    let extension = potential
                        .split('.')
                        .map(|t| t.to_string())
                        .collect::<Vec<String>>();
                    if extension.len() > 1
                        && extension.last().unwrap_or(&"".to_string()).len() > 2
                        && extension.last().unwrap_or(&"".to_string()).len() < 5
                    {
                        let decoded = decode(&potential)
                            .map(|x| x.into_owned())
                            .unwrap_or(potential); // Decodes the URL
                        Some(decoded)
                    } else {
                        None
                    }
                })
        }
    }

    pub fn parse_filename(&mut self) {
        if let Some(filename) = &self.filename {
            let resolution = RsResolution::from_filename(filename);
            if resolution != RsResolution::Unknown {
                self.resolution = Some(resolution);
            }
            let video_format = RsVideoFormat::from_filename(filename);
            if video_format != RsVideoFormat::Other {
                self.video_format = Some(video_format);
            }
            let videocodec = RsVideoCodec::from_filename(filename);
            if videocodec != RsVideoCodec::Unknown {
                self.videocodec = Some(videocodec);
            }
            let audio = RsAudio::list_from_filename(filename);
            if !audio.is_empty() {
                self.audio = Some(audio);
            }

            let re = Regex::new(r"(?i)s(\d+)e(\d+)").unwrap();
            if let Some(caps) = re.captures(filename) {
                self.season = caps[1].parse::<u32>().ok();
                self.episode = caps[2].parse::<u32>().ok();
            }
        }
    }

    pub fn parse_subfilenames(&mut self) {
        if let Some(ref mut files) = self.files {
            for file in files {
                file.parse_filename();
            }
        }
    }

    /// When a file has been selected from the `files` list via `selected_file`,
    /// copy the selected file's properties (mime, size, filename, season, episode, etc.)
    /// to the top-level request fields so downstream code uses the correct values.
    pub fn apply_selected_file_info(&mut self) {
        if let (Some(selected), Some(files)) = (&self.selected_file, &self.files) {
            if let Some(file) = files.iter().find(|f| f.name == *selected) {
                if file.mime.is_some() {
                    self.mime = file.mime.clone();
                }
                if file.size > 0 {
                    self.size = Some(file.size);
                }
                if self.filename.is_none() {
                    self.filename = Some(file.name.clone());
                }
                if self.season.is_none() {
                    self.season = file.season;
                }
                if self.episode.is_none() {
                    self.episode = file.episode;
                }
            }
        }
    }
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum RsRequestStatus {
    /// Not readable yet. The server reads it: its request plugins (again while a plugin
    /// changes the link), then its fallback (a page goes to yt-dlp, a direct file is
    /// final). A page link a plugin hands to another plugin is `unprocessed`.
    #[default]
    Unprocessed,
    /// Several files, one must be picked: the app (best file, or the user) sets
    /// `selected_file` to one of the `files`, then the same plugin processes it again.
    NeedFileSelection,
    /// A service must fetch it first (takes time, may use a slot). The user chooses; then
    /// the plugin's `request_add`, its progress, and `process` again once ready.
    RequireAdd,
    /// A person must act first: `require_user` says what to do and where. The user
    /// chooses; the app does the action.
    RequireUser,
    /// Readable, only through the server: the `url` or its `referer`, `cookies` or
    /// `headers` must not reach a user (a token in the URL, for one). The server streams it.
    FinalPrivate,
    /// Readable by anyone: the server can redirect a user to `url`.
    FinalPublic,
}

/// What a person must do before a [`RsRequestStatus::RequireUser`] request can be read,
/// and the URL to open for it.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RsRequireUser {
    pub action: RsUserAction,
    /// The page to open for `action`.
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum RsUserAction {
    /// An anti-bot check on the URL's domain. Once the user has solved it, the same
    /// request is processed again.
    Verify,
    /// Only the user's own browser can get the file (a login, a site that blocks servers).
    /// The app opens the URL in the user's browser; the request stops there.
    Browser,
}

/// The streaming manifest of a video ([`RsRequest::manifest`]), read by the server's
/// yt-dlp.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RsRequestManifest {
    pub kind: RsManifestKind,
    /// The manifest itself (the MPD XML or the M3U8 text): the request's `url` is then
    /// only a name, never opened, and the links in it must be absolute (`http(s)`).
    /// Absent: the request's `url` is the manifest's own link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// A plain file link, read instead (with the same headers and cookies) when reading
    /// the manifest fails: [`RsRequest::manifest_fallback`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, Copy, PartialEq, strum_macros::Display, EnumString,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum RsManifestKind {
    /// An MPEG-DASH manifest (MPD).
    Dash,
    /// An HLS playlist (M3U8).
    Hls,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum RsRequestMethod {
    #[default]
    Get,
    Post,
    Patch,
    Delete,
    Head,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRequestFiles {
    pub name: String,
    pub size: u64,

    pub mime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub people: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub albums: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub episode: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<RsResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_format: Option<RsVideoFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub videocodec: Option<RsVideoCodec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Vec<RsAudio>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<u64>,

    // Lookup fields (text to search in database, NOT IDs)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags_lookup: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub people_lookup: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub albums_lookup: Option<Vec<String>>,
}

impl RsRequestFiles {
    pub fn parse_filename(&mut self) {
        let resolution = RsResolution::from_filename(&self.name);
        if resolution != RsResolution::Unknown {
            self.resolution = Some(resolution);
        }
        let video_format = RsVideoFormat::from_filename(&self.name);
        if video_format != RsVideoFormat::Other {
            self.video_format = Some(video_format);
        }
        let videocodec = RsVideoCodec::from_filename(&self.name);
        if videocodec != RsVideoCodec::Unknown {
            self.videocodec = Some(videocodec);
        }
        let audio = RsAudio::list_from_filename(&self.name);
        if !audio.is_empty() {
            self.audio = Some(audio);
        }

        let re = Regex::new(r"(?i)s(\d+)e(\d+)").unwrap();
        if let Some(caps) = re.captures(&self.name) {
            self.season = caps[1].parse::<u32>().ok();
            self.episode = caps[2].parse::<u32>().ok();
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRequestPluginRequest {
    pub request: RsRequest,
    pub credential: Option<PluginCredential>,
    pub params: Option<HashMap<String, CustomParamTypes>>,
}

/// Groups multiple download requests together, optionally combining them into a single media item
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsGroupDownload {
    /// If true, all requests will be grouped into a single media item (album)
    #[serde(default)]
    pub group: bool,
    /// The group's thumbnail, as `RsRequest::thumbnail`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_thumbnail: Option<RsRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_mime: Option<String>,
    pub requests: Vec<RsRequest>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub infos: Option<MediaForUpdate>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_type: Option<RsLookupMatchType>,

    /// Of a person's medias found online: the library already has it (every file of it,
    /// when the source says how many). Set by the Redseat server in its answer, never by
    /// a plugin.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_library: bool,
}

/// Status of a processing task added via request_add
#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum RsProcessingStatus {
    #[default]
    Pending,
    Processing,
    Finished,
    Error,
    Paused,
}

/// Response from request_add plugin method
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRequestAddResponse {
    /// Processing ID returned by the plugin service
    pub processing_id: String,
    /// Initial status
    #[serde(default)]
    pub status: RsProcessingStatus,
    /// Relative ETA in milliseconds until completion (host converts to absolute timestamp)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<i64>,
}

/// Response from get_progress plugin method
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsProcessingProgress {
    /// Processing ID
    pub processing_id: String,
    /// Progress percentage (0-100)
    pub progress: u32,
    /// Current status
    pub status: RsProcessingStatus,
    /// Error message if status is Error
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Relative ETA in milliseconds until completion (host converts to absolute timestamp)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<i64>,
    /// Updated request with final URL when finished
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<Box<RsRequest>>,
}

/// Request for pause/remove/get_progress plugin methods
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsProcessingActionRequest {
    /// Processing ID to act on
    pub processing_id: String,
    /// Credential for the plugin
    pub credential: Option<PluginCredential>,
    /// Optional params
    pub params: Option<HashMap<String, CustomParamTypes>>,
}

#[cfg(test)]
mod tests {

    use self::error::RequestError;

    use super::*;

    #[test]
    fn test_cookie_parsing() -> Result<(), RequestError> {
        let parsed = RsCookie::from_str(".twitter.com;false;/;true;1722364794.437907;kdt;w1j")?;
        assert!(parsed.domain == ".twitter.com".to_owned());
        assert!(parsed.http_only == false);
        assert!(parsed.path == "/".to_owned());
        assert!(parsed.secure == true);
        assert!(parsed.expiration == Some(1722364794.437907));
        assert!(parsed.name == "kdt".to_owned());
        assert!(parsed.value == "w1j".to_owned());
        Ok(())
    }

    #[test]
    fn test_cookie_parsing_no_expi() -> Result<(), RequestError> {
        let parsed = RsCookie::from_str(".twitter.com;false;/;true;;kdt;w1j")?;
        assert!(parsed.domain == ".twitter.com".to_owned());
        assert!(parsed.http_only == false);
        assert!(parsed.path == "/".to_owned());
        assert!(parsed.secure == true);
        assert!(parsed.expiration == None);
        assert!(parsed.name == "kdt".to_owned());
        assert!(parsed.value == "w1j".to_owned());
        Ok(())
    }

    #[test]
    fn test_netscape() -> Result<(), RequestError> {
        let parsed = RsCookie::from_str(".twitter.com;false;/;true;1722364794.437907;kdt;w1j")?;
        assert!(parsed.netscape() == ".twitter.com\tTRUE\t/\tTRUE\t1722364794\tkdt\tw1j");
        Ok(())
    }
    #[test]
    fn test_netscape_doublequote() -> Result<(), RequestError> {
        let parsed = RsCookie::from_str(
            ".twitter.com;true;/;true;1726506480.700665;ads_prefs;\"HBESAAA=\"",
        )?;
        assert!(
            parsed.netscape() == ".twitter.com\tTRUE\t/\tTRUE\t1726506480\tads_prefs\t\"HBESAAA=\""
        );
        Ok(())
    }

    #[test]
    fn test_parse_filename() -> Result<(), RequestError> {
        let req = RsRequest {
            url: "http://www.test.com/filename.mp4?toto=3".to_string(),
            filename: Some("test.mkv".to_owned()),
            ..Default::default()
        };
        assert_eq!(
            req.filename_or_extract_from_url(),
            Some("test.mkv".to_string())
        );
        let req = RsRequest {
            url: "http://www.test.com/filename.mp4?toto=3".to_string(),
            ..Default::default()
        };
        assert_eq!(
            req.filename_or_extract_from_url(),
            Some("filename.mp4".to_string()),
            "We are expecting a filename from the url"
        );
        let req = RsRequest {
            url: "http://www.test.com/notfilename?toto=3".to_string(),
            ..Default::default()
        };
        assert_eq!(
            req.filename_or_extract_from_url(),
            None,
            "Should return none as there is no filename with extensiopn in url"
        );
        let req = RsRequest {
            url: "http://www.test.com/notfilename.toolong?toto=3".to_string(),
            ..Default::default()
        };
        assert_eq!(
            req.filename_or_extract_from_url(),
            None,
            "Should return none as too long after dot is not an extension"
        );
        let req = RsRequest {
            url: "http://www.test.com/filename%20test.mp4?toto=3".to_string(),
            ..Default::default()
        };
        assert_eq!(
            req.filename_or_extract_from_url(),
            Some("filename test.mp4".to_string()),
            "Should decode URL-encoded filename"
        );
        Ok(())
    }

    #[test]
    fn test_header() -> Result<(), RequestError> {
        let parsed = vec![
            RsCookie::from_str(
                ".twitter.com;true;/;true;1726506480.700665;ads_prefs;\"HBESAAA=\"",
            )?,
            RsCookie::from_str(".twitter.com;false;/;true;1722364794.437907;kdt;w1j")?,
        ];
        println!("header: {}", parsed.header_value());
        assert!(parsed.header_value() == "ads_prefs=\"HBESAAA=\"; kdt=w1j");
        Ok(())
    }

    #[test]
    fn test_parse() -> Result<(), RequestError> {
        let mut req = RsRequest {
            filename: Some(
                "Shogun.2024.S01E01.Anjin.1080p.VOSTFR.DSNP.WEB-DL.DDP5.1.H.264-NTb.mkv".to_owned(),
            ),
            ..Default::default()
        };
        req.parse_filename();
        assert_eq!(req.season.unwrap(), 1);
        assert_eq!(req.episode.unwrap(), 1);
        assert_eq!(req.resolution.unwrap(), RsResolution::FullHD);
        assert_eq!(req.videocodec.unwrap(), RsVideoCodec::H264);
        assert_eq!(req.video_format.unwrap(), RsVideoFormat::Mkv);
        assert_eq!(req.audio.unwrap().len(), 1);
        Ok(())
    }

    #[test]
    fn manifest_fallback_is_the_same_request_for_the_fallback_link() {
        let request = RsRequest {
            url: "https://a.example/p/1/1.mp4".into(),
            headers: Some(vec![("User-Agent".into(), "Mozilla/5.0".into())]),
            filename: Some("1.mp4".into()),
            manifest: Some(RsRequestManifest {
                kind: RsManifestKind::Dash,
                data: Some("<MPD/>".into()),
                fallback: Some("https://cdn.a.example/1.mp4".into()),
            }),
            ..Default::default()
        };
        let fallback = request.manifest_fallback().expect("a fallback");
        assert_eq!(fallback.url, "https://cdn.a.example/1.mp4");
        assert_eq!(fallback.manifest, None);
        assert_eq!(fallback.headers, request.headers);
        assert_eq!(fallback.filename, request.filename);

        let mut without = request.clone();
        without.manifest.as_mut().unwrap().fallback = None;
        assert_eq!(without.manifest_fallback(), None);
        assert_eq!(RsRequest::default().manifest_fallback(), None);
    }

    #[test]
    fn test_parse2() -> Result<(), RequestError> {
        let mut req = RsRequest {
            filename: Some("Shogun.2024.S01E05.MULTi.HDR.DV.2160p.WEB.H265-FW".to_owned()),
            ..Default::default()
        };
        req.parse_filename();
        assert_eq!(req.season.expect("a season"), 1);
        assert_eq!(req.episode.expect("an episode"), 5);
        assert_eq!(req.resolution.expect("a resolution"), RsResolution::UHD);
        assert_eq!(req.videocodec.expect("a videocodec"), RsVideoCodec::H265);

        Ok(())
    }
}
