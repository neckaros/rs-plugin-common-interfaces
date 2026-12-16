use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{CredentialType, PluginCredential};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Credential {
    pub id: String,
    pub name: String,
    pub source: String,
    #[serde(rename = "type")]
    pub kind: CredentialType,
    pub login: Option<String>,
    pub password: Option<String>,
    pub settings: Value,
    pub user_ref: Option<String>,
    pub refresh_token: Option<String>,
    pub expires: Option<i64>,
    /// When a plugin refused the credential (ms since epoch): it answered 401. The
    /// server sends it to no plugin until the credential is changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<i64>,
    /// Why: the plugin's message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused_reason: Option<String>,
}

impl From<Credential> for PluginCredential {
    fn from(credential: Credential) -> Self {
        PluginCredential {
            kind: credential.kind,
            login: credential.login,
            password: credential.password,
            settings: credential.settings,
            user_ref: credential.user_ref,
            refresh_token: credential.refresh_token,
            expires: credential.expires,
        }
    }
}
