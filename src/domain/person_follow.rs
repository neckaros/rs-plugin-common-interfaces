//! A person followed on a lookup plugin: the Redseat server checks it once a day for
//! what the plugin finds new (the posts of their Instagram, the books, movies or shows
//! of an author or an actor). Following, it waits in the library's import queue for
//! the user to import or dismiss ([`PersonQueued`]); auto importing, it is added at
//! once, tagged with the person.

use serde::{Deserialize, Serialize};

use crate::domain::ElementAction;
use crate::lookup::RsLookupMetadataResultWrapper;
use crate::request::RsRequest;

/// What a follow's checks do with what they find new.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum PersonFollowMode {
    /// Added to the library at once ("Auto import"). A follow made before the modes
    /// existed auto imports.
    #[default]
    Import,
    /// Put in the library's import queue, for the user to import or dismiss
    /// ("Follow").
    Queue,
}

/// A person followed on a lookup plugin (`/libraries/{id}/people/{person}/follows`).
///
/// A check reads the first page the plugin finds for the person and queues or adds
/// (`mode`) each item it has not seen yet; what it found when the person was followed
/// counts as seen. An item already in the library (added by hand) is not an error. In
/// a library of photos, the plugin's media lookup finds posts; in a library of books,
/// movies or shows, its metadata search finds the person's titles.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonFollow {
    pub id: String,
    /// The person's id in the library.
    pub person: String,
    /// The lookup plugin's id: a source id of the person's lookup.
    pub plugin: String,
    #[serde(default)]
    pub mode: PersonFollowMode,
    /// When it was followed (ms).
    pub created: i64,
    /// When it was last checked (ms), successfully or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_checked: Option<i64>,
    /// What its checks added (medias or titles) or queued since it was followed.
    #[serde(default)]
    pub added: u32,
    /// The checks that failed in a row: each one waits longer before the next.
    #[serde(default)]
    pub failures: u32,
    /// Why the last check failed, while it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// The body of `POST /libraries/{id}/people/{person}/follows`. Following again on the
/// same plugin keeps the follow, in the mode asked.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonFollowForAdd {
    /// The lookup plugin's id.
    pub plugin: String,
    #[serde(default)]
    pub mode: PersonFollowMode,
}

/// The `person_follows` server event: follows added, removed or checked.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PersonFollowsMessage {
    pub library: String,
    pub follows: Vec<PersonFollowWithAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PersonFollowWithAction {
    pub action: ElementAction,
    pub follow: PersonFollow,
    /// The medias or titles the check just added (`Updated` by a check), else empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<String>,
}

/// An item a follow found, in the library's import queue
/// (`GET /libraries/{id}/people/queue`) until the user imports or dismisses it. A
/// dismissed item stays seen: no check queues it again.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonQueued {
    pub id: String,
    /// The person's id in the library.
    pub person: String,
    /// The follow that found it.
    pub follow: String,
    /// The lookup plugin that found it.
    pub plugin: String,
    /// What the follow knows it by: a post's link, a title's id in the source.
    pub key: String,
    /// When it was found (ms).
    pub found: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A picture of it: an address of the plugin's site, which may expire.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// A picture of it that loads only with headers (see `RsRequest::thumbnail_request`),
    /// when it has no `thumbnail`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_request: Option<RsRequest>,
    /// When it was posted or released (ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<i64>,
    pub content: PersonQueuedContent,
    /// Being imported.
    #[serde(default)]
    pub importing: bool,
    /// Why its last import failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// What importing a queued item adds.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum PersonQueuedContent {
    /// A post: its requests, added as the person's media lookup adds them (every file
    /// of a post of several), tagged with the person.
    Requests { requests: Vec<RsRequest> },
    /// A book, movie or show a metadata source found: created with its people,
    /// series and tags, as a metadata search's add does.
    Metadata {
        result: RsLookupMetadataResultWrapper,
    },
}

impl Default for PersonQueuedContent {
    fn default() -> Self {
        Self::Requests { requests: vec![] }
    }
}

/// The body of `POST /libraries/{id}/people/queue/import` and
/// `POST /libraries/{id}/people/queue/dismiss`: the queued items' ids.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonQueueIds {
    pub ids: Vec<String>,
}

/// The `person_queue` server event: items queued, being imported or failing to
/// (`Updated`), imported or dismissed (`Deleted`).
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PersonQueueMessage {
    pub library: String,
    pub items: Vec<PersonQueuedWithAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PersonQueuedWithAction {
    pub action: ElementAction,
    pub item: PersonQueued,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_follow_reads_and_writes_camel_case() {
        let follow = PersonFollow {
            id: "f1".into(),
            person: "p1".into(),
            plugin: "instagram".into(),
            mode: PersonFollowMode::Queue,
            created: 10,
            last_checked: Some(20),
            added: 3,
            failures: 0,
            last_error: None,
        };
        let json = serde_json::to_value(&follow).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"id": "f1", "person": "p1", "plugin": "instagram", "mode": "queue",
                "created": 10, "lastChecked": 20, "added": 3, "failures": 0})
        );
        assert_eq!(
            serde_json::from_value::<PersonFollow>(json).unwrap(),
            follow
        );
        let minimal: PersonFollow = serde_json::from_value(
            serde_json::json!({"id": "f1", "person": "p1", "plugin": "x", "created": 1}),
        )
        .unwrap();
        assert_eq!(minimal.added, 0);
        // Made before the modes: it auto imports.
        assert_eq!(minimal.mode, PersonFollowMode::Import);
        let add: PersonFollowForAdd =
            serde_json::from_value(serde_json::json!({"plugin": "x"})).unwrap();
        assert_eq!(add.mode, PersonFollowMode::Import);
    }

    #[test]
    fn a_queued_item_says_what_importing_it_adds() {
        let item = PersonQueued {
            id: "q1".into(),
            person: "p1".into(),
            follow: "f1".into(),
            plugin: "instagram".into(),
            key: "https://www.instagram.com/p/A/".into(),
            found: 5,
            content: PersonQueuedContent::Requests {
                requests: vec![RsRequest {
                    url: "https://www.instagram.com/p/A/".into(),
                    ..Default::default()
                }],
            },
            ..Default::default()
        };
        let json = serde_json::to_value(&item).unwrap();
        assert_eq!(json["content"]["type"], "requests");
        assert_eq!(
            json["content"]["requests"][0]["url"],
            "https://www.instagram.com/p/A/"
        );
        assert_eq!(json["importing"], false);
        assert!(json.get("lastError").is_none());
        assert!(json.get("thumbnailRequest").is_none());
        assert!(json["content"]["requests"][0]
            .get("thumbnailRequest")
            .is_none());
        assert_eq!(serde_json::from_value::<PersonQueued>(json).unwrap(), item);

        // A picture that needs a referer: as a request, on the item and on the post's.
        let thumbnail = RsRequest {
            url: "https://images.example/th/a.jpg".into(),
            referer: Some("https://site.example/".into()),
            ..Default::default()
        };
        let item = PersonQueued {
            thumbnail_request: Some(thumbnail.clone()),
            content: PersonQueuedContent::Requests {
                requests: vec![RsRequest {
                    url: "https://images.example/a.jpg".into(),
                    thumbnail_request: Some(Box::new(thumbnail)),
                    ..Default::default()
                }],
            },
            ..item
        };
        let json = serde_json::to_value(&item).unwrap();
        assert_eq!(json["thumbnailRequest"]["referer"], "https://site.example/");
        assert_eq!(
            json["content"]["requests"][0]["thumbnailRequest"]["url"],
            "https://images.example/th/a.jpg"
        );
        assert_eq!(serde_json::from_value::<PersonQueued>(json).unwrap(), item);

        let book = PersonQueuedContent::Metadata {
            result: RsLookupMetadataResultWrapper::default(),
        };
        let json = serde_json::to_value(&book).unwrap();
        assert_eq!(json["type"], "metadata");
        assert_eq!(
            serde_json::from_value::<PersonQueuedContent>(json).unwrap(),
            book
        );
    }

    #[test]
    fn a_check_event_lists_the_medias_it_added() {
        let message = PersonFollowsMessage {
            library: "l".into(),
            follows: vec![PersonFollowWithAction {
                action: ElementAction::Updated,
                follow: PersonFollow::default(),
                added: vec!["m1".into()],
            }],
        };
        let json = serde_json::to_value(&message).unwrap();
        assert_eq!(json["follows"][0]["action"], "updated");
        assert_eq!(json["follows"][0]["added"][0], "m1");
        assert_eq!(
            serde_json::from_value::<PersonFollowsMessage>(json).unwrap(),
            message
        );
    }
}
