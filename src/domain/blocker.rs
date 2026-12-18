//! What the server needs a person for before some of its work can go on: a
//! [`Blocker`], an anti-bot check on a site ([`BlockerNeed::Verify`]) or a sign-in
//! ([`BlockerNeed::SignIn`]), with the work waiting on it ([`BlockedWork`]). Once a
//! person has done it, the server runs the waiting work again by itself.
//!
//! A check is solved by a [`SiteSession`]: the cookies a browser got by passing it, and
//! that browser's exact user agent. The server keeps one per domain and sends it with
//! its own reads and plugins' requests to that domain.

use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumString};

use super::ElementAction;
use crate::request::RsCookie;

/// What a browser that passed a site's anti-bot check has: the site's cookies and the
/// browser's exact user agent (the same cookies with another user agent get the check
/// again). It also needs the server's IP address: the check must be passed from it.
///
/// One per domain on the server, used for that domain and its subdomains, until the
/// site stops accepting it.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SiteSession {
    /// The site's domain, lowercase, without a leading dot (`a.example`).
    pub domain: String,
    /// The `navigator.userAgent` of the browser that passed the check.
    pub user_agent: String,
    pub cookies: Vec<RsCookie>,
    /// When the server stored it (ms since epoch). Set by the server.
    #[serde(default)]
    pub stored: i64,
}

/// Something only a person can do, and the work waiting on it.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Blocker {
    pub id: String,
    pub need: BlockerNeed,
    /// When it was first met (ms since epoch).
    pub opened: i64,
    /// The work that goes on once it is done.
    #[serde(default)]
    pub waiting: Vec<BlockedWork>,
}

/// What a person must do.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum BlockerNeed {
    /// Pass the anti-bot check of `domain`, opening `url`, then give the server the
    /// browser's session ([`SiteSession`]).
    Verify { domain: String, url: String },
    /// Sign in for `plugin`: its credential was refused (`credential`, the site's
    /// `reason`), or it has none. Changing or giving the credential does it.
    #[serde(rename_all = "camelCase")]
    SignIn {
        plugin: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credential: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
}

/// A piece of work waiting on a [`Blocker`], as people see it.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BlockedWork {
    pub kind: BlockedWorkKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    /// What it is about: a file's or a post's name, a person's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Display, EnumString)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum BlockedWorkKind {
    /// A download into a library.
    Download,
    /// An import from the people import queue.
    QueueImport,
    /// What a person's follow auto imports.
    AutoImport,
    /// A follow's daily check.
    FollowCheck,
    /// A search of a person's medias or titles online (Found Online).
    PersonSearch,
}

/// The `blockers` server event: blockers met (`Added`), work added to or leaving one
/// (`Updated`), done or dismissed (`Deleted`).
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BlockersMessage {
    pub blockers: Vec<BlockerWithAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BlockerWithAction {
    pub action: ElementAction,
    pub blocker: Blocker,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_verify_blocker_reads_and_writes_camel_case() {
        let blocker = Blocker {
            id: "b1".into(),
            need: BlockerNeed::Verify {
                domain: "a.example".into(),
                url: "https://a.example/p/1".into(),
            },
            opened: 5,
            waiting: vec![BlockedWork {
                kind: BlockedWorkKind::QueueImport,
                library: Some("lib".into()),
                name: Some("A post".into()),
            }],
        };
        let value = serde_json::to_value(&blocker).unwrap();
        assert_eq!(
            value,
            json!({
                "id": "b1",
                "need": {"type": "verify", "domain": "a.example", "url": "https://a.example/p/1"},
                "opened": 5,
                "waiting": [{"kind": "queueImport", "library": "lib", "name": "A post"}]
            })
        );
        assert_eq!(serde_json::from_value::<Blocker>(value).unwrap(), blocker);
    }

    #[test]
    fn a_sign_in_without_credential_leaves_it_out() {
        let need = BlockerNeed::SignIn {
            plugin: "p1".into(),
            credential: None,
            reason: None,
        };
        let value = serde_json::to_value(&need).unwrap();
        assert_eq!(value, json!({"type": "signIn", "plugin": "p1"}));
        assert_eq!(serde_json::from_value::<BlockerNeed>(value).unwrap(), need);
    }

    #[test]
    fn a_session_given_by_an_app_needs_no_stored_date() {
        let session: SiteSession = serde_json::from_value(json!({
            "domain": "a.example",
            "userAgent": "Mozilla/5.0",
            "cookies": [{"domain": ".a.example", "httpOnly": true, "path": "/", "secure": true,
                         "expiration": null, "name": "check", "value": "v"}]
        }))
        .unwrap();
        assert_eq!(session.stored, 0);
        assert_eq!(session.cookies[0].name, "check");
    }
}
