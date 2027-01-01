use std::str::FromStr;

use crate::{RsRequest, url::RsLink};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum_macros::EnumString;

use crate::domain::backup::BackupFile;
use crate::domain::embedding::MediaEmbedding;

pub const DEFAULT_MIME: &str = "application/octet-stream";

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileEpisode {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub episode: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub episode_to: Option<u32>,
}

impl FromStr for FileEpisode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let splitted: Vec<&str> = s.split("|").collect();
        if splitted.len() == 3 {
            Ok(FileEpisode {
                id: splitted[0].to_string(),
                season: splitted[1].parse::<u32>().ok().and_then(|i| {
                    if i == 0 {
                        None
                    } else {
                        Some(i)
                    }
                }),
                episode: splitted[2].parse::<u32>().ok().and_then(|i| {
                    if i == 0 {
                        None
                    } else {
                        Some(i)
                    }
                }),
                episode_to: None,
            })
        } else if splitted.len() == 2 {
            Ok(FileEpisode {
                id: splitted[0].to_string(),
                season: splitted[1].parse::<u32>().ok().and_then(|i| {
                    if i == 0 {
                        None
                    } else {
                        Some(i)
                    }
                }),
                episode: None,
                episode_to: None,
            })
        } else {
            Ok(FileEpisode {
                id: splitted[0].to_string(),
                season: None,
                episode: None,
                episode_to: None,
            })
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct MediaItemReference {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conf: Option<u16>,
    /// Of a media's tag: the id prefix of the tagging model whose score `conf` is
    /// (`wd-v3`, `ram-plus`, the file name of a model installed by hand), set by the
    /// Redseat server when it reads a media's tags. Left out: a person's choice, or a
    /// tag found during an import. Never read from a client's write: a tag a client adds
    /// is a person's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

impl FromStr for MediaItemReference {
    type Err = String;

    /// `id`, `id|conf` or `id|conf|model`. A confidence of 100 without a model is a
    /// person's choice: no confidence.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.splitn(3, '|');
        let id = parts.next().unwrap_or_default().to_string();
        let conf = parts.next().and_then(|conf| conf.parse::<u16>().ok());
        let model = parts
            .next()
            .filter(|model| !model.is_empty())
            .map(str::to_string);
        let conf = match (conf, &model) {
            (Some(100), None) => None,
            (conf, _) => conf,
        };
        Ok(MediaItemReference { id, conf, model })
    }
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[strum(serialize_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub enum FileType {
    Directory,
    Photo,
    Video,
    Archive,
    Album,
    Book,
    #[default]
    Other,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Media {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(rename = "type")]
    pub kind: FileType,
    pub mimetype: String,
    pub size: Option<u64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,

    pub added: Option<i64>,
    pub modified: Option<i64>,
    pub created: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_rating: Option<f32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbhash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focal: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_space: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mp: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sspeed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub f_number: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orientation: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acodecs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub achan: Option<Vec<usize>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vcodecs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<u64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub long: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub pages: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faces: Option<Vec<FaceEmbedding>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backups: Option<Vec<BackupFile>>,
    /// Only when the request asks for it (`embedding=true`), and the media has a vector
    /// for the server's active embedder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding: Option<MediaEmbedding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbv: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbsize: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<RsLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploader: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploadkey: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_recognition_error: Option<String>,

    /// Everything about the media that the server can't read, in a library with a keyring
    /// (`ServerLibraryForRead::keyring`): an encrypted JSON object with the names of this
    /// type (`name`, `mimetype`, `lat`...), and `sha256` for the hash of the plain file
    /// (`redseat_crypto::v2::decrypt_record`). Its file is then an object of the second
    /// version of the format, `size` its stored size and `md5` its keyed hash; `name` and
    /// `mimetype` say nothing. None: the file and the texts are of the first version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    /// One more at each change of `record`: what a change is based on
    /// ([`MediaForUpdate::record_revision`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_revision: Option<u64>,
}

impl Media {
    pub fn max_date(&self) -> i64 {
        *[
            self.created.unwrap_or(0),
            self.added.unwrap_or(0),
            self.modified.unwrap_or(0),
        ]
        .iter()
        .max()
        .unwrap_or(&0)
    }

    pub fn bytes_size(&self) -> Option<u64> {
        if self.iv.is_none() {
            self.size
        } else {
            //16 Bytes to store IV
            //4 to store encrypted thumb size = T (can be 0)
            //4 to store encrypted Info size = I (can be 0)
            //32 to store thumb mimetype
            //256 to store file mimetype
            //T Bytes for the encrypted thumb
            //I Bytes for the encrypted info
            if let Some(file_size) = self.size {
                Some(file_size + 16 + 4 + 4 + 32 + 256 + self.thumbsize.unwrap_or(0) + 0)
            } else {
                None
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsGpsPosition {
    pub lat: f64,
    pub long: f64,
}

/// The medias taken in one cell of a map grid, an entry of the answer of
/// `GET /libraries/{id}/medias/geo` on the Redseat server.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaGeoCell {
    /// Average latitude of the medias of the cell.
    pub lat: f64,
    /// Average longitude of the medias of the cell.
    pub long: f64,
    /// Number of medias in the cell.
    pub count: u64,
    /// Id of the most recent media of the cell (by `created`, else `added`), to show
    /// as its cover.
    pub media: String,
}

/// The grid of `GET /libraries/{id}/medias/geo`, sent in the query beside the fields of
/// a `MediaQuery` that filter the medias (its order, limit and page are not used).
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaGeoQuery {
    /// Size of a cell in degrees, of latitude and of longitude. Cells are aligned on a
    /// world grid starting at latitude -90 and longitude -180, so the same cell size
    /// gives the same cells whatever area is asked.
    pub cell: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FaceEmbedding {
    pub id: String,
    pub embedding: Vec<f32>,
    pub media_ref: Option<String>,
    pub bbox: Option<FaceBBox>,
    pub confidence: Option<f32>,
    pub pose: Option<(f32, f32, f32)>,
    pub person_id: Option<String>,
}

/// A face found by `POST /libraries/{library}/medias/{id}/faces` (the media's faces
/// detected again): its id once stored, how sure the detector is (0 to 1) and where it
/// is. The person it may have been given to is read with the media's faces.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DetectedFaceResult {
    pub face_id: Option<String>,
    pub confidence: f32,
    pub bbox: FaceBBox,
}

/// Body of `POST /libraries/{library}/people/faces/assign`: gives the faces to a person
/// (taking them from the person they had, if any).
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FaceAssign {
    pub face_ids: Vec<String>,
    pub person_id: String,
}

/// Body of `POST /libraries/{library}/people/faces/unassign`: takes the faces from their
/// person.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FaceUnassign {
    pub face_ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FaceBBox {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_s: Option<f32>, // Seconds in video where face was detected
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_percent: Option<u32>, // Percent (0-100) of video where face was detected
}







#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaForUpdate {
    /// Of a file sent to a library with a keyring: the id of the new media, chosen at
    /// random by the client as its file is encrypted for it. `409` when it is taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// As [`Media::record`]. In a library with a keyring it holds all that isn't said in
    /// clear: of the fields here, only the dates, type, dimensions, duration and the
    /// relations by id are accepted beside it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    /// To change the record of a media: the [`Media::record_revision`] the change is based
    /// on. `409` when another device changed it first: read the media again, and apply the
    /// change to its new record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_revision: Option<u64>,

    pub name: Option<String>,
    pub description: Option<String>,
    pub mimetype: Option<String>,
    pub kind: Option<FileType>,
    pub size: Option<u64>,

    pub md5: Option<String>,

    pub modified: Option<i64>,
    pub created: Option<i64>,

    pub width: Option<u32>,
    pub height: Option<u32>,
    pub orientation: Option<u8>,
    pub color_space: Option<String>,
    pub icc: Option<String>,
    pub mp: Option<u32>,
    pub vcodecs: Option<Vec<String>>,
    pub acodecs: Option<Vec<String>>,
    pub fps: Option<f64>,
    pub bitrate: Option<u64>,
    pub focal: Option<u64>,
    pub iso: Option<u64>,
    pub model: Option<String>,
    pub sspeed: Option<String>,
    pub f_number: Option<f64>,

    pub pages: Option<usize>,

    pub duration: Option<u64>,

    pub progress: Option<usize>,

    pub add_tags: Option<Vec<MediaItemReference>>,
    pub remove_tags: Option<Vec<String>>,
    pub tags_lookup: Option<Vec<String>>,

    pub add_series: Option<Vec<FileEpisode>>,
    pub remove_series: Option<Vec<FileEpisode>>,
    pub series_lookup: Option<Vec<String>>,
    pub season: Option<u32>,
    pub episode: Option<u32>,

    pub add_people: Option<Vec<MediaItemReference>>,
    pub remove_people: Option<Vec<String>>,
    pub people_lookup: Option<Vec<String>>,

    pub long: Option<f64>,
    pub lat: Option<f64>,
    pub gps: Option<String>,

    pub origin: Option<RsLink>,
    pub origin_url: Option<String>,
    #[serde(default)]
    pub ignore_origin_duplicate: bool,

    pub movie: Option<String>,
    pub book: Option<String>,
    /// Takes the media from this movie, if it is the media's one (`movie` wins).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_movie: Option<String>,
    /// Takes the media from this book, if it is the media's one (`book` wins).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_book: Option<String>,

    pub lang: Option<String>,

    pub rating: Option<u16>,

    pub thumbsize: Option<usize>,
    pub iv: Option<String>,

    pub uploader: Option<String>,
    pub uploadkey: Option<String>,
    pub upload_id: Option<String>,

    pub original_hash: Option<String>,
    pub original_id: Option<String>,
}


impl MediaForUpdate {
    /// Merge `patch` into `self`.
    ///
    /// Semantics:
    /// - For most `Option<T>` fields: overwrite only when `patch.field` is `Some`.
    /// - For `movie` / `remove_movie` (and `book` / `remove_book`): the patch's pair
    ///   replaces the one before when either is `Some`.
    /// - For "list-like update" fields (`add_*`, `remove_*`, `*_lookup`): append vectors.
    /// - For `ignore_origin_duplicate` (bool): OR (once true, stays true).
    pub fn merge_from(&mut self, mut patch: Self) {
        // Overwrite `dst` only if `src` is Some(..)
        fn overwrite_if_some<T>(dst: &mut Option<T>, src: &mut Option<T>) {
            if src.is_some() {
                *dst = src.take();
            }
        }

        // Append vectors when both sides are Some(vec).
        // If `dst` is None, it becomes src (if any).
        fn append_vec<T>(dst: &mut Option<Vec<T>>, src: &mut Option<Vec<T>>) {
            match (dst.as_mut(), src.take()) {
                (Some(d), Some(mut s)) => d.append(&mut s),
                (None, Some(s)) => *dst = Some(s),
                _ => {}
            }
        }

        // ----- Scalar / metadata fields (overwrite-if-some) -----
        overwrite_if_some(&mut self.id, &mut patch.id);
        // A record goes with the revision it is based on.
        if patch.record.is_some() {
            self.record = patch.record.take();
            self.record_revision = patch.record_revision.take();
        }
        overwrite_if_some(&mut self.name, &mut patch.name);
        overwrite_if_some(&mut self.description, &mut patch.description);
        overwrite_if_some(&mut self.mimetype, &mut patch.mimetype);
        overwrite_if_some(&mut self.kind, &mut patch.kind);
        overwrite_if_some(&mut self.size, &mut patch.size);

        overwrite_if_some(&mut self.md5, &mut patch.md5);

        overwrite_if_some(&mut self.modified, &mut patch.modified);
        overwrite_if_some(&mut self.created, &mut patch.created);

        overwrite_if_some(&mut self.width, &mut patch.width);
        overwrite_if_some(&mut self.height, &mut patch.height);
        overwrite_if_some(&mut self.orientation, &mut patch.orientation);
        overwrite_if_some(&mut self.color_space, &mut patch.color_space);
        overwrite_if_some(&mut self.icc, &mut patch.icc);
        overwrite_if_some(&mut self.mp, &mut patch.mp);
        overwrite_if_some(&mut self.vcodecs, &mut patch.vcodecs);
        overwrite_if_some(&mut self.acodecs, &mut patch.acodecs);
        overwrite_if_some(&mut self.fps, &mut patch.fps);
        overwrite_if_some(&mut self.bitrate, &mut patch.bitrate);
        overwrite_if_some(&mut self.focal, &mut patch.focal);
        overwrite_if_some(&mut self.iso, &mut patch.iso);
        overwrite_if_some(&mut self.model, &mut patch.model);
        overwrite_if_some(&mut self.sspeed, &mut patch.sspeed);
        overwrite_if_some(&mut self.f_number, &mut patch.f_number);

        overwrite_if_some(&mut self.pages, &mut patch.pages);
        overwrite_if_some(&mut self.duration, &mut patch.duration);
        overwrite_if_some(&mut self.progress, &mut patch.progress);

        overwrite_if_some(&mut self.season, &mut patch.season);
        overwrite_if_some(&mut self.episode, &mut patch.episode);

        overwrite_if_some(&mut self.long, &mut patch.long);
        overwrite_if_some(&mut self.lat, &mut patch.lat);
        overwrite_if_some(&mut self.gps, &mut patch.gps);

        overwrite_if_some(&mut self.origin, &mut patch.origin);
        overwrite_if_some(&mut self.origin_url, &mut patch.origin_url);

        // A patch's movie, set or removed, replaces the one before: a later removal
        // wins over an earlier set (which would win in the same update).
        if patch.movie.is_some() || patch.remove_movie.is_some() {
            self.movie = patch.movie.take();
            self.remove_movie = patch.remove_movie.take();
        }
        if patch.book.is_some() || patch.remove_book.is_some() {
            self.book = patch.book.take();
            self.remove_book = patch.remove_book.take();
        }

        overwrite_if_some(&mut self.lang, &mut patch.lang);
        overwrite_if_some(&mut self.rating, &mut patch.rating);

        overwrite_if_some(&mut self.thumbsize, &mut patch.thumbsize);
        overwrite_if_some(&mut self.iv, &mut patch.iv);

        overwrite_if_some(&mut self.uploader, &mut patch.uploader);
        overwrite_if_some(&mut self.uploadkey, &mut patch.uploadkey);
        overwrite_if_some(&mut self.upload_id, &mut patch.upload_id);

        overwrite_if_some(&mut self.original_hash, &mut patch.original_hash);
        overwrite_if_some(&mut self.original_id, &mut patch.original_id);

        // ----- List-like update fields (append) -----
        append_vec(&mut self.add_tags, &mut patch.add_tags);
        append_vec(&mut self.remove_tags, &mut patch.remove_tags);
        append_vec(&mut self.tags_lookup, &mut patch.tags_lookup);

        append_vec(&mut self.add_series, &mut patch.add_series);
        append_vec(&mut self.remove_series, &mut patch.remove_series);
        append_vec(&mut self.series_lookup, &mut patch.series_lookup);

        append_vec(&mut self.add_people, &mut patch.add_people);
        append_vec(&mut self.remove_people, &mut patch.remove_people);
        append_vec(&mut self.people_lookup, &mut patch.people_lookup);

        // ----- Non-Option field -----
        self.ignore_origin_duplicate |= patch.ignore_origin_duplicate;
    }

    /// Convenience: returns a merged value without mutating the original.
    pub fn merged(mut self, patch: Self) -> Self {
        self.merge_from(patch);
        self
    }
}


impl From<Media> for MediaForUpdate {
    fn from(value: Media) -> Self {
        MediaForUpdate {
            description: value.description,
            add_people: None,
            add_tags: None,
            long: value.long,
            lat: value.lat,
            created: value.created,
            origin: value.origin,
            add_series: None,
            pages: value.pages,
            original_hash: value.original_hash.or(value.md5),
            original_id: Some(value.original_id.unwrap_or(value.id)),
            book: None,
            ..Default::default()
        }
    }
}

impl From<RsRequest> for MediaForUpdate {
    fn from(value: RsRequest) -> Self {
        // Build add_series from albums (first entry) + season + episode if albums are provided
        let (add_series, season, episode) = if let Some(albums) = &value.albums {
            if let Some(serie_id) = albums.first() {
                // Have direct serie ID - use add_series, don't need season/episode at top level
                (
                    Some(vec![FileEpisode {
                        id: serie_id.clone(),
                        season: value.season,
                        episode: value.episode,
                        episode_to: None,
                    }]),
                    None,
                    None,
                )
            } else {
                (None, value.season, value.episode)
            }
        } else {
            // No direct album IDs - keep season/episode for series_lookup pairing
            (None, value.season, value.episode)
        };

        // `people` holds person ids (names go in `people_lookup`).
        let add_people = value.people.clone().map(|people| {
            people
                .into_iter()
                .map(|id| MediaItemReference {
                    id,
                    conf: Some(100),
                    model: None,
                })
                .collect()
        });

        MediaForUpdate {
            name: value.filename_or_extract_from_url(),
            mimetype: value.mime,
            description: value.description,
            created: value.created,
            add_people,
            ignore_origin_duplicate: value.ignore_origin_duplicate,
            size: value.size,
            // Use the new lookup fields for database text search
            people_lookup: value.people_lookup,
            tags_lookup: value.tags_lookup,
            series_lookup: value.albums_lookup,
            add_series,
            movie: value.movie,
            season,
            episode,
            ..Default::default()
        }
    }
}


// region:    --- Upload, events and queries

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct MediaForAdd {
    pub source: Option<String>,
    pub name: String,
    pub description: Option<String>,

    #[serde(rename = "type")]
    pub kind: FileType,
    pub mimetype: String,
    pub size: Option<u64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,

    pub rating: Option<u8>,
    pub md5: Option<String>,

    pub width: Option<usize>,
    pub height: Option<usize>,
    pub phash: Option<String>,
    pub thumbhash: Option<String>,
    pub focal: Option<u64>,
    pub iso: Option<u64>,
    pub color_space: Option<String>,
    pub icc: Option<String>,
    pub mp: Option<u32>,
    pub sspeed: Option<String>,
    pub f_number: Option<f64>,
    pub orientation: Option<usize>,

    pub duration: Option<usize>,
    pub acodecs: Option<Vec<String>>,
    pub achan: Option<Vec<usize>>,
    pub vcodecs: Option<Vec<String>>,
    pub fps: Option<f64>,
    pub bitrate: Option<u64>,

    pub long: Option<f64>,
    pub lat: Option<f64>,
    pub model: Option<String>,

    pub pages: Option<usize>,

    pub progress: Option<usize>,
    pub tags: Option<Vec<String>>,
    pub series: Option<Vec<FileEpisode>>,
    pub people: Option<Vec<String>>,
    pub thumb: Option<String>,
    pub thumbv: Option<usize>,
    pub thumbsize: Option<usize>,
    pub iv: Option<String>,
    pub origin: Option<RsLink>,
    pub movie: Option<String>,
    pub book: Option<String>,
    pub lang: Option<String>,
    pub uploader: Option<String>,
    pub uploadkey: Option<String>,

    pub original_hash: Option<String>,
    pub original_id: Option<String>,

    /// As [`Media::record`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,

    pub created: Option<i64>,
}

/// Replaces the file of a media and everything known about it at once, in a library with a
/// keyring: `PUT /libraries/{library}/medias/{id}/file`, a form with this JSON as `info`,
/// then the thumbnail as `thumb` if there is one, then the file as `file`, both encrypted
/// with the current key of the library. This is how a media of the first version of the
/// encryption gets into the second, or one of an older key into the current one.
///
/// What the server had in clear about the media goes, but for its dates, type, dimensions,
/// duration and relations. Answers the media.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaFileReplacement {
    /// [`Media::modified`] as the client read it. `409` when the media has changed since:
    /// nothing is replaced, read it again.
    pub modified: i64,
    /// As [`Media::record`].
    pub record: String,
    /// The keyed hash of the plain file (`redseat_crypto::v2::keyed_hash`).
    pub md5: String,
    /// The keyed hash of the file it was made from, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_hash: Option<String>,
}

impl From<Media> for MediaForAdd {
    fn from(value: Media) -> Self {
        MediaForAdd {
            name: value.name,
            description: value.description,
            people: None,
            tags: None,
            long: value.long,
            lat: value.lat,
            created: value.created,
            origin: value.origin,
            series: None,
            original_hash: value.md5,
            original_id: Some(value.original_id.unwrap_or(value.id)),
            book: None,
            ..Default::default()
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MediaWithAction {
    pub action: crate::domain::ElementAction,
    pub media: crate::domain::ItemWithRelations<Media>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MediasMessage {
    pub library: String,
    pub medias: Vec<MediaWithAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct UploadProgressMessage {
    pub library: String,
    pub progress: crate::domain::progress::RsProgress,
    pub remaining_secondes: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConvertProgress {
    pub id: String,
    pub filename: String,
    pub converted_id: Option<String>,
    pub done: bool,
    pub percent: f64,
    pub status: crate::video::RsVideoTranscodeStatus,
    pub remaining_secondes: Option<u64>,
    pub request: Option<crate::video::VideoConvertRequest>,
    /// True while the converter measures the quality to keep (a request's `vmaf`),
    /// before converting: `status` is then `processing` and `percent` how far the
    /// measure is (an estimate that never goes back), starting again from 0 for the
    /// conversion once this is false. Read as false when left out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub measuring: bool,
    /// On the last progress (`done`), the percent of the source's size the conversion
    /// saved (negative when larger), when the converter tells: `completed`, or
    /// `canceled` when it saved less than the request's `min_gain` (no new media).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConvertMessage {
    pub library: String,
    pub progress: ConvertProgress,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VideoMergeItem {
    pub media_id: String,
    pub request: crate::video::VideoConvertRequest,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VideoMergeRequest {
    pub id: String,
    pub items: Vec<VideoMergeItem>,
}

/// Sort direction of a list.
#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[strum(serialize_all = "UPPERCASE")]
#[serde(rename_all = "UPPERCASE")]
pub enum SqlOrder {
    ASC,
    #[default]
    DESC,
}

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, strum_macros::Display, EnumString, Default,
)]
#[strum(serialize_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub enum RsSort {
    #[default]
    Modified,
    Added,
    Created,
    Rating,
    Name,
    Size,
    /// How long a video or a sound lasts; medias without a duration count as the shortest.
    Duration,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsSortOrder {
    pub order: SqlOrder,
    pub sort: RsSort,
}

/// Filter of a media list.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaQuery {
    #[serde(default)]
    pub sort: RsSort,
    #[serde(default)]
    pub order: SqlOrder,

    pub added_before: Option<i64>,
    pub added_after: Option<i64>,

    pub created_before: Option<i64>,
    pub created_after: Option<i64>,

    pub modified_before: Option<i64>,
    pub modified_after: Option<i64>,

    pub before: Option<i64>,
    pub after: Option<i64>,
    /// Medias with every one of these tags. A tag counts when it, or a tag under it, is on
    /// the media itself or on a person the media is linked to (`Person::tags`).
    #[serde(default)]
    pub tags: Vec<String>,
    /// The least confidence of a tag on the media itself (none on it counts as 100). A
    /// person's tags have no confidence: they always count.
    #[serde(default)]
    pub tags_confidence: Option<u16>,
    /// Without the medias any of these tags would find in [`Self::tags`]: with it, or a
    /// tag under it, on themselves (at [`Self::tags_confidence`] at least) or on a person
    /// they are linked to.
    #[serde(default)]
    pub excluded_tags: Vec<String>,
    #[serde(default)]
    pub people: Vec<String>,
    #[serde(default)]
    pub series: Vec<String>,
    pub movie: Option<String>,
    pub book: Option<String>,
    pub limit: Option<usize>,
    #[serde(default)]
    pub types: Vec<FileType>,

    pub text: Option<String>,

    pub long: Option<f64>,
    pub lat: Option<f64>,
    pub distance: Option<f64>,
    /// Only the medias inside this area: `[west, south, east, north]`, in degrees. A
    /// west greater than east is an area crossing the 180th meridian. Ignored unless it
    /// holds four values.
    #[serde(default)]
    pub gps_square: Vec<f64>,

    pub min_duration: Option<u64>,
    pub max_duration: Option<u64>,

    pub min_rating: Option<f32>,
    pub max_rating: Option<f32>,

    pub min_size: Option<u64>,
    pub max_size: Option<u64>,

    pub vcodec: Option<String>,

    pub uploadkey: Option<String>,

    pub page_key: Option<String>,

    /// Adds to each media its search vector (`Media::embedding`), when it has one.
    /// Changes nothing else: not which medias are returned, nor their order.
    pub embedding: Option<bool>,

    /// For legacy if user put serialized query in filter field
    pub filter: Option<String>,
}

impl MediaQuery {
    pub fn new_empty() -> MediaQuery {
        MediaQuery {
            tags: vec![],
            ..Default::default()
        }
    }
    pub fn from_after(after: i64) -> MediaQuery {
        MediaQuery {
            after: Some(after),
            ..Default::default()
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaFileQuery {
    #[serde(default)]
    pub unsupported_mime: Vec<String>,

    pub page: Option<u32>,

    #[serde(default)]
    pub raw: bool,
}

#[cfg(test)]
mod upload_tests {
    use super::*;

    #[test]
    fn a_request_keeps_its_people_and_date() {
        let request = RsRequest {
            url: "https://example.test/photo.jpg".into(),
            people: Some(vec!["person-id".into()]),
            created: Some(1_700_000_000_000),
            ..Default::default()
        };
        let infos: MediaForUpdate = request.into();
        assert_eq!(infos.created, Some(1_700_000_000_000));
        let people = infos.add_people.unwrap();
        assert_eq!(people.len(), 1);
        assert_eq!(people[0].id, "person-id");
        assert_eq!(people[0].conf, Some(100));

        let bare: MediaForUpdate = RsRequest::default().into();
        assert_eq!(bare.created, None);
        assert_eq!(bare.add_people, None);
    }

    #[test]
    fn convert_progress_serializes_upload_eta_field_name() {
        let progress = ConvertProgress {
            id: "convert-1".to_string(),
            filename: "video.mp4".to_string(),
            converted_id: None,
            done: false,
            percent: 0.5,
            status: crate::video::RsVideoTranscodeStatus::Processing,
            remaining_secondes: Some(42),
            request: None,
            measuring: false,
            gain: None,
        };

        let json = serde_json::to_string(&progress).unwrap();
        assert!(json.contains("remainingSecondes"));
        assert!(!json.contains("estimatedRemainingSeconds"));
        assert!(!json.contains("measuring"));
    }

    #[test]
    fn convert_progress_measuring_is_optional() {
        let progress: ConvertProgress = serde_json::from_str(
            r#"{"id":"c","filename":"v.mp4","done":false,"percent":0,"status":"processing"}"#,
        )
        .unwrap();
        assert!(!progress.measuring);

        let measuring = ConvertProgress {
            measuring: true,
            ..progress
        };
        let json = serde_json::to_string(&measuring).unwrap();
        assert!(json.contains("\"measuring\":true"));
        assert!(!json.contains("gain"));
    }

    #[test]
    fn a_small_gain_and_denoise_go_in_camel_case() {
        let request = crate::video::VideoConvertRequest {
            min_gain: Some(15.0),
            denoise: Some(crate::video::VideoDenoise::Light),
            ..Default::default()
        };
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["minGain"], 15.0);
        assert_eq!(json["denoise"], "light");
        let left_out = serde_json::to_value(crate::video::VideoConvertRequest::default()).unwrap();
        assert!(left_out.get("minGain").is_none() && left_out.get("denoise").is_none());

        let progress: ConvertProgress = serde_json::from_str(
            r#"{"id":"c","filename":"v.mp4","done":true,"percent":1,"status":"canceled","gain":6.2}"#,
        )
        .unwrap();
        assert_eq!(progress.gain, Some(6.2));
    }
}

// endregion: --- Upload, events and queries

#[cfg(test)]
mod query_tests {
    use super::{MediaQuery, RsSort};

    #[test]
    fn a_query_leaves_tags_out_and_sorts_by_duration() {
        let query: MediaQuery =
            serde_json::from_str(r#"{"sort": "duration", "excludedTags": ["t1"]}"#).unwrap();
        assert_eq!(query.sort, RsSort::Duration);
        assert_eq!(query.excluded_tags, ["t1"]);
        let json = serde_json::to_value(&query).unwrap();
        assert_eq!(json["sort"], "duration");
        assert_eq!(json["excludedTags"], serde_json::json!(["t1"]));
        // An older app's query says nothing of them.
        let query: MediaQuery = serde_json::from_str("{}").unwrap();
        assert!(query.excluded_tags.is_empty());
    }
}
