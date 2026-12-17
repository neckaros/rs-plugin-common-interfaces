use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use strum_macros::EnumString;

#[cfg(feature = "rusqlite")]
pub mod rusqlite;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub struct RsLink {
    pub platform: String,
    #[serde(rename = "type")]
    pub kind: Option<RsLinkType>,
    pub id: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The account that posted it, by its id on the platform (its handle).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// The name that account shows, when it is known: a client can offer to make a person
    /// of it. Never an id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum RsLinkType {
    Post,
    Profile,
    Video,
    Photo,
    File,
    #[default]
    Other,
}

impl From<(String, String)> for RsLink {
    fn from((platform, id): (String, String)) -> Self {
        RsLink {
            platform,
            kind: None,
            id,
            file: None,
            user: None,
            user_name: None,
            plugin: None,
        }
    }
}

pub trait ToRsLinks {
    fn to_rs_links(self) -> Vec<RsLink>;
}

// Implement for HashMap
impl ToRsLinks for HashMap<String, Option<String>> {
    fn to_rs_links(self) -> Vec<RsLink> {
        self.into_iter()
            .filter_map(|(platform, opt_id)| opt_id.map(|id| RsLink::from((platform, id))))
            .collect()
    }
}

// Optional implementation for Option<HashMap>
impl ToRsLinks for Option<HashMap<String, Option<String>>> {
    fn to_rs_links(self) -> Vec<RsLink> {
        match self {
            Some(map) => map.to_rs_links(),
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_keeps_the_name_of_its_account_when_known() {
        let link = RsLink {
            platform: "site".into(),
            kind: Some(RsLinkType::Post),
            id: "1".into(),
            user: Some("alice".into()),
            user_name: Some("Alice A.".into()),
            ..Default::default()
        };
        let value = serde_json::to_value(&link).unwrap();
        assert_eq!(value["user"], "alice");
        assert_eq!(value["user_name"], "Alice A.");
        assert_eq!(serde_json::from_value::<RsLink>(value).unwrap(), link);

        let bare = serde_json::to_value(RsLink::default()).unwrap();
        assert!(bare.get("user_name").is_none());
    }
}
