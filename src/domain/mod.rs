use serde::{Deserialize, Serialize};

use crate::domain::{media::{FileEpisode, MediaItemReference}, movie::Movie, serie::Serie, tag::Tag};

pub mod backup;
pub mod blocker;
pub mod book;
pub mod channel;
pub mod credential;
pub mod deleted;
pub mod element_type;
pub mod embedding;
pub mod episode;
pub mod external_images;
pub mod gallery_dl;
pub mod image;
pub mod library;
pub mod library_stats;
pub mod media;
pub mod media_progress;
pub mod media_rating;
pub mod movie;
pub mod other_ids;
pub mod person;
pub mod person_follow;
pub mod plugin;
pub mod plugin_convert_queue;
pub mod progress;
pub mod request_processing;
pub mod rs_ids;
pub mod serie;
pub mod server_tool;
pub mod tag;
pub mod tagging;
pub mod tools;
pub mod view_progress;
pub mod watched;

/// What happened to an element, in the server events (SSE) that report changes.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ElementAction {
    Deleted,
    Added,
    Updated,
}

/// Merge provider IDs without discarding IDs from providers absent in this response.
pub fn merge_refresh_ids(
    existing: Option<&other_ids::OtherIds>,
    returned: Option<&other_ids::OtherIds>,
) -> Option<other_ids::OtherIds> {
    let mut merged = existing.cloned().unwrap_or_default();
    if let Some(returned) = returned {
        for entry in returned.as_slice() {
            if let Some((key, value)) = entry.split_once(':') {
                merged.add(key, value);
            }
        }
    }
    if merged.as_slice().is_empty() {
        existing.cloned()
    } else {
        Some(merged)
    }
}

#[cfg(feature = "rusqlite")]
pub mod rusqlite;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum MediaElement {
    Media(media::Media),
    Movie(movie::Movie),
    Episode(episode::Episode),
    Serie(serie::Serie),
    Book(book::Book),
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemWithRelations<T> {
    #[serde(flatten)]
    pub item: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relations: Option<Relations>,
}



#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Relations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub people_details: Option<Vec<person::PersonWithRoles>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags_details: Option<Vec<Tag>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub people: Option<Vec<MediaItemReference>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<MediaItemReference>>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<Vec<FileEpisode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_details: Option<Vec<Serie>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub movies: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub movies_details: Option<Vec<Movie>>,

        #[serde(skip_serializing_if = "Option::is_none")]
    pub books: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub books_details: Option<Vec<book::Book>>,


    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext_images: Option<Vec<crate::domain::external_images::ExternalImage>>,
}
