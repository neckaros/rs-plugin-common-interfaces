use crate::domain::tools::rating_serializer;
use crate::{
    domain::{
        other_ids::OtherIds,
        rs_ids::{ApplyRsIds, RsIds},
    },
    url::RsLink,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum_macros::{Display, EnumString};

#[derive(Serialize, Deserialize, Default, Debug, PartialEq, Clone, Display, EnumString)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum MovieStatus {
    Returning,
    Released,
    InProduction,
    PostProduction,
    Planned,
    Rumored,
    Canceled,
    #[strum(default)]
    Other(String),
    #[default]
    Unknown,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Movie {
    #[serde(default)]
    pub id: String,

    pub name: String,
    #[serde(rename = "type")]
    pub kind: Option<Value>,
    pub year: Option<u16>,
    pub airdate: Option<i64>,
    pub digitalairdate: Option<i64>,

    pub duration: Option<u32>,
    pub overview: Option<String>,
    pub country: Option<String>,
    pub status: Option<MovieStatus>,

    pub imdb: Option<String>,
    pub slug: Option<String>,
    pub tmdb: Option<u64>,
    pub trakt: Option<u64>,
    pub otherids: Option<OtherIds>,

    pub lang: Option<String>,
    pub original: Option<String>,

    #[serde(serialize_with = "rating_serializer")]
    pub imdb_rating: Option<f32>,
    pub imdb_votes: Option<u64>,
    #[serde(serialize_with = "rating_serializer")]
    pub trakt_rating: Option<f32>,
    pub trakt_votes: Option<u32>,

    pub trailer: Option<RsLink>,

    #[serde(default)]
    pub modified: u64,
    #[serde(default)]
    pub added: u64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub watched: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<u64>,
    /// When the requesting user's `progress` last changed (unix milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress_modified: Option<u64>,

    #[serde(default)]
    pub posterv: u64,
    #[serde(default)]
    pub backgroundv: u64,
    #[serde(default)]
    pub cardv: u64,
}

impl From<Movie> for RsIds {
    fn from(value: Movie) -> Self {
        let mut ids = RsIds::default();
        if let Some(v) = value.trakt { ids.set("trakt", v); }
        if let Some(v) = value.slug { ids.set("slug", v); }
        if let Some(v) = value.imdb { ids.set("imdb", v); }
        if let Some(v) = value.tmdb { ids.set("tmdb", v); }
        if let Some(other) = value.otherids {
            for entry in other.into_vec() {
                let _ = ids.try_add(entry);
            }
        }
        if ids.try_add(value.id.clone()).is_err() {
            ids.set("redseat", value.id);
        }
        ids
    }
}

impl ApplyRsIds for Movie {
    fn apply_rs_ids(&mut self, ids: &RsIds) {
        if let Some(redseat) = ids.redseat() {
            self.id = redseat.to_string();
        }
        if let Some(trakt) = ids.trakt() {
            self.trakt = Some(trakt);
        }
        if let Some(slug) = ids.slug() {
            self.slug = Some(slug.to_string());
        }
        if let Some(imdb) = ids.imdb() {
            self.imdb = Some(imdb.to_string());
        }
        if let Some(tmdb) = ids.tmdb() {
            self.tmdb = Some(tmdb);
        }
        let known: &[&str] = &["redseat", "trakt", "slug", "imdb", "tmdb"];
        let mut other = self.otherids.take().unwrap_or_default();
        for (k, v) in ids.iter() {
            if !known.contains(&k.as_str()) { other.add(k, v); }
        }
        if !other.as_slice().is_empty() { self.otherids = Some(other); }
    }
}

#[cfg(test)]
mod tests {
    use super::Movie;
    use crate::domain::{
        other_ids::OtherIds,
        rs_ids::{ApplyRsIds, RsIds},
    };
    use serde_json::json;

    #[test]
    fn movie_otherids_serializes_as_array_and_rejects_string() {
        let movie = Movie {
            id: "movie-1".to_string(),
            name: "Movie 1".to_string(),
            otherids: Some(OtherIds(vec!["imdb:tt1234567".to_string()])),
            ..Default::default()
        };
        let value = serde_json::to_value(&movie).unwrap();
        assert_eq!(value.get("otherids"), Some(&json!(["imdb:tt1234567"])));

        let parsed: Movie = serde_json::from_value(json!({
            "id": "movie-1",
            "name": "Movie 1",
            "otherids": ["tmdb:42"]
        }))
        .unwrap();
        assert_eq!(parsed.otherids, Some(OtherIds(vec!["tmdb:42".to_string()])));

        let invalid = serde_json::from_value::<Movie>(json!({
            "id": "movie-1",
            "name": "Movie 1",
            "otherids": "tmdb:42"
        }));
        assert!(invalid.is_err());
    }

    #[test]
    fn movie_progress_modified_is_camel_case_and_omitted_when_none() {
        let movie = Movie {
            id: "movie-1".to_string(),
            name: "Movie 1".to_string(),
            progress: Some(5000),
            progress_modified: Some(1_790_000_000_000),
            ..Default::default()
        };
        let value = serde_json::to_value(&movie).unwrap();
        assert_eq!(
            value.get("progressModified"),
            Some(&json!(1_790_000_000_000u64))
        );
        assert_eq!(serde_json::from_value::<Movie>(value).unwrap(), movie);

        let without = serde_json::to_value(Movie::default()).unwrap();
        assert!(without.get("progressModified").is_none());
    }

    #[test]
    fn movie_apply_rs_ids_updates_only_present_values() {
        let mut movie = Movie {
            id: "movie-old".to_string(),
            name: "Movie".to_string(),
            tmdb: Some(10),
            ..Default::default()
        };
        let mut ids = RsIds::default();
        ids.set("redseat", "movie-new");
        ids.set("trakt", 100u64);
        ids.set("imdb", "tt0000100");
        ids.set("slug", "movie-slug");

        movie.apply_rs_ids(&ids);

        assert_eq!(movie.id, "movie-new");
        assert_eq!(movie.trakt, Some(100));
        assert_eq!(movie.imdb.as_deref(), Some("tt0000100"));
        assert_eq!(movie.slug.as_deref(), Some("movie-slug"));
        assert_eq!(movie.tmdb, Some(10));
    }
}

// region:    --- Update and events

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieForUpdate {
    pub add_tags: Option<Vec<crate::domain::media::MediaItemReference>>,
    pub remove_tags: Option<Vec<String>>,
    pub add_series: Option<Vec<crate::domain::media::FileEpisode>>,
    pub remove_series: Option<Vec<crate::domain::media::FileEpisode>>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<Value>,
    pub year: Option<u32>,
    pub airdate: Option<i64>,
    pub digitalairdate: Option<i64>,

    pub duration: Option<u32>,
    pub overview: Option<String>,
    pub country: Option<String>,
    pub status: Option<MovieStatus>,

    pub imdb: Option<String>,
    pub slug: Option<String>,
    pub tmdb: Option<u64>,
    pub trakt: Option<u64>,
    pub otherids: Option<String>,

    pub lang: Option<String>,
    pub original: Option<String>,
    #[serde(rename = "imdb_rating")]
    pub imdb_rating: Option<f32>,
    #[serde(rename = "imdb_votes")]
    pub imdb_votes: Option<u64>,
    #[serde(rename = "trakt_rating")]
    pub trakt_rating: Option<f32>,
    #[serde(rename = "trakt_votes")]
    pub trakt_votes: Option<u32>,
    pub trailer: Option<RsLink>,
}

impl MovieForUpdate {
    pub fn from_refresh(movie: &Movie, new_movie: Movie) -> serde_json::Result<Self> {
        let mut updates = MovieForUpdate {
            ..Default::default()
        };

        if movie.name != new_movie.name {
            updates.name = Some(new_movie.name);
        }
        if movie.kind != new_movie.kind {
            updates.kind = new_movie.kind;
        }
        if movie.year != new_movie.year {
            updates.year = new_movie.year.map(u32::from);
        }
        if movie.duration != new_movie.duration {
            updates.duration = new_movie.duration;
        }
        if movie.overview != new_movie.overview {
            updates.overview = new_movie.overview;
        }
        if movie.country != new_movie.country {
            updates.country = new_movie.country;
        }
        if movie.lang != new_movie.lang {
            updates.lang = new_movie.lang;
        }
        if movie.original != new_movie.original {
            updates.original = new_movie.original;
        }
        if movie.slug != new_movie.slug {
            updates.slug = new_movie.slug;
        }
        if movie.trakt != new_movie.trakt {
            updates.trakt = new_movie.trakt;
        }
        let merged_ids = crate::domain::merge_refresh_ids(
            movie.otherids.as_ref(),
            new_movie.otherids.as_ref(),
        );
        if merged_ids != movie.otherids {
            updates.otherids = merged_ids.as_ref().map(serde_json::to_string).transpose()?;
        }
        if movie.imdb_rating != new_movie.imdb_rating {
            updates.imdb_rating = new_movie.imdb_rating;
        }
        if movie.imdb_votes != new_movie.imdb_votes {
            updates.imdb_votes = new_movie.imdb_votes;
        }
        if movie.status != new_movie.status {
            updates.status = new_movie.status;
        }
        if movie.trakt_rating != new_movie.trakt_rating {
            updates.trakt_rating = new_movie.trakt_rating;
        }
        if movie.trakt_votes != new_movie.trakt_votes {
            updates.trakt_votes = new_movie.trakt_votes;
        }
        if movie.trailer != new_movie.trailer {
            updates.trailer = new_movie.trailer;
        }
        if movie.imdb != new_movie.imdb {
            updates.imdb = new_movie.imdb;
        }
        if movie.tmdb != new_movie.tmdb {
            updates.tmdb = new_movie.tmdb;
        }
        if movie.digitalairdate != new_movie.digitalairdate {
            updates.digitalairdate = new_movie.digitalairdate;
        }
        if movie.airdate != new_movie.airdate {
            updates.airdate = new_movie.airdate;
        }
        Ok(updates)
    }

    pub fn has_update(&self) -> bool {
        self.add_tags.is_some()
            || self.remove_tags.is_some()
            || self.add_series.is_some()
            || self.remove_series.is_some()
            || self.name.is_some()
            || self.kind.is_some()
            || self.status.is_some()
            || self.digitalairdate.is_some()
            || self.airdate.is_some()
            || self.imdb.is_some()
            || self.slug.is_some()
            || self.tmdb.is_some()
            || self.trakt.is_some()
            || self.otherids.is_some()
            || self.imdb_rating.is_some()
            || self.imdb_votes.is_some()
            || self.trakt_rating.is_some()
            || self.trakt_votes.is_some()
            || self.trailer.is_some()
            || self.year.is_some()
            || self.duration.is_some()
            || self.overview.is_some()
            || self.country.is_some()
            || self.lang.is_some()
            || self.original.is_some()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MovieWithAction {
    pub action: crate::domain::ElementAction,
    pub movie: crate::domain::ItemWithRelations<Movie>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MoviesMessage {
    pub library: String,
    pub movies: Vec<MovieWithAction>,
}

#[cfg(test)]
mod update_tests {
    use super::{Movie, MovieForUpdate};
    use crate::domain::other_ids::OtherIds;

    #[test]
    fn movie_refresh_copies_changed_other_ids_and_preserves_missing_ids() {
        let mut movie = Movie::default();
        for value in ["provider:first", "provider:changed"] {
            let ids = OtherIds::from(vec![value.to_string()]);
            let refreshed = Movie {
                otherids: Some(ids.clone()),
                ..movie.clone()
            };
            let update = MovieForUpdate::from_refresh(&movie, refreshed.clone()).unwrap();
            assert!(update.has_update());
            assert_eq!(
                serde_json::from_str::<OtherIds>(update.otherids.as_ref().unwrap()).unwrap(),
                ids
            );
            movie = refreshed;
        }
        let unchanged = MovieForUpdate::from_refresh(&movie, movie.clone()).unwrap();
        assert!(!unchanged.has_update());
        let missing = MovieForUpdate::from_refresh(&movie, Movie::default()).unwrap();
        assert!(missing.otherids.is_none());
        assert!(!missing.has_update());
    }

    #[test]
    fn movie_refresh_merges_partial_other_ids_by_provider() {
        let movie = Movie {
            otherids: Some(OtherIds::from(vec![
                "provider:first".to_string(),
                "offline:keep".to_string(),
            ])),
            ..Default::default()
        };
        let refreshed = Movie {
            otherids: Some(OtherIds::from(vec![
                "PROVIDER:changed:123".to_string(),
                "new:456".to_string(),
            ])),
            ..movie.clone()
        };
        let update = MovieForUpdate::from_refresh(&movie, refreshed).unwrap();
        let merged: OtherIds = serde_json::from_str(update.otherids.as_ref().unwrap()).unwrap();
        assert_eq!(
            merged.as_slice(),
            &["provider:changed:123", "offline:keep", "new:456"]
        );
        for ids in [
            OtherIds::default(),
            OtherIds::from(vec!["provider:first".to_string()]),
        ] {
            let refreshed = Movie {
                otherids: Some(ids),
                ..movie.clone()
            };
            assert!(!MovieForUpdate::from_refresh(&movie, refreshed)
                .unwrap()
                .has_update());
        }
    }

    #[test]
    fn movie_update_duration_rejects_values_outside_stored_range() {
        for duration in [0, u32::MAX as u64] {
            let update: MovieForUpdate =
                serde_json::from_value(serde_json::json!({"duration": duration})).unwrap();
            assert_eq!(update.duration, Some(duration as u32));
        }
        for duration in [u32::MAX as u64 + 1, i64::MAX as u64] {
            assert!(serde_json::from_value::<MovieForUpdate>(
                serde_json::json!({"duration": duration})
            )
            .is_err());
        }
    }
}

// endregion: --- Update and events

/// Sort of a movie list. Any other value is kept as `Custom`.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Display, EnumString, Default)]
#[strum(serialize_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[serde(untagged)]
pub enum RsMovieSort {
    Modified,
    Added,
    Created,
    #[default]
    Name,
    Digitalairdate,
    #[strum(default)]
    Custom(String),
}

/// Filter of a movie list (`GET /libraries/:id/movies`). Its fields keep their snake_case names in JSON.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct MovieQuery {
    pub person: Option<String>,
    pub role: Option<crate::domain::person::PersonType>,
    /// Only movies modified strictly after this time, in unix milliseconds.
    pub after: Option<i64>,
    pub in_digital: Option<bool>,

    pub watched: Option<bool>,

    #[serde(default)]
    pub sort: RsMovieSort,
    pub order: Option<crate::domain::media::SqlOrder>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

impl MovieQuery {
    pub fn new_empty() -> MovieQuery {
        MovieQuery::default()
    }
    pub fn from_after(after: i64) -> MovieQuery {
        MovieQuery {
            after: Some(after),
            ..Default::default()
        }
    }
}
