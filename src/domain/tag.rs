use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::other_ids::OtherIds;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub alt: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    pub modified: u64,
    pub added: u64,
    pub generated: bool,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub otherids: Option<OtherIds>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TagForUpdate {
    pub name: Option<String>,
    pub parent: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,

    pub alt: Option<Vec<String>>,
    pub add_alts: Option<Vec<String>>,
    pub remove_alts: Option<Vec<String>>,


    pub otherids: Option<OtherIds>,
    pub add_otherids: Option<Vec<String>>,
    pub remove_otherids: Option<Vec<String>>,

    pub thumb: Option<String>,
    pub params: Option<Value>,
    pub generated: Option<bool>,

    pub migrate_to: Option<String>,
}

impl Tag {
    pub fn full_path(&self) -> String {
        format!("{}{}", self.path, self.name)
    }
    pub fn childs_path(&self) -> String {
        format!("{}{}/", self.path, self.name)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TagMessage {
    pub library: String,
    pub tags: Vec<TagWithAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TagWithAction {
    pub action: crate::domain::ElementAction,
    pub tag: Tag,
}

/// Filter of a tag list (`GET /libraries/:id/tags`).
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TagQuery {
    pub name: Option<String>,
    pub parent: Option<String>,
    pub path: Option<String>,
    /// Only tags modified strictly after this time, in unix milliseconds.
    pub after: Option<i64>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

impl TagQuery {
    pub fn new_empty() -> TagQuery {
        TagQuery::default()
    }
    pub fn new_with_path(path: String) -> TagQuery {
        TagQuery {
            path: Some(path),
            ..Default::default()
        }
    }
    pub fn from_after(after: i64) -> TagQuery {
        TagQuery {
            after: Some(after),
            ..Default::default()
        }
    }

    pub fn new_with_name(name: &str) -> TagQuery {
        TagQuery {
            name: Some(name.to_string()),
            ..Default::default()
        }
    }

    pub fn new_with_name_and_parent(name: &str, parent: Option<String>) -> TagQuery {
        TagQuery {
            name: Some(name.to_string()),
            parent,
            ..Default::default()
        }
    }
}

/// A tag to create (`POST /libraries/:id/tags`).
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TagForAdd {
    pub name: String,
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub alt: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(default)]
    pub generated: bool,
    pub otherids: Option<OtherIds>,
}
