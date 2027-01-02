//! The server API types moved here since 0.46.0 keep the JSON the server always
//! used.

use rs_plugin_common_interfaces::domain::{
    book::{BookQuery, RsBookSort},
    channel::ChannelQuery,
    deleted::DeletedQuery,
    embedding::{EmbeddingPassState, EmbeddingProgressMessage},
    episode::EpisodeQuery,
    external_images::ImageType,
    image::{ImageRequestOptions, ImageSize},
    library::{
        LibraryRole, LibrarySocketMessage, LibraryType, ServerLibrary, ServerLibraryForRead,
    },
    media::{
        DetectedFaceResult, FaceAssign, FaceBBox, FaceUnassign, MediaForUpdate, RsSort,
        RsSortOrder, SqlOrder,
    },
    media_progress::{MediasProgressMessage, RsMediaProgress},
    media_rating::{MediasRatingMessage, RsMediaRating},
    movie::{MovieQuery, RsMovieSort},
    person::{PeopleQuery, PersonForAdd, PersonForUpdate, PersonType},
    serie::{SerieForUpdate, SerieQuery, SerieStatus},
    tag::{TagForAdd, TagQuery},
    ElementAction,
};
use rs_plugin_common_interfaces::domain::{
    media::MediaItemReference, movie::Movie, person::Person, Relations,
};
use rs_plugin_common_interfaces::lookup::{
    RsLookupMatchType, RsLookupMetadataResult, RsLookupMetadataResultWrapper,
    RsLookupMetadataResults, SearchResultGroup, SseLookupSearchEvent,
};
use rs_plugin_common_interfaces::request::{RsGroupDownload, RsRequest};
use rs_plugin_common_interfaces::ElementType;
use serde_json::{json, Value};

fn to_json<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap()
}

#[test]
fn tag_query_json() {
    let query = TagQuery {
        name: Some("cat".into()),
        parent: Some("p".into()),
        path: Some("/animals".into()),
        after: Some(12),
        limit: Some(50),
        offset: Some(100),
    };
    let expected = json!({"name": "cat", "parent": "p", "path": "/animals", "after": 12, "limit": 50, "offset": 100});
    assert_eq!(to_json(&query), expected);
    assert_eq!(serde_json::from_value::<TagQuery>(expected).unwrap(), query);
    assert_eq!(
        to_json(&TagQuery::from_after(5)),
        json!({"name": null, "parent": null, "path": null, "after": 5, "limit": null, "offset": null})
    );
}

#[test]
fn people_query_json() {
    let query = PeopleQuery {
        after: Some(3),
        name: Some("Ann".into()),
        limit: Some(10),
        offset: Some(20),
    };
    let expected = json!({"after": 3, "name": "Ann", "limit": 10, "offset": 20});
    assert_eq!(to_json(&query), expected);
    assert_eq!(
        serde_json::from_value::<PeopleQuery>(expected).unwrap(),
        query
    );
    assert_eq!(PeopleQuery::from_name("Bob").name.as_deref(), Some("Bob"));
}

#[test]
fn serie_query_json() {
    let query = SerieQuery {
        person: Some("p1".into()),
        role: Some(PersonType::from("actor".to_string())),
        after: Some(7),
        name: Some("Show".into()),
        sort: RsSort::Added,
        order: SqlOrder::ASC,
        limit: Some(1),
        offset: Some(2),
    };
    let expected = json!({"person": "p1", "role": "actor", "after": 7, "name": "Show", "sort": "added", "order": "ASC", "limit": 1, "offset": 2});
    assert_eq!(to_json(&query), expected);
    assert_eq!(
        serde_json::from_value::<SerieQuery>(expected).unwrap(),
        query
    );
    // `sort` and `order` default when absent.
    let parsed: SerieQuery = serde_json::from_value(json!({"after": 7})).unwrap();
    assert_eq!(parsed, SerieQuery::from_after(7));
    assert_eq!(parsed.sort, RsSort::Modified);
    assert_eq!(parsed.order, SqlOrder::DESC);
}

#[test]
fn movie_query_json() {
    let query = MovieQuery {
        person: None,
        role: None,
        after: Some(9),
        in_digital: Some(true),
        watched: Some(false),
        sort: RsMovieSort::Custom("rating".into()),
        order: Some(SqlOrder::DESC),
        limit: Some(5),
        offset: None,
    };
    let expected = json!({"person": null, "role": null, "after": 9, "in_digital": true, "watched": false, "sort": "rating", "order": "DESC", "limit": 5, "offset": null});
    assert_eq!(to_json(&query), expected);
    assert_eq!(
        serde_json::from_value::<MovieQuery>(expected).unwrap(),
        query
    );
    // The sort is untagged: a unit variant is `null` in JSON, as it always was.
    assert_eq!(to_json(&RsMovieSort::Name), Value::Null);
    assert_eq!(RsMovieSort::Digitalairdate.to_string(), "digitalairdate");
    assert_eq!(MovieQuery::from_after(1).after, Some(1));
}

#[test]
fn episode_query_json() {
    let query = EpisodeQuery {
        serie_ref: Some("s1".into()),
        season: Some(2),
        not_seasons: vec![0],
        after: Some(11),
        aired_before: Some(100),
        aired_after: Some(50),
        sorts: vec![RsSortOrder {
            order: SqlOrder::ASC,
            sort: RsSort::Name,
        }],
        limit: Some(10),
        offset: Some(30),
    };
    let expected = json!({"serieRef": "s1", "season": 2, "notSeasons": [0], "after": 11, "airedBefore": 100, "airedAfter": 50, "sorts": [{"order": "ASC", "sort": "name"}], "limit": 10, "offset": 30});
    assert_eq!(to_json(&query), expected);
    assert_eq!(
        serde_json::from_value::<EpisodeQuery>(expected).unwrap(),
        query
    );
    assert_eq!(EpisodeQuery::new_empty().limit_or_default(), 200);
}

#[test]
fn book_query_json() {
    let query = BookQuery {
        after: Some(4),
        serie_ref: Some("s".into()),
        isbn13: Some("978".into()),
        openlibrary_edition_id: Some("ole".into()),
        openlibrary_work_id: Some("olw".into()),
        google_books_volume_id: Some("g".into()),
        asin: Some("a".into()),
        sort: RsBookSort::Volume,
        order: SqlOrder::ASC,
        limit: Some(3),
        offset: Some(6),
        ..Default::default()
    };
    let expected = json!({"person": null, "role": null, "after": 4, "name": null, "serieRef": "s", "isbn13": "978", "openlibraryEditionId": "ole", "openlibraryWorkId": "olw", "googleBooksVolumeId": "g", "asin": "a", "sort": "volume", "order": "ASC", "limit": 3, "offset": 6});
    assert_eq!(to_json(&query), expected);
    assert_eq!(
        serde_json::from_value::<BookQuery>(expected).unwrap(),
        query
    );
    assert_eq!(RsBookSort::default(), RsBookSort::Modified);
}

#[test]
fn deleted_query_json() {
    let query = DeletedQuery {
        after: Some(8),
        kind: Some(ElementType::Media),
        order: SqlOrder::ASC,
        limit: Some(100),
        offset: Some(0),
    };
    let expected = json!({"after": 8, "type": "media", "order": "ASC", "limit": 100, "offset": 0});
    assert_eq!(to_json(&query), expected);
    assert_eq!(
        serde_json::from_value::<DeletedQuery>(expected).unwrap(),
        query
    );
    let parsed: DeletedQuery = serde_json::from_value(json!({"after": 8})).unwrap();
    assert_eq!(parsed.order, SqlOrder::DESC);
}

#[test]
fn server_library_for_read_json() {
    let library = ServerLibrary {
        id: "lib".into(),
        name: "Photos".into(),
        source: "PathProvider".into(),
        root: None,
        kind: LibraryType::Photos,
        crypt: Some(true),
        password: Some("secret".into()),
        ..Default::default()
    };
    let read = ServerLibraryForRead::with_roles(library, &[LibraryRole::Read]);
    let json = to_json(&read);
    assert_eq!(json["id"], "lib");
    assert_eq!(json["type"], "photos");
    assert_eq!(json["source"], "PathProvider");
    assert_eq!(json["crypt"], true);
    assert_eq!(json["roles"], json!(["read"]));
    assert_eq!(json["passwordProtected"], true);
    assert_eq!(json["hidden"], false);
    assert!(json.get("root").is_none());
    assert!(json.get("password").is_none());
    assert!(json["settings"].is_object());
    assert!(read.is_crypted());
    assert!(!read.is_virtual());

    // What an older server sends, with few fields, still reads.
    let minimal: ServerLibraryForRead =
        serde_json::from_value(json!({"id": "l2", "name": "Shows", "type": "shows"})).unwrap();
    assert_eq!(minimal.kind, LibraryType::Shows);
    assert!(!minimal.password_protected);
    assert_eq!(
        to_json(&minimal),
        json!({"id": "l2", "name": "Shows", "type": "shows", "passwordProtected": false, "hidden": false})
    );

    let message = LibrarySocketMessage {
        action: ElementAction::Added,
        library: minimal,
    };
    assert_eq!(
        to_json(&message),
        json!({"action": "added", "library": {"id": "l2", "name": "Shows", "type": "shows", "passwordProtected": false, "hidden": false}})
    );
}

#[test]
fn event_messages_json() {
    let progress = MediasProgressMessage {
        library: "lib".into(),
        progress: RsMediaProgress {
            media_ref: "m".into(),
            user_ref: "u".into(),
            progress: 42,
            modified: 1000,
        },
    };
    let expected = json!({"library": "lib", "progress": {"mediaRef": "m", "userRef": "u", "progress": 42, "modified": 1000}});
    assert_eq!(to_json(&progress), expected);
    assert_eq!(
        serde_json::from_value::<MediasProgressMessage>(expected).unwrap(),
        progress
    );

    let rating = MediasRatingMessage {
        library: "lib".into(),
        rating: RsMediaRating {
            kind: ElementType::Media,
            ref_id: "m".into(),
            user_ref: "u".into(),
            rating: 4.5,
            modified: 1000,
        },
    };
    let expected = json!({"library": "lib", "rating": {"type": "media", "refId": "m", "userRef": "u", "rating": 4.5, "modified": 1000}});
    assert_eq!(to_json(&rating), expected);
    assert_eq!(
        serde_json::from_value::<MediasRatingMessage>(expected).unwrap(),
        rating
    );

    let embedding = EmbeddingProgressMessage {
        library: "lib".into(),
        state: EmbeddingPassState::Running,
        embedder: "clip".into(),
        processed: 3,
        embedded: 2,
        total: 10,
    };
    let expected = json!({"library": "lib", "state": "running", "embedder": "clip", "processed": 3, "embedded": 2, "total": 10});
    assert_eq!(to_json(&embedding), expected);
    assert_eq!(
        serde_json::from_value::<EmbeddingProgressMessage>(expected).unwrap(),
        embedding
    );
}

#[test]
fn tag_for_add_json() {
    // What an app sends: the other fields are optional.
    let tag: TagForAdd = serde_json::from_value(json!({"name": "beach", "parent": "p1"})).unwrap();
    assert_eq!(tag.name, "beach");
    assert_eq!(tag.parent.as_deref(), Some("p1"));
    assert!(!tag.generated);

    let tag = TagForAdd {
        name: "beach".into(),
        kind: Some("place".into()),
        alt: Some(vec!["sea".into()]),
        generated: true,
        ..Default::default()
    };
    assert_eq!(
        to_json(&tag),
        json!({"name": "beach", "parent": null, "type": "place", "alt": ["sea"],
            "generated": true, "otherids": null})
    );
}

#[test]
fn person_for_add_json() {
    let person: PersonForAdd = serde_json::from_value(json!({"name": "Alice"})).unwrap();
    assert_eq!(person.name, "Alice");
    assert!(!person.generated);

    let person = PersonForAdd {
        name: "Alice".into(),
        kind: Some(PersonType::Actor),
        birthday: Some(12),
        tmdb: Some(7),
        ..Default::default()
    };
    let json = to_json(&person);
    assert_eq!(json["type"], "Actor");
    assert_eq!(json["birthday"], 12);
    assert_eq!(json["tmdb"], 7);
    assert_eq!(json["socials"], Value::Null);
}

#[test]
fn person_for_update_json() {
    let update: PersonForUpdate = serde_json::from_value(json!({
        "name": "Alice", "type": "Director", "addAlts": ["Al"], "removeAlts": ["A."],
        "addSocialUrl": "https://example.com/alice", "addOtherids": ["imdb:nm1"],
        "removeOtherids": ["tmdb:2"], "generated": false
    }))
    .unwrap();
    assert_eq!(update.name.as_deref(), Some("Alice"));
    assert_eq!(update.kind, Some(PersonType::Director));
    assert_eq!(update.add_alts, Some(vec!["Al".to_string()]));
    assert_eq!(update.remove_alts, Some(vec!["A.".to_string()]));
    assert_eq!(
        update.add_social_url.as_deref(),
        Some("https://example.com/alice")
    );
    assert_eq!(update.add_otherids, Some(vec!["imdb:nm1".to_string()]));
    assert_eq!(update.remove_otherids, Some(vec!["tmdb:2".to_string()]));
    assert_eq!(update.generated, Some(false));

    let json = to_json(&PersonForUpdate {
        add_alts: Some(vec!["Al".into()]),
        ..Default::default()
    });
    assert_eq!(json["addAlts"], json!(["Al"]));
    assert_eq!(json["addSocials"], Value::Null);
    assert_eq!(json["removeSocials"], Value::Null);
}

#[test]
fn person_tags_json() {
    // None: left out, and a person from a server without them still reads.
    let json = to_json(&Person::default());
    assert!(json.get("tags").is_none());
    assert_eq!(serde_json::from_value::<Person>(json).unwrap().tags, None);

    let person = Person {
        tags: Some(vec!["t1".into(), "t2".into()]),
        ..Default::default()
    };
    let json = to_json(&person);
    assert_eq!(json["tags"], json!(["t1", "t2"]));
    assert_eq!(serde_json::from_value::<Person>(json).unwrap(), person);

    let update: PersonForUpdate =
        serde_json::from_value(json!({"addTags": ["t1"], "removeTags": ["t2"]})).unwrap();
    assert_eq!(update.add_tags, Some(vec!["t1".to_string()]));
    assert_eq!(update.remove_tags, Some(vec!["t2".to_string()]));

    let add: PersonForAdd =
        serde_json::from_value(json!({"name": "Alice", "tags": ["t1"]})).unwrap();
    assert_eq!(add.tags, Some(vec!["t1".to_string()]));
}

#[test]
fn serie_for_update_json() {
    let update = SerieForUpdate {
        name: Some("Dark".into()),
        status: Some(SerieStatus::Ended),
        remove_tags: Some(vec!["t1".into()]),
        add_alts: Some(vec!["Dunkel".into()]),
        imdb_rating: Some(8.5),
        max_created: Some(99),
        openlibrary_work_id: Some("OL1W".into()),
        anilist_manga_id: Some(3),
        ..Default::default()
    };
    let json = to_json(&update);
    assert_eq!(json["name"], "Dark");
    assert_eq!(json["status"], "ended");
    assert_eq!(json["removeTags"], json!(["t1"]));
    assert_eq!(json["addAlts"], json!(["Dunkel"]));
    assert_eq!(json["imdbRating"], 8.5);
    assert_eq!(json["maxCreated"], 99);
    assert_eq!(json["openlibraryWorkId"], "OL1W");
    assert_eq!(json["anilistMangaId"], 3);
    assert_eq!(json["addTags"], Value::Null);
    assert_eq!(
        serde_json::from_value::<SerieForUpdate>(json).unwrap(),
        update
    );
    // A change of one field.
    let update: SerieForUpdate = serde_json::from_value(json!({"type": "anime"})).unwrap();
    assert_eq!(update.kind.as_deref(), Some("anime"));
}

#[test]
fn channel_query_json() {
    let query = ChannelQuery {
        tag: Some("t1".into()),
        name: Some("news".into()),
        limit: Some(100),
        offset: Some(200),
    };
    let expected = json!({"tag": "t1", "name": "news", "limit": 100, "offset": 200});
    assert_eq!(to_json(&query), expected);
    assert_eq!(
        serde_json::from_value::<ChannelQuery>(expected).unwrap(),
        query
    );
    // The older name of `tag`.
    let query: ChannelQuery = serde_json::from_value(json!({"groupTag": "t2"})).unwrap();
    assert_eq!(query.tag.as_deref(), Some("t2"));
    assert_eq!(
        serde_json::from_value::<ChannelQuery>(json!({})).unwrap(),
        ChannelQuery::default()
    );
}

#[test]
fn image_request_options_json() {
    for (size, name, width) in [
        (ImageSize::Thumb, "thumb", 258),
        (ImageSize::Small, "small", 512),
        (ImageSize::Large, "large", 1024),
    ] {
        assert_eq!(to_json(&size), json!(name));
        assert_eq!(
            serde_json::from_value::<ImageSize>(json!(name)).unwrap(),
            size
        );
        assert_eq!(size.to_string(), name);
        assert_eq!(size.to_size(), width);
        assert_eq!(size.to_filename_element(), format!(".{name}"));
    }
    assert_eq!(to_json(&ImageSize::Custom(300)), json!({"custom": 300}));
    assert_eq!(ImageSize::Custom(300).to_string(), "300");
    assert_eq!("300".parse::<ImageSize>(), Ok(ImageSize::Custom(300)));
    assert_eq!("thumb".parse::<ImageSize>(), Ok(ImageSize::Thumb));
    assert_eq!("huge".parse::<ImageSize>(), Err(()));
    assert_eq!(ImageSize::optional_to_filename_element(&None), "");

    let options = ImageRequestOptions {
        size: Some(ImageSize::Thumb),
        kind: Some(ImageType::Poster),
        defaulting: true,
    };
    let expected = json!({"size": "thumb", "type": "poster", "defaulting": true});
    assert_eq!(to_json(&options), expected);
    assert_eq!(
        serde_json::from_value::<ImageRequestOptions>(expected).unwrap(),
        options
    );
    assert_eq!(
        serde_json::from_value::<ImageRequestOptions>(json!({})).unwrap(),
        ImageRequestOptions::default()
    );
}

/// The payload structs of the server's search streams, as the server has them
/// (`src/routes/mod.rs`): they borrow their data. The shared types are owned and must
/// give the same JSON.
mod server {
    use rs_plugin_common_interfaces::lookup::{RsLookupMatchType, RsLookupMetadataResults};
    use rs_plugin_common_interfaces::request::{RsGroupDownload, RsRequest};
    use serde::Serialize;

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SseSearchEvent<'a> {
        pub source_id: &'a str,
        pub source_name: &'a str,
        #[serde(flatten)]
        pub data: &'a RsLookupMetadataResults,
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SseLookupSearchEvent<'a> {
        pub source_id: &'a str,
        pub source_name: &'a str,
        pub results: &'a [SseLookupSearchResult<'a>],
        pub downloads: &'a [RsGroupDownload],
        #[serde(skip_serializing_if = "Option::is_none")]
        pub next_page_key: Option<&'a str>,
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SseLookupSearchResult<'a> {
        pub request: &'a RsRequest,
        pub match_type: Option<RsLookupMatchType>,
    }

    impl<'a> SseLookupSearchResult<'a> {
        pub fn from_groups(groups: &'a [RsGroupDownload]) -> Vec<Self> {
            groups
                .iter()
                .flat_map(|download| {
                    download
                        .requests
                        .iter()
                        .map(|request| SseLookupSearchResult {
                            request,
                            match_type: download.match_type.clone(),
                        })
                })
                .collect()
        }
    }
}

#[test]
fn search_result_group_json() {
    let data = RsLookupMetadataResults {
        results: vec![
            RsLookupMetadataResultWrapper {
                metadata: RsLookupMetadataResult::Movie(Movie {
                    id: "tmdb:348".into(),
                    name: "Alien".into(),
                    year: Some(1979),
                    ..Default::default()
                }),
                relations: Some(Relations {
                    tags: Some(vec![MediaItemReference {
                        id: "t1".into(),
                        conf: None,
                        model: None,
                    }]),
                    ..Default::default()
                }),
                match_type: Some(RsLookupMatchType::ExactText),
            },
            RsLookupMetadataResultWrapper {
                metadata: RsLookupMetadataResult::Person(Person {
                    id: "tmdb:10205".into(),
                    name: "Sigourney Weaver".into(),
                    kind: Some(PersonType::Actor),
                    ..Default::default()
                }),
                relations: None,
                match_type: None,
            },
        ],
        next_page_key: Some("2".into()),
    };
    let from_server = serde_json::to_string(&server::SseSearchEvent {
        source_id: "plugin-1",
        source_name: "TMDB",
        data: &data,
    })
    .unwrap();

    let group = SearchResultGroup {
        source_id: "plugin-1".into(),
        source_name: "TMDB".into(),
        data,
    };
    assert_eq!(serde_json::to_string(&group).unwrap(), from_server);
    assert_eq!(
        serde_json::from_str::<SearchResultGroup>(&from_server).unwrap(),
        group
    );

    // An event as a client receives it.
    let group: SearchResultGroup = serde_json::from_value(json!({
        "sourceId": "plugin-2", "sourceName": "Open Library",
        "results": [
            {"metadata": {"book": {"id": "isbn13:9780441172719", "name": "Dune", "year": 1965,
                "modified": 0, "added": 0}},
             "relations": {"peopleDetails": [{"id": "p1", "name": "Frank Herbert",
                "modified": 0, "added": 0, "posterv": 0, "generated": false,
                "roles": ["Author"]}]},
             "matchType": "exactId"},
            {"metadata": {"serie": {"id": "s1", "name": "Dark", "modified": 0, "added": 0,
                "posterv": 0, "backgroundv": 0, "cardv": 0}}}
        ]
    }))
    .unwrap();
    assert_eq!(group.source_name, "Open Library");
    assert_eq!(group.data.next_page_key, None);
    let RsLookupMetadataResult::Book(book) = &group.data.results[0].metadata else {
        panic!("not a book");
    };
    assert_eq!(book.name, "Dune");
    assert_eq!(
        group.data.results[0].match_type,
        Some(RsLookupMatchType::ExactId)
    );
    let relations = group.data.results[0].relations.as_ref().unwrap();
    assert_eq!(
        relations.people_details.as_ref().unwrap()[0].person.name,
        "Frank Herbert"
    );
    assert!(matches!(
        group.data.results[1].metadata,
        RsLookupMetadataResult::Serie(_)
    ));
    // Without a next page, the key is left out.
    assert!(to_json(&group).get("nextPageKey").is_none());
}

#[test]
fn what_the_library_has_and_how_many_files_a_post_has() {
    let new = RsGroupDownload::default();
    assert!(to_json(&new).get("inLibrary").is_none());
    let added = RsGroupDownload {
        in_library: true,
        ..Default::default()
    };
    let json = to_json(&added);
    assert_eq!(json["inLibrary"], true);
    assert_eq!(
        serde_json::from_value::<RsGroupDownload>(json).unwrap(),
        added
    );
    let older: RsGroupDownload = serde_json::from_str(r#"{"requests": []}"#).unwrap();
    assert!(!older.in_library);

    let album = RsRequest {
        file_count: Some(3),
        ..Default::default()
    };
    assert_eq!(to_json(&album)["fileCount"], 3);
    assert!(to_json(&RsRequest::default()).get("fileCount").is_none());
}

#[test]
fn sse_lookup_search_event_json() {
    let request = |url: &str| RsRequest {
        url: url.into(),
        movie: Some("m1".into()),
        ..Default::default()
    };
    let downloads = vec![
        RsGroupDownload {
            group: true,
            group_filename: Some("Alien (1979)".into()),
            requests: vec![
                request("https://e.com/alien.cd1.mkv"),
                request("https://e.com/alien.cd2.mkv"),
            ],
            match_type: Some(RsLookupMatchType::ExactId),
            ..Default::default()
        },
        RsGroupDownload {
            requests: vec![request("https://e.com/alien.mkv")],
            ..Default::default()
        },
    ];
    for next_page_key in [Some("cursor-2"), None] {
        let results = server::SseLookupSearchResult::from_groups(&downloads);
        let from_server = serde_json::to_string(&server::SseLookupSearchEvent {
            source_id: "plugin-1",
            source_name: "Indexer",
            results: &results,
            downloads: &downloads,
            next_page_key,
        })
        .unwrap();

        let event = SseLookupSearchEvent::new(
            "plugin-1".into(),
            "Indexer".into(),
            downloads.clone(),
            next_page_key.map(str::to_owned),
        );
        assert_eq!(serde_json::to_string(&event).unwrap(), from_server);
        assert_eq!(
            serde_json::from_str::<SseLookupSearchEvent>(&from_server).unwrap(),
            event
        );
    }

    let event = SseLookupSearchEvent::new("plugin-1".into(), "Indexer".into(), downloads, None);
    let wire = to_json(&event);
    assert_eq!(wire["sourceId"], "plugin-1");
    assert_eq!(wire["sourceName"], "Indexer");
    // Each request of each download, with the download's match type.
    let urls: Vec<&str> = event
        .results
        .iter()
        .map(|result| result.request.url.as_str())
        .collect();
    assert_eq!(
        urls,
        [
            "https://e.com/alien.cd1.mkv",
            "https://e.com/alien.cd2.mkv",
            "https://e.com/alien.mkv"
        ]
    );
    assert_eq!(wire["results"][1]["matchType"], "exactId");
    assert_eq!(wire["results"][2]["matchType"], Value::Null);
    assert_eq!(wire["downloads"][0]["group"], true);
    assert_eq!(wire["downloads"][0]["requests"][1]["movie"], "m1");
    assert!(wire.get("nextPageKey").is_none());

    // A server that sends only `results`.
    let event: SseLookupSearchEvent = serde_json::from_value(json!({
        "sourceId": "plugin-1", "sourceName": "Indexer",
        "results": [{"request": {"url": "https://e.com/alien.mkv"}}]
    }))
    .unwrap();
    assert_eq!(event.results[0].request.url, "https://e.com/alien.mkv");
    assert_eq!(event.results[0].match_type, None);
    assert!(event.downloads.is_empty());
    assert_eq!(event.checked, None);
    assert!(to_json(&event).get("checked").is_none());

    // A source whose results the server keeps, with a thumbnail it has a copy of.
    let wire = json!({
        "url": "https://e.com/p/1",
        "thumbnail": {"url": "https://e.com/1.jpg?expires=1", "savedPicture": "abc"}
    });
    let request: RsRequest = serde_json::from_value(wire).unwrap();
    let thumbnail = request.thumbnail.as_deref().unwrap();
    assert_eq!(thumbnail.saved_picture.as_deref(), Some("abc"));
    assert_eq!(to_json(&request)["thumbnail"]["savedPicture"], "abc");
    assert!(to_json(&request).get("savedPicture").is_none());
    let event = SseLookupSearchEvent {
        checked: Some(1_700_000_000_000),
        ..event
    };
    assert_eq!(to_json(&event)["checked"], 1_700_000_000_000_i64);
}

#[test]
fn face_assign_json() {
    let assign = FaceAssign {
        face_ids: vec!["f1".into(), "f2".into()],
        person_id: "p1".into(),
    };
    let expected = json!({"faceIds": ["f1", "f2"], "personId": "p1"});
    assert_eq!(to_json(&assign), expected);
    assert_eq!(
        serde_json::from_value::<FaceAssign>(expected).unwrap(),
        assign
    );

    let unassign = FaceUnassign {
        face_ids: vec!["f1".into()],
    };
    let expected = json!({"faceIds": ["f1"]});
    assert_eq!(to_json(&unassign), expected);
    assert_eq!(
        serde_json::from_value::<FaceUnassign>(expected).unwrap(),
        unassign
    );
}

#[test]
fn detected_face_result_json() {
    let face = DetectedFaceResult {
        face_id: Some("f1".into()),
        confidence: 0.5,
        bbox: FaceBBox {
            x1: 1.0,
            y1: 2.0,
            x2: 3.0,
            y2: 4.0,
            video_s: Some(1.5),
            video_percent: None,
        },
    };
    let expected = json!({"faceId": "f1", "confidence": 0.5,
        "bbox": {"x1": 1.0, "y1": 2.0, "x2": 3.0, "y2": 4.0, "videoS": 1.5}});
    assert_eq!(to_json(&face), expected);
    assert_eq!(
        serde_json::from_value::<DetectedFaceResult>(expected).unwrap(),
        face
    );
}

#[test]
fn media_update_removes_a_movie_or_a_book() {
    // As the web app sends it.
    let update: MediaForUpdate =
        serde_json::from_value(json!({"removeMovie": "film1", "removeBook": "book1"})).unwrap();
    assert_eq!(update.remove_movie.as_deref(), Some("film1"));
    assert_eq!(update.remove_book.as_deref(), Some("book1"));
    assert_eq!(to_json(&update)["removeMovie"], "film1");

    // Left out when not set, for the servers before them.
    let json = to_json(&MediaForUpdate::default());
    assert!(json.get("removeMovie").is_none() && json.get("removeBook").is_none());
}

#[test]
fn a_merged_media_update_keeps_the_last_word_on_the_movie_and_the_book() {
    let removal = MediaForUpdate {
        remove_movie: Some("film1".into()),
        remove_book: Some("book1".into()),
        ..Default::default()
    };
    // Kept through a merge.
    let merged = MediaForUpdate::default().merged(removal.clone());
    assert_eq!(merged.remove_movie.as_deref(), Some("film1"));
    assert_eq!(merged.remove_book.as_deref(), Some("book1"));

    // A later removal wins over an earlier set, and a later set over a removal.
    let set = MediaForUpdate {
        movie: Some("film1".into()),
        book: Some("book1".into()),
        ..Default::default()
    };
    let removed = set.clone().merged(removal.clone());
    assert_eq!(
        (removed.movie, removed.remove_movie.as_deref()),
        (None, Some("film1"))
    );
    assert_eq!(
        (removed.book, removed.remove_book.as_deref()),
        (None, Some("book1"))
    );
    let set_again = removal.clone().merged(set);
    assert_eq!(
        (set_again.movie.as_deref(), set_again.remove_movie),
        (Some("film1"), None)
    );
    assert_eq!(
        (set_again.book.as_deref(), set_again.remove_book),
        (Some("book1"), None)
    );

    // A patch saying nothing about them keeps them.
    let rated = MediaForUpdate {
        rating: Some(5),
        ..Default::default()
    };
    let kept = removal.merged(rated);
    assert_eq!(kept.remove_movie.as_deref(), Some("film1"));
}

#[test]
fn video_convert_plugin_keeps_the_server_json() {
    use rs_plugin_common_interfaces::video::VideoConvertPlugin;
    let plugin = VideoConvertPlugin {
        id: "p1".into(),
        name: "Cloud encoder".into(),
        credential: Some("main".into()),
        capabilities: None,
    };
    assert_eq!(
        serde_json::to_value(&plugin).unwrap(),
        json!({"id": "p1", "name": "Cloud encoder", "credential": "main", "capabilities": null})
    );
    let read: VideoConvertPlugin = serde_json::from_value(
        json!({"id": "p1", "name": "Cloud encoder", "credential": null, "capabilities": null}),
    )
    .unwrap();
    assert_eq!(read.credential, None);
}

#[test]
fn video_transcode_job_status_reads_the_time_left() {
    use rs_plugin_common_interfaces::video::{RsVideoTranscodeJobStatus, RsVideoTranscodeStatus};
    // A service that does not tell it.
    let status: RsVideoTranscodeJobStatus =
        serde_json::from_value(json!({"id": "job", "status": "processing", "progress": 0.5}))
            .unwrap();
    assert_eq!(status.remaining, None);
    assert_eq!(
        to_json(&status),
        json!({"id": "job", "status": "processing", "progress": 0.5})
    );
    // Fields it does not know are ignored.
    let status: RsVideoTranscodeJobStatus = serde_json::from_value(json!({
        "id": "job", "status": "downloading", "progress": 0.05, "remaining": 120,
        "createdAt": 1, "error": null
    }))
    .unwrap();
    assert_eq!(status.status, RsVideoTranscodeStatus::Downloading);
    assert_eq!(status.remaining, Some(120));
    assert_eq!(to_json(&status)["remaining"], json!(120));
}

#[test]
fn library_add_and_update_keep_the_server_json() {
    use rs_plugin_common_interfaces::domain::library::{
        ServerLibraryForAdd, ServerLibraryForUpdate, ServerLibrarySettings,
        ServerLibrarySettingsPatch,
    };
    let add = ServerLibraryForAdd {
        name: "Photos".into(),
        source: "PathProvider".into(),
        root: Some("/data/photos".into()),
        settings: ServerLibrarySettings::default(),
        kind: LibraryType::Photos,
        password: Some("secret".into()),
        ..Default::default()
    };
    assert_eq!(
        to_json(&add),
        json!({"name": "Photos", "source": "PathProvider", "root": "/data/photos", "settings": {},
            "type": "photos", "crypt": null, "credentials": null, "plugin": null, "password": "secret"})
    );

    // Only what changes is sent.
    let update = ServerLibraryForUpdate {
        name: Some("Family".into()),
        settings: Some(ServerLibrarySettingsPatch {
            face_threshold: Some(Some(0.7)),
            data_path: Some(None),
            ..Default::default()
        }),
        ..Default::default()
    };
    let expected =
        json!({"name": "Family", "settings": {"faceThreshold": 0.7f32, "dataPath": null}});
    assert_eq!(to_json(&update), expected);
    let read: ServerLibraryForUpdate = serde_json::from_value(expected).unwrap();
    assert_eq!(read.name.as_deref(), Some("Family"));

    // The password goes through the library's encryption.
    let error = serde_json::from_value::<ServerLibraryForUpdate>(json!({"password": "x"}))
        .unwrap_err()
        .to_string();
    assert!(error.contains("encryption endpoint"), "{error}");
}

#[test]
fn library_encryption_keeps_the_server_json() {
    use rs_plugin_common_interfaces::domain::library::{
        LibraryEncryptionRequest, LibraryEncryptionStatus,
    };
    assert_eq!(
        to_json(&LibraryEncryptionRequest {
            password: "pw".into()
        }),
        json!({"password": "pw"})
    );
    let status = LibraryEncryptionStatus {
        phase: "running".into(),
        processed_items: 3,
        total_items: 10,
        last_error: None,
        password_protected: false,
        target_password_protected: Some(true),
    };
    let expected = json!({"phase": "running", "processedItems": 3, "totalItems": 10,
        "passwordProtected": false, "targetPasswordProtected": true});
    assert_eq!(to_json(&status), expected);
    assert_eq!(
        serde_json::from_value::<LibraryEncryptionStatus>(expected).unwrap(),
        status
    );
}

#[test]
fn media_embeddings_keep_the_server_json() {
    use rs_plugin_common_interfaces::domain::embedding::{
        EmbeddingModelState, MediaEmbeddingCounts, MediaEmbeddingProcessResult,
        MediaEmbeddingProcessStatus, MediaEmbeddingStatus,
    };
    let status = MediaEmbeddingStatus {
        embedder: "siglip2".into(),
        dimension: 768,
        search_dimension: 768,
        enabled: true,
        paused: false,
        model: EmbeddingModelState::Downloading,
        running: true,
        counts: MediaEmbeddingCounts {
            total: 10,
            embedded: 4,
            pending: 5,
            failed: 1,
        },
    };
    let expected = json!({"embedder": "siglip2", "dimension": 768, "searchDimension": 768,
        "enabled": true, "paused": false, "model": "downloading", "running": true,
        "total": 10, "embedded": 4, "pending": 5, "failed": 1});
    assert_eq!(to_json(&status), expected);
    assert_eq!(
        serde_json::from_value::<MediaEmbeddingStatus>(expected).unwrap(),
        status
    );

    let started = json!({"status": "alreadyRunning", "message": "next pass"});
    assert_eq!(
        serde_json::from_value::<MediaEmbeddingProcessResult>(started)
            .unwrap()
            .status,
        MediaEmbeddingProcessStatus::AlreadyRunning
    );
}

#[test]
fn library_stats_keep_the_server_json() {
    use rs_plugin_common_interfaces::domain::library_stats::LibraryStats;
    let json = json!({
        "medias": {"count": 2, "size": 300, "byType": {"photo": {"count": 2, "size": 300}},
            "lastAdded": 1700000000000i64},
        "storage": {"used": 300, "free": 1000, "total": 2000, "volume": "C:"},
        "entities": {"movies": 0, "series": 0, "episodes": 0, "people": 3, "tags": 1, "books": 0, "channels": 0},
        "duplicates": {"groups": 1, "extraMedias": 1, "extraSize": 150},
        "processing": {
            "faces": {"pending": 1, "failed": 0, "unassigned": 4},
            "embeddings": {"total": 2, "embedded": 1, "pending": 1, "failed": 0},
            "encryption": {"phase": "idle", "processedItems": 0, "totalItems": 0, "passwordProtected": false}
        },
        "lastBackup": {"id": "b", "name": "NAS", "date": 1700000000000i64, "size": 500},
        "server": {"databaseSize": 4096, "dataSize": 8192}
    });
    let stats: LibraryStats = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(stats.processing.faces.unassigned, 4);
    assert_eq!(to_json(&stats), json);
}

#[test]
fn backup_request_json() {
    use rs_plugin_common_interfaces::domain::backup::{BackupForAdd, BackupForUpdate};
    let add = BackupForAdd {
        name: "NAS".into(),
        source: "PathProvider".into(),
        credentials: None,
        plugin: None,
        library: Some("lib".into()),
        path: "/backups".into(),
        schedule: Some("0 2 * * *".into()),
        filter: None,
        last: None,
        password: None,
        encrypt: false,
        max_versions: 2,
        max_database_versions: 3,
    };
    assert_eq!(
        to_json(&add),
        json!({"name": "NAS", "source": "PathProvider", "library": "lib", "path": "/backups",
            "schedule": "0 2 * * *", "maxVersions": 2, "maxDatabaseVersions": 3})
    );
    // The versions kept have defaults.
    let read: BackupForAdd =
        serde_json::from_value(json!({"name": "NAS", "source": "PathProvider", "path": "/b"}))
            .unwrap();
    assert_eq!((read.max_versions, read.max_database_versions), (1, 3));

    // Only what changes is sent; a null schedule turns it off, an absent one keeps it.
    let update = BackupForUpdate {
        name: Some("Cloud".into()),
        schedule: Some(None),
        ..Default::default()
    };
    let expected = json!({"name": "Cloud", "schedule": null});
    assert_eq!(to_json(&update), expected);
    let read: BackupForUpdate = serde_json::from_value(expected).unwrap();
    assert_eq!(read.schedule, Some(None));
    let read: BackupForUpdate = serde_json::from_value(json!({"name": "Cloud"})).unwrap();
    assert_eq!(read.schedule, None);
    assert!(!read.encrypt);
    let encrypt = BackupForUpdate {
        encrypt: true,
        ..Default::default()
    };
    assert_eq!(to_json(&encrypt), json!({"encrypt": true}));
}

/// Written in the files of backups: this JSON is read years later.
#[test]
fn backup_file_infos_json() {
    use rs_plugin_common_interfaces::domain::backup::{BackupFileInfos, BackupFileKind};
    use rs_plugin_common_interfaces::domain::media::Media;
    let infos = BackupFileInfos {
        kind: BackupFileKind::Media,
        backup: "b".into(),
        library: Some("lib".into()),
        file: "m".into(),
        sourcehash: "version:hash:f".into(),
        modified: 1,
        added: 2,
        size: Some(3),
        media: Some(Media {
            id: "m".into(),
            ..Default::default()
        }),
    };
    let json = to_json(&infos);
    assert_eq!(json["type"], "media");
    assert_eq!(json["media"]["id"], "m");
    assert_eq!(
        serde_json::from_value::<BackupFileInfos>(json).unwrap(),
        infos
    );
    for (name, kind) in [
        ("library", BackupFileKind::Library),
        ("database", BackupFileKind::Database),
        ("config", BackupFileKind::Config),
    ] {
        let json = json!({"type": name, "backup": "b", "file": "db", "sourcehash": "h",
            "modified": 1, "added": 2});
        let read: BackupFileInfos = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(read.kind, kind);
        assert_eq!(to_json(&read), json);
    }
}

#[test]
fn request_require_user_carries_its_action() {
    use rs_plugin_common_interfaces::request::{RsRequestStatus, RsRequireUser, RsUserAction};
    let request = RsRequest {
        url: "https://a.example/file/1".into(),
        status: RsRequestStatus::RequireUser,
        require_user: Some(RsRequireUser {
            action: RsUserAction::Verify,
            url: "https://a.example/".into(),
        }),
        ..Default::default()
    };
    let json = to_json(&request);
    assert_eq!(json["status"], "requireUser");
    assert_eq!(
        json["requireUser"],
        json!({"action": "verify", "url": "https://a.example/"})
    );
    assert_eq!(serde_json::from_value::<RsRequest>(json).unwrap(), request);

    // Left out when not set; the removed statuses no longer read.
    assert!(to_json(&RsRequest::default()).get("requireUser").is_none());
    for removed in ["processed", "intermediate", "needParsing"] {
        assert!(serde_json::from_value::<RsRequestStatus>(json!(removed)).is_err());
    }
    assert_eq!(
        serde_json::from_value::<RsUserAction>(json!("browser")).unwrap(),
        RsUserAction::Browser
    );
}

#[test]
fn request_manifest_json() {
    use rs_plugin_common_interfaces::request::{RsManifestKind, RsRequestManifest};
    let request = RsRequest {
        url: "https://a.example/p/1/1.mp4".into(),
        manifest: Some(RsRequestManifest {
            kind: RsManifestKind::Dash,
            data: Some("<MPD/>".into()),
            fallback: Some("https://cdn.a.example/1.mp4".into()),
        }),
        ..Default::default()
    };
    let json = to_json(&request);
    assert_eq!(
        json["manifest"],
        json!({"kind": "dash", "data": "<MPD/>", "fallback": "https://cdn.a.example/1.mp4"})
    );
    assert_eq!(serde_json::from_value::<RsRequest>(json).unwrap(), request);

    // Only the kind is required; left out when not set.
    let read: RsRequest = serde_json::from_value(json!({
        "url": "https://a.example/v.m3u8",
        "jsonBody": null,
        "manifest": {"kind": "hls"}
    }))
    .unwrap();
    let manifest = read.manifest.unwrap();
    assert_eq!(manifest.kind, RsManifestKind::Hls);
    assert_eq!((manifest.data, manifest.fallback), (None, None));
    assert!(to_json(&RsRequest::default()).get("manifest").is_none());
}

#[test]
fn media_readiness_json() {
    use rs_plugin_common_interfaces::domain::request_processing::MediaReadiness;
    assert_eq!(to_json(&MediaReadiness::Ready), json!({"state": "ready"}));
    let require_add = MediaReadiness::RequireAdd {
        request: RsRequest {
            url: "magnet:?xt=urn:btih:a".into(),
            plugin_id: Some("p".into()),
            permanent: true,
            ..Default::default()
        },
    };
    let json = to_json(&require_add);
    assert_eq!(json["state"], "requireAdd");
    assert_eq!(json["request"]["pluginId"], "p");
    assert_eq!(
        serde_json::from_value::<MediaReadiness>(json).unwrap(),
        require_add
    );
}

#[test]
fn a_refused_credential_and_the_libraries_needing_a_sign_in_json() {
    use rs_plugin_common_interfaces::domain::credential::Credential;
    use rs_plugin_common_interfaces::domain::library::LibrarySignIn;
    use rs_plugin_common_interfaces::domain::plugin::Plugin;
    use rs_plugin_common_interfaces::{CredentialType, PluginInformation};

    // Stored before the flag: still reads, and writes no flag.
    let stored = json!({
        "id": "c", "name": "Site", "source": "plugin:site.wasm", "type": {"type": "token"},
        "login": null, "password": "secret", "settings": {}, "userRef": null,
        "refreshToken": null, "expires": null
    });
    let credential: Credential = serde_json::from_value(stored.clone()).unwrap();
    assert_eq!(credential.refused, None);
    assert_eq!(to_json(&credential), stored);

    let refused = Credential {
        refused: Some(1_700_000_000_000),
        refused_reason: Some("session ended".into()),
        ..credential
    };
    let json = to_json(&refused);
    assert_eq!(json["refused"], 1_700_000_000_000i64);
    assert_eq!(json["refusedReason"], "session ended");

    let cookies = CredentialType::Cookies {
        url: "https://site.example/login".into(),
    };
    assert_eq!(
        to_json(&cookies),
        json!({"type": "cookies", "url": "https://site.example/login"})
    );
    assert_eq!(
        serde_json::from_value::<CredentialType>(to_json(&cookies)).unwrap(),
        cookies
    );
    assert_eq!(cookies.to_string(), "cookies");

    let infos: PluginInformation = serde_json::from_value(json!({
        "name": "p", "capabilities": [], "publisher": "x", "description": "d",
        "version": 1, "interfaceVersion": 1, "credentialHelp": "Copy the session cookie"
    }))
    .unwrap();
    assert_eq!(
        infos.credential_help.as_deref(),
        Some("Copy the session cookie")
    );
    assert!(to_json(&PluginInformation::default())
        .get("credentialHelp")
        .is_none());
    assert!(to_json(&Plugin::default()).get("credentialHelp").is_none());

    let mut library: ServerLibraryForRead =
        serde_json::from_value(json!({"id": "l", "name": "Photos", "type": "photos"})).unwrap();
    assert!(library.sign_in.is_empty());
    assert!(to_json(&library).get("signIn").is_none());
    library.sign_in = vec![LibrarySignIn {
        plugin: "plugin-id".into(),
        name: "Site".into(),
        since: 5,
    }];
    let json = to_json(&library);
    assert_eq!(
        json["signIn"],
        json!([{"plugin": "plugin-id", "name": "Site", "since": 5}])
    );
    let read: ServerLibraryForRead = serde_json::from_value(json).unwrap();
    assert_eq!(read.sign_in, library.sign_in);
}

#[test]
fn gallery_dl_sites_json() {
    use rs_plugin_common_interfaces::domain::gallery_dl::{
        GalleryDlCapability, GalleryDlLogin, GalleryDlSite,
    };

    let site = GalleryDlSite {
        category: "twitter".into(),
        name: "Twitter".into(),
        domains: vec!["https://x.com/".into(), "https://twitter.com/".into()],
        capabilities: vec![GalleryDlCapability {
            label: "User Profiles".into(),
            example: "https://x.com/USER".into(),
        }],
        login: GalleryDlLogin::Cookies,
        credential_help: Some("https://docs.example/#cookies".into()),
        plugin: Some("plugin-id".into()),
    };
    let json = json!({
        "category": "twitter",
        "name": "Twitter",
        "domains": ["https://x.com/", "https://twitter.com/"],
        "capabilities": [{"label": "User Profiles", "example": "https://x.com/USER"}],
        "login": "cookies",
        "credentialHelp": "https://docs.example/#cookies",
        "plugin": "plugin-id"
    });
    assert_eq!(to_json(&site), json);
    assert_eq!(serde_json::from_value::<GalleryDlSite>(json).unwrap(), site);

    // A site not added, read without signing in: only its names and login.
    let bare: GalleryDlSite =
        serde_json::from_value(json!({"category": "bluesky", "name": "Bluesky"})).unwrap();
    assert_eq!(bare.login, GalleryDlLogin::None);
    assert_eq!(
        to_json(&bare),
        json!({"category": "bluesky", "name": "Bluesky", "login": "none"})
    );

    for (login, text) in [
        (GalleryDlLogin::None, "none"),
        (GalleryDlLogin::Cookies, "cookies"),
        (GalleryDlLogin::Login, "login"),
        (GalleryDlLogin::LoginRequired, "loginRequired"),
        (GalleryDlLogin::ApiKey, "apiKey"),
        (GalleryDlLogin::OAuth, "oauth"),
    ] {
        assert_eq!(to_json(&login), json!(text));
        assert_eq!(
            serde_json::from_value::<GalleryDlLogin>(json!(text)).unwrap(),
            login
        );
    }
}

#[test]
fn media_tagging_keeps_the_server_json() {
    use rs_plugin_common_interfaces::domain::plugin::PluginForUpdate;
    use rs_plugin_common_interfaces::domain::tagging::{
        MediaTaggingCounts, MediaTaggingModelStatus, MediaTaggingProcessResult,
        MediaTaggingProcessStatus, MediaTaggingStatus, TaggingModelState, TaggingPassState,
        TaggingProgressMessage,
    };
    let status = MediaTaggingStatus {
        running: false,
        models: vec![MediaTaggingModelStatus {
            plugin: "p1".into(),
            path: "tagger:wd-v3".into(),
            name: "WD SwinV2 Tagger v3".into(),
            version: "wd-v3/0123456789ab".into(),
            start: Some(1700000000000),
            model: TaggingModelState::Available,
            counts: MediaTaggingCounts {
                total: 10,
                done: 4,
                outdated: 1,
                pending: 3,
                failed: 1,
                skipped: 2,
            },
        }],
    };
    let expected = json!({"running": false, "models": [{"plugin": "p1", "path": "tagger:wd-v3",
        "name": "WD SwinV2 Tagger v3", "version": "wd-v3/0123456789ab", "start": 1700000000000i64,
        "model": "available", "total": 10, "done": 4, "outdated": 1, "pending": 3, "failed": 1,
        "skipped": 2}]});
    assert_eq!(to_json(&status), expected);
    assert_eq!(
        serde_json::from_value::<MediaTaggingStatus>(expected).unwrap(),
        status
    );

    // From a server without `outdated`: none.
    let older = json!({"total": 1, "done": 1, "pending": 0, "failed": 0, "skipped": 0});
    assert_eq!(
        serde_json::from_value::<MediaTaggingCounts>(older)
            .unwrap()
            .outdated,
        0
    );

    let started = json!({"status": "alreadyRunning", "message": "next pass"});
    assert_eq!(
        serde_json::from_value::<MediaTaggingProcessResult>(started)
            .unwrap()
            .status,
        MediaTaggingProcessStatus::AlreadyRunning
    );

    let progress = TaggingProgressMessage {
        library: "lib".into(),
        model: "tagger:ram-plus".into(),
        state: TaggingPassState::Running,
        processed: 3,
        tagged: 2,
        total: 9,
    };
    assert_eq!(
        to_json(&progress),
        json!({"library": "lib", "model": "tagger:ram-plus", "state": "running",
            "processed": 3, "tagged": 2, "total": 9})
    );

    // The option of an assignment: left out when false, read as false when absent.
    let update: PluginForUpdate =
        serde_json::from_value(json!({"addLibraries": ["lib"], "onlyNewMedias": true})).unwrap();
    assert!(update.only_new_medias);
    let update: PluginForUpdate = serde_json::from_value(json!({"addLibraries": ["lib"]})).unwrap();
    assert!(!update.only_new_medias);
    assert!(to_json(&update).get("onlyNewMedias").is_none());
}

#[test]
fn model_tags_keep_the_server_json() {
    use rs_plugin_common_interfaces::domain::tagging::{
        ModelTag, ModelTagCopyItem, ModelTagCounts, ModelTagHolder, ModelTagMove, ModelTagState,
        ModelTagsCopyRequest, ModelTagsCopyResult, ModelTagsPage, ModelTagsQuery,
    };
    let holder = ModelTagHolder {
        id: "t1".into(),
        name: "Dog".into(),
        path: "/pets/".into(),
    };
    let page = ModelTagsPage {
        tags: vec![
            ModelTag {
                id: "wd-v3:444".into(),
                name: Some("dog".into()),
                state: ModelTagState::Merged,
                tag: Some(holder.clone()),
                medias: 12,
                merges: false,
            },
            ModelTag {
                id: "wd-v3:446".into(),
                name: Some("cat".into()),
                state: ModelTagState::Generated,
                tag: Some(ModelTagHolder {
                    id: "t2".into(),
                    name: "cat".into(),
                    path: "/ai/wd-v3/".into(),
                }),
                medias: 3,
                merges: true,
            },
            ModelTag {
                id: "wd-v3:445".into(),
                name: None,
                state: ModelTagState::Absent,
                tag: None,
                medias: 0,
                merges: false,
            },
        ],
        total: 3,
        counts: ModelTagCounts {
            generated: 1,
            validated: 0,
            merged: 1,
            absent: 1,
        },
        list_available: true,
    };
    let expected = json!({"tags": [
            {"id": "wd-v3:444", "name": "dog", "state": "merged",
                "tag": {"id": "t1", "name": "Dog", "path": "/pets/"}, "medias": 12,
                "merges": false},
            {"id": "wd-v3:446", "name": "cat", "state": "generated",
                "tag": {"id": "t2", "name": "cat", "path": "/ai/wd-v3/"}, "medias": 3,
                "merges": true},
            {"id": "wd-v3:445", "state": "absent", "medias": 0, "merges": false}],
        "total": 3,
        "counts": {"generated": 1, "validated": 0, "merged": 1, "absent": 1},
        "listAvailable": true});
    assert_eq!(to_json(&page), expected);
    assert_eq!(
        serde_json::from_value::<ModelTagsPage>(expected).unwrap(),
        page
    );
    // From a server without `merges`: false.
    let row: ModelTag =
        serde_json::from_value(json!({"id": "wd-v3:445", "state": "absent", "medias": 0})).unwrap();
    assert!(!row.merges);
    for (state, text) in [
        (ModelTagState::Generated, "generated"),
        (ModelTagState::Validated, "validated"),
        (ModelTagState::Merged, "merged"),
        (ModelTagState::Absent, "absent"),
    ] {
        assert_eq!(to_json(&state), json!(text));
    }

    // The query: only what is set.
    let query: ModelTagsQuery = serde_json::from_value(json!({"state": "validated"})).unwrap();
    assert_eq!(query.state, Some(ModelTagState::Validated));
    assert!(!query.all);
    assert_eq!(to_json(&query), json!({"state": "validated"}));
    let query = ModelTagsQuery {
        q: Some("dog".into()),
        all: true,
        offset: Some(100),
        limit: Some(50),
        ..Default::default()
    };
    assert_eq!(
        to_json(&query),
        json!({"q": "dog", "all": true, "offset": 100, "limit": 50})
    );

    assert_eq!(
        to_json(&ModelTagMove { tag: "t1".into() }),
        json!({"tag": "t1"})
    );
    let copy: ModelTagsCopyRequest = serde_json::from_value(json!({"from": "p2"})).unwrap();
    assert!(!copy.dry_run);
    assert_eq!(
        to_json(&ModelTagsCopyRequest {
            from: "p2".into(),
            dry_run: true
        }),
        json!({"from": "p2", "dryRun": true})
    );

    let result = ModelTagsCopyResult {
        copied: vec![ModelTagCopyItem {
            tag: holder.clone(),
            source_id: "wd-v1-4-tags:1".into(),
            target_id: Some("wd-v3:444".into()),
            name: Some("dog".into()),
            conflict_with: None,
        }],
        merged: vec![],
        conflicts: vec![ModelTagCopyItem {
            tag: holder.clone(),
            source_id: "wd-v1-4-tags:2".into(),
            target_id: Some("wd-v3:445".into()),
            name: Some("cat".into()),
            conflict_with: Some(ModelTagHolder {
                id: "t2".into(),
                name: "Cat".into(),
                path: "/".into(),
            }),
        }],
        unmatched: vec![ModelTagCopyItem {
            tag: holder,
            source_id: "wd-v1-4-tags:3".into(),
            target_id: None,
            name: None,
            conflict_with: None,
        }],
        source_assigned: true,
        applied: false,
    };
    let expected = json!({
        "copied": [{"tag": {"id": "t1", "name": "Dog", "path": "/pets/"},
            "sourceId": "wd-v1-4-tags:1", "targetId": "wd-v3:444", "name": "dog"}],
        "merged": [],
        "conflicts": [{"tag": {"id": "t1", "name": "Dog", "path": "/pets/"},
            "sourceId": "wd-v1-4-tags:2", "targetId": "wd-v3:445", "name": "cat",
            "conflictWith": {"id": "t2", "name": "Cat", "path": "/"}}],
        "unmatched": [{"tag": {"id": "t1", "name": "Dog", "path": "/pets/"},
            "sourceId": "wd-v1-4-tags:3"}],
        "sourceAssigned": true,
        "applied": false});
    assert_eq!(to_json(&result), expected);
    assert_eq!(
        serde_json::from_value::<ModelTagsCopyResult>(expected).unwrap(),
        result
    );
}

#[test]
fn a_media_tag_names_the_model_of_its_score() {
    use std::str::FromStr;
    // A person's choice: no model, left out of the JSON.
    let tag = MediaItemReference::from_str("t1|100").unwrap();
    assert_eq!(tag.conf, None);
    assert_eq!(tag.model, None);
    assert_eq!(to_json(&tag), json!({"id": "t1"}));
    assert_eq!(
        MediaItemReference::from_str("t1|80").unwrap().conf,
        Some(80)
    );
    assert_eq!(MediaItemReference::from_str("t1").unwrap().conf, None);
    // A model's score, 100 included.
    let tag = MediaItemReference::from_str("t1|100|wd-v3").unwrap();
    assert_eq!(tag.conf, Some(100));
    assert_eq!(tag.model.as_deref(), Some("wd-v3"));
    assert_eq!(
        to_json(&tag),
        json!({"id": "t1", "conf": 100, "model": "wd-v3"})
    );
    assert_eq!(
        MediaItemReference::from_str("t1|87|").unwrap(),
        MediaItemReference {
            id: "t1".into(),
            conf: Some(87),
            model: None
        }
    );
    // From a server without it: none.
    let tag: MediaItemReference = serde_json::from_value(json!({"id": "t1", "conf": 50})).unwrap();
    assert_eq!(tag.model, None);
}
