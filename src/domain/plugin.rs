//! Plugins as the server stores and reports them.

use serde::{Deserialize, Serialize};

use super::{credential::Credential, ElementAction};
use crate::{CredentialType, CustomParam, PluginInformation, PluginSignIn, PluginType};

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct PluginWithCredential {
    pub plugin: Plugin,
    pub credential: Option<Credential>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub repo: Option<String>,
    pub repov: Option<String>,
    pub capabilities: Vec<PluginType>,
    pub settings: PluginSettings,
    pub libraries: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,

    pub installed: bool,
    pub publisher: Option<String>,
    pub version: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_type: Option<CredentialType>,
    /// What the user does to connect the plugin's credential (the plugin's
    /// `credential_help`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_help: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<CustomParam>,
    /// The sites the plugin reads (the plugin's `domains`): a session stored for one of
    /// them (`PUT /sessions`) signs the plugin in, so an app can offer to sign in on the
    /// site itself instead of asking for a credential.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    /// Whether the plugin's site wants the user signed in (the plugin's `sign_in`): an
    /// app shows Sign in by default when it is required. Left out of the JSON when
    /// `None`.
    #[serde(default, skip_serializing_if = "PluginSignIn::is_none")]
    pub sign_in: PluginSignIn,
}

/// A plugin of a library that reads the pages of some sites
/// (`GET /libraries/:id/plugins/pages`): an app showing a page of one of them offers to
/// add it with the plugin. The app looks for the page's site itself, so the server isn't
/// told the pages the user opens.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PagePlugin {
    pub id: String,
    pub name: String,
    /// Its sites, each a domain covering its subdomains (`a.example` covers
    /// `www.a.example`), followed by a path when only the pages under it are read
    /// (`a.example/novel`).
    #[serde(default)]
    pub domains: Vec<String>,
}

impl From<PluginInformation> for PluginForUpdate {
    fn from(infos: PluginInformation) -> Self {
        Self {
            credential_type: infos.credential_kind,
            description: Some(infos.description),
            version: Some(infos.version),
            capabilities: Some(infos.capabilities),
            ..Default::default()
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PluginForInstall {
    pub path: String,
    #[serde(rename = "type")]
    pub kind: PluginType,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PluginRepoAdd {
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PluginForAdd {
    pub name: String,
    pub path: String,
    pub repo: Option<String>,
    pub repov: Option<String>,
    pub version: u16,
    pub description: String,
    pub credential_type: Option<CredentialType>,
    pub capabilities: Vec<PluginType>,
    pub settings: PluginSettings,
    pub libraries: Vec<String>,
    pub credential: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<CustomParam>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PluginForInsert {
    pub id: String,
    pub plugin: PluginForAdd,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PluginForUpdate {
    pub name: Option<String>,
    pub version: Option<u16>,
    pub description: Option<String>,
    pub path: Option<String>,
    pub repo: Option<String>,
    pub repov: Option<String>,
    pub capabilities: Option<Vec<PluginType>>,
    pub settings: Option<PluginSettings>,

    pub credential_type: Option<CredentialType>,
    pub credential: Option<String>,
    #[serde(default)]
    pub remove_credential: bool,

    pub params: Option<Vec<CustomParam>>,

    pub libraries: Option<Vec<String>>,
    pub add_libraries: Option<Vec<String>>,
    pub remove_libraries: Option<Vec<String>>,
    /// For an image classification model: the libraries this update assigns it to
    /// (in `libraries` or `add_libraries`, not assigned before) get only their medias
    /// added from now on tagged, not those they already hold. Without it, a model
    /// newly assigned tags every media of the library in the background. Libraries
    /// already assigned keep their choice.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_new_medias: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PluginSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bgr: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalize: Option<bool>,
}

/// Event sent when a plugin is added, changed or removed.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LibraryMessage {
    pub action: ElementAction,
    pub plugin: Plugin,
}

#[cfg(test)]
mod domains_tests {
    use super::*;

    #[test]
    fn a_plugin_lists_its_domains_when_it_has_some() {
        let plugin = Plugin::default();
        assert!(!serde_json::to_string(&plugin).unwrap().contains("domains"));
        let plugin = Plugin {
            domains: vec!["a.example".into()],
            sign_in: PluginSignIn::Optional,
            ..Default::default()
        };
        let json = serde_json::to_string(&plugin).unwrap();
        assert!(json.contains(r#""domains":["a.example"]"#));
        assert!(json.contains(r#""signIn":"optional""#));
        let read: Plugin = serde_json::from_str(&json).unwrap();
        assert_eq!(read.domains, ["a.example"]);
        assert_eq!(read.sign_in, PluginSignIn::Optional);
    }
}
