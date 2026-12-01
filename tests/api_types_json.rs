//! The server API types moved here in 0.46.0 keep the JSON the server always used.

use rs_plugin_common_interfaces::domain::{
    book::{BookQuery, RsBookSort},
    deleted::DeletedQuery,
    embedding::{EmbeddingPassState, EmbeddingProgressMessage},
    episode::EpisodeQuery,
    library::{
        LibraryRole, LibrarySocketMessage, LibraryType, ServerLibrary, ServerLibraryForRead,
    },
    media::{RsSort, RsSortOrder, SqlOrder},
    media_progress::{MediasProgressMessage, RsMediaProgress},
    media_rating::{MediasRatingMessage, RsMediaRating},
    movie::{MovieQuery, RsMovieSort},
    person::{PeopleQuery, PersonType},
    serie::SerieQuery,
    tag::TagQuery,
    ElementAction,
};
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
