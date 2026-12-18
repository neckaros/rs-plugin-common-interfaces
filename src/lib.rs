use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum_macros::EnumString;

pub use domain::{
    element_type::ElementType,
    external_images::{ExternalImage, ImageType},
    other_ids::OtherIds,
};
pub use http::{RsHttpRequest, RsHttpResponse};
pub use lookup::{
    RsLookupBook, RsLookupEpisode, RsLookupMatchType, RsLookupMedia, RsLookupMovie, RsLookupPerson,
    RsLookupPersonFilter, RsLookupQuery, RsLookupSerie, RsLookupSerieFilter, RsLookupSerieSeason,
    RsLookupSong, RsLookupSourceResult, RsLookupTagFilter, RsLookupWrapper,
};
pub use request::{
    RsCookie, RsCookies, RsManifestKind, RsRequest, RsRequestFiles, RsRequestManifest,
    RsRequestPluginRequest, RsRequestStatus, RsRequireUser, RsUserAction,
};
pub use url::{RsLink, RsLinkType};

pub use video::{RsAudio, RsResolution, RsVideoCodec, RsVideoFormat};

#[cfg(feature = "rusqlite")]
pub mod rusqlite;

pub mod http;
pub mod lookup;
pub mod provider;
pub mod request;
pub mod url;

pub mod video;

pub mod domain;

pub const INTERFACE_VERSION: u16 = 1;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomParam {
    pub name: String,
    pub param: CustomParamTypes,
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PluginInformation {
    pub name: String,
    pub capabilities: Vec<PluginType>,
    pub publisher: String,
    pub description: String,
    pub credential_kind: Option<CredentialType>,
    /// What the user does to connect the plugin's credential, shown with the
    /// credential's form: which cookie to copy, where to find a token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_help: Option<String>,
    pub repo: Option<String>,
    pub oauth_url: Option<String>,
    pub version: u16,

    #[serde(default)]
    pub settings: Vec<CustomParam>,

    pub interface_version: u16,

    /// How many instances of the plugin the server may run at the same time. The server
    /// keeps the number within its own bounds and uses its default when `None`. `Some(1)`
    /// runs calls one at a time, for a plugin whose service allows a single session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_instances: Option<u16>,

    /// The sites the plugin reads, each a domain covering its subdomains
    /// (`a.example` covers `www.a.example`). For these only, the server adds the session
    /// a person stored for the site (its cookies and user agent) to the plugin's calls
    /// through `rs_http_request` (see [`http`]). The plugin never sees the session.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,

    /// Whether the plugin's site wants the user signed in, through a session stored for
    /// one of its `domains` (an app's sign-in window on the site). Left out of the JSON
    /// when `None`.
    #[serde(default, skip_serializing_if = "PluginSignIn::is_none")]
    pub sign_in: PluginSignIn,
}

/// How much a plugin needs the user signed in on its site, through a session stored for
/// one of its domains. A credential the plugin asks for is told by
/// [`PluginInformation::credential_kind`] instead.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum PluginSignIn {
    /// No account: the site is read without signing in (its domains may still get the
    /// session of an anti-bot check).
    #[default]
    None,
    /// Signed in, the site shows more.
    Optional,
    /// The site is read only signed in: an app shows its Sign in by default.
    Required,
}

impl PluginSignIn {
    pub fn is_none(&self) -> bool {
        *self == Self::None
    }
}

impl PluginInformation {
    pub fn capabilities_tostring(&self) -> String {
        self.capabilities
            .iter()
            .map(|plugin| plugin.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum PluginType {
    ImageClassification,
    UrlParser,
    Request,
    Lookup,
    LookupMetadata,
    Provider,
    VideoConvert,
    #[default]
    Other,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRemainingCredits {
    pub number: u64,
    pub unit: String,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase", tag = "type")]
#[strum(serialize_all = "camelCase")]
pub enum CredentialType {
    Url,
    Password,
    Oauth {
        /// Oauth url to get code from user; use #redirecturi# in the url
        url: String,
    },
    /// The cookies of a browser signed in to the site. The credential's `password`
    /// holds them as Netscape cookies.txt text, and `settings.userAgent` the user
    /// agent of the browser they came from.
    Cookies {
        /// The site's sign-in page, where the user signs in before copying them.
        url: String,
    },
    #[default]
    Token,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum CustomParamTypes {
    Text(Option<String>),
    Url(Option<String>),
    Integer(Option<i64>),
    UInteger(Option<u64>),
    Float(Option<f64>),
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PluginCredential {
    pub kind: CredentialType,
    pub login: Option<String>,
    pub password: Option<String>,
    pub settings: Value,
    pub user_ref: Option<String>,
    pub refresh_token: Option<String>,
    pub expires: Option<i64>,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[strum(serialize_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub enum RsFileType {
    Directory,
    Photo,
    Video,
    Archive,
    Album,
    Book,
    #[default]
    Other,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum MediaType {
    Movie,
    Episode,
    Book,
    Song,
    #[strum(default)]
    Custom(String),
    #[default]
    Unknown,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum Gender {
    Male,
    Female,
    Animal,
    Other,
    #[strum(default)]
    Custom(String),
    #[default]
    Unknown,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsPluginRequest<T> {
    pub request: T,
    pub plugin_settings: Value,
    pub credential: Option<PluginCredential>,
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn plugin_information_without_max_instances_still_parses() {
        let infos: PluginInformation = serde_json::from_str(
            r#"{"name":"p","capabilities":[],"publisher":"x","description":"d","version":1,"interfaceVersion":1}"#,
        )
        .unwrap();
        assert_eq!(None, infos.max_instances);
        assert!(!serde_json::to_string(&infos).unwrap().contains("maxInstances"));

        let infos = PluginInformation { max_instances: Some(1), ..infos };
        let json = serde_json::to_string(&infos).unwrap();
        assert!(json.contains(r#""maxInstances":1"#));
    }

    #[test]
    fn plugin_information_says_how_much_it_needs_a_sign_in() {
        let infos: PluginInformation = serde_json::from_str(
            r#"{"name":"p","capabilities":[],"publisher":"x","description":"d","version":1,"interfaceVersion":1}"#,
        )
        .unwrap();
        assert_eq!(infos.sign_in, PluginSignIn::None);
        assert!(!serde_json::to_string(&infos).unwrap().contains("signIn"));
        let infos = PluginInformation {
            sign_in: PluginSignIn::Required,
            ..infos
        };
        let json = serde_json::to_string(&infos).unwrap();
        assert!(json.contains(r#""signIn":"required""#));
    }

    #[test]
    fn plugin_information_lists_its_domains_when_it_has_some() {
        let infos: PluginInformation = serde_json::from_str(
            r#"{"name":"p","capabilities":[],"publisher":"x","description":"d","version":1,"interfaceVersion":1}"#,
        )
        .unwrap();
        assert!(infos.domains.is_empty());
        assert!(!serde_json::to_string(&infos).unwrap().contains("domains"));

        let infos = PluginInformation {
            domains: vec!["a.example".into()],
            ..infos
        };
        let json = serde_json::to_string(&infos).unwrap();
        assert!(json.contains(r#""domains":["a.example"]"#));
    }

    #[test]
    fn resolution_parsing() {
        assert_eq!(
            RsResolution::from_filename("Test.2024.S01E01.1080p.VOSTFR.DSNP.WEB-DL.DDP5.1.H.264"),
            RsResolution::FullHD
        );
        assert_eq!(
            RsResolution::from_filename("Test.2024.S01E01_720p VOSTFR.DSNP.WEB-DL.DDP5.1.H.264"),
            RsResolution::HD
        );
        assert_eq!(
            RsResolution::from_filename("TestIn4k.2024.S01E01_VOSTFR.DSNP.WEB-DL.DDP5.1.H.264"),
            RsResolution::Unknown
        );
        assert_eq!(
            RsResolution::from_filename(
                "TestIn4k.2024.S01E01_4K_VOSTFR.DSNP.WEB-DL.DDP5.Atmos.1.H.264"
            ),
            RsResolution::UHD
        );
    }

    #[test]
    fn resolution_string() {
        assert_eq!("4K", RsResolution::UHD.to_string());
        assert_eq!(
            RsResolution::from_str("1080p").unwrap(),
            RsResolution::FullHD
        );
        assert_eq!(
            RsResolution::from_str("erzr").unwrap(),
            RsResolution::Custom("erzr".to_owned())
        );
    }
    #[test]
    fn audio_parsing() {
        assert_eq!(
            RsAudio::from_filename("Test.2024.S01E01.1080p.VOSTFR.DSNP.WEB-DL.DDP5.1.H.264"),
            RsAudio::DDP51
        );
        assert_eq!(
            RsAudio::from_filename("Test.2024.S01E01_720p VOSTFR.DSNP.WEB-DL.DDP5.1._atmos_H.264"),
            RsAudio::Atmos
        );
        let list = RsAudio::list_from_filename(
            "TestIn4k.2024.S01E01_4K_VOSTFR.DSNP.WEB-DL.DDP5.1.Atmos.H.264",
        );
        assert_eq!(list.len(), 2);
        assert!(list.contains(&RsAudio::Atmos));
        assert!(list.contains(&RsAudio::DDP51));
    }

    #[test]
    fn videocodec_parsing() {
        assert_eq!(
            RsVideoCodec::from_filename("Test.2024.S01E01.1080p.VOSTFR.DSNP.WEB-DL.DDP5.1.H.264"),
            RsVideoCodec::H264
        );
        assert_eq!(
            RsVideoCodec::from_filename("Test.2024.S01E01_720p VOSTFR.DSNP.WEB-DL.DDP5.1.HEVC"),
            RsVideoCodec::H265
        );
        assert_eq!(
            RsVideoCodec::from_filename("TestIn4k.2024.S01E01_VOSTFR.DSNP.WEB-DL.DDP5.1.X.265"),
            RsVideoCodec::H265
        );
    }

    #[test]
    fn video_format_parsing() {
        assert_eq!(
            RsVideoFormat::from_filename(
                "Test.2024.S01E01.1080p.VOSTFR.DSNP.WEB-DL.DDP5.1.H.264.mp4"
            ),
            RsVideoFormat::Mp4
        );
        assert_eq!(
            RsVideoFormat::from_filename(
                "Test.2024.S01E01_720p VOSTFR.DSNP.WEB-DL.DDP5.1._atmos_H.264"
            ),
            RsVideoFormat::Other
        );
        assert_eq!(
            RsVideoFormat::from_filename(
                "Test.2024.S01E01.1080p.VOSTFR.DSNP.WEB-DL.DDP5.1.H.264.WMV"
            ),
            RsVideoFormat::Wmv
        );

        assert_eq!(RsVideoFormat::Mp4.to_string(), "mp4");
        assert_eq!(RsVideoFormat::from_str("mkv").unwrap(), RsVideoFormat::Mkv);
    }
}
