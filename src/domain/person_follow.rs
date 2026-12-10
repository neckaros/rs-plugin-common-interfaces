//! A person followed on a lookup plugin: the Redseat server checks it once a day and
//! adds what the plugin finds new (the posts of their Instagram, for example), tagged
//! with the person.

use serde::{Deserialize, Serialize};

use crate::domain::ElementAction;

/// A person followed on a lookup plugin (`/libraries/{id}/people/{person}/follows`).
///
/// A check reads the first page the plugin finds for the person and adds each item it
/// has not seen yet; what it found when the person was followed counts as seen. An
/// item already in the library (added by hand) is not an error.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonFollow {
    pub id: String,
    /// The person's id in the library.
    pub person: String,
    /// The lookup plugin's id: a source id of the person's lookup.
    pub plugin: String,
    /// When it was followed (ms).
    pub created: i64,
    /// When it was last checked (ms), successfully or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_checked: Option<i64>,
    /// The medias its checks added since it was followed.
    #[serde(default)]
    pub added: u32,
    /// The checks that failed in a row: each one waits longer before the next.
    #[serde(default)]
    pub failures: u32,
    /// Why the last check failed, while it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// The body of `POST /libraries/{id}/people/{person}/follows`.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersonFollowForAdd {
    /// The lookup plugin's id.
    pub plugin: String,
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
    /// The medias the check just added (`Updated` by a check), else empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<String>,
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
            created: 10,
            last_checked: Some(20),
            added: 3,
            failures: 0,
            last_error: None,
        };
        let json = serde_json::to_value(&follow).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"id": "f1", "person": "p1", "plugin": "instagram", "created": 10,
                "lastChecked": 20, "added": 3, "failures": 0})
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
