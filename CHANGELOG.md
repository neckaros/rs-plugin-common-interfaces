# Changelog

## [0.85.0]

- Add `ServerLibraryForRead::database_restored` (JSON `databaseRestored`): when the library got its database back from a backup. An app that keeps a copy of the library reads it all again. Left out of the JSON when it never did. Kept in `ServerLibrarySettings::database_restored`, which not every user sees, and written by the server only: `ServerLibrarySettingsPatch` reads and drops what a client sends.
- Breaking for struct literals of these types without `..Default::default()`: add `database_restored: None`.

## [0.84.0]

- Add `BackupRestoreRequest` (`source`, `plugin`, `credentials`, `path`, `password`, `copy`), the body of `POST /backups/restore`: restores a server, or adds a library, from the place of a backup and its password.
- Add `RestoreStatus`, with `RestorePhase` and `RestoreFailure`: a restore, an entry of the answer of `GET /backups/restore` and the event `restores`.
- Add `ServerLibraryForRead::to_restore` (JSON `toRestore`): the library comes from a backup and isn't whole yet. Left out of the JSON when false.
- Breaking for struct literals of `ServerLibraryForRead` without `..Default::default()`: add `to_restore: false`.

## [0.83.0]

- Add `BackupForAdd::encrypt` and `BackupForUpdate::encrypt` (JSON `encrypt`): encrypts the backup of a library with a password the server makes. Left out of the JSON when false.
- Add `BackupFile::key` (JSON `key`), the id of the key of a file encrypted in the second version of the format. Left out of the JSON when there is none.
- Add `BackupFileInfos` and `BackupFileKind`, what an encrypted file of a backup says it is before the file itself: a media, the package of a library, the database or the configuration of the server.
- Breaking for struct literals of these types without `..Default::default()`: add `encrypt: false`, or `key: None`.

## [0.82.0]

- Add `ServerLibraryForRead::keyring` (JSON `keyring`), the keys of a library its clients encrypt, which only its passphrase opens, and `LibraryKeyringUpdate` to set it (`PUT /libraries/{id}/keyring`). `ServerLibrary` and `ServerLibraryForAdd` have it too, the last one for the backup of a library. Left out of the JSON when there is none.
- Add `Media::record` and `Media::record_revision` (JSON `record`, `recordRevision`): in a library with a keyring, everything about a media that the server can't read, as one encrypted text, and the revision a change of it is based on. `MediaForUpdate` has both, with `id`, the id a client chooses for a media it sends to such a library. `MediaForAdd` has `record`.
- Add `MediaFileReplacement`, the `info` of `PUT /libraries/{library}/medias/{id}/file`: replaces the file of a media, its thumbnail and its record at once.
- Breaking for struct literals of these types without `..Default::default()`: add `keyring: None`, or `id: None, record: None, record_revision: None`.

## [0.81.0]

- Add `domain::plugin::PagePlugin` (`id`, `name`, `domains`), a plugin of a library that reads the pages of some sites, an entry of the answer of `GET /libraries/{id}/plugins/pages`: an app showing a page of one of them offers to add it with the plugin.

## [0.80.0]

- Add `domain::server_tool`: `ServerTool` (`id`, `version`, `installed`, `updating`, `error`), a program the Redseat server downloads and runs, an entry of the answer of `GET /tools` (admins only) and the answer of `POST /tools/{id}/update`, which updates it in the background; `ServerToolId` (`ffmpeg`, `ytDlp`, `galleryDl`) and `ServerToolError` (`download`, `run`, `install`, `busy`), why an update failed. A value a newer server adds is read as `Unknown`.

## [0.79.1]

- Fix the ratings of movies, series and episodes (`imdbRating`, `traktRating`) written in JSON: rounded to the nearest two decimals instead of cut. 3.6 was written 3.59, and lost another 0.01 each time it was read and written again.

## [0.79.0]

- Add `MediaQuery::excluded_tags` (JSON `excludedTags`): leaves out the medias any of these tags would find in `tags`: with it, or a tag under it, on themselves (at `tags_confidence` at least) or on a person they are linked to. A server without it ignores the field.
- Add `RsSort::Duration` (`duration`): medias ordered by how long they last, those without a duration counting as the shortest. A server without it refuses the query.
- Breaking for an exhaustive `match` on `RsSort`, and for struct literals of `MediaQuery` without `..Default::default()`: add `excluded_tags: vec![]`.

## [0.78.0]

- Add `Person::tags` (JSON `tags`): the ids of the library's tags put on a person, left out of the JSON when there are none, with `PersonForUpdate::add_tags` and `remove_tags` (JSON `addTags`, `removeTags`) to change them and `PersonForAdd::tags` to create a person with some. An id the library lacks is ignored.
- `MediaQuery::tags` also finds the medias linked to a person who has the tag, or a tag under it (the Redseat server reads it so from this version). `MediaQuery::tags_confidence` applies only to the tags on the medias themselves.
- Breaking for struct literals of `Person`, `PersonForAdd` and `PersonForUpdate` without `..Default::default()`: add `tags: None`, or `add_tags: None, remove_tags: None`.

## [0.77.0]

- Add `VideoConvertRequest::min_gain` (JSON `minGain`): the least the converted file must save, in percent of the source's size. A conversion saving less ends `canceled` and keeps only the source (no new media). The converter checks the converted file. Left out of the JSON when not set.
- Add `VideoConvertRequest::denoise` (JSON `denoise`) with `VideoDenoise` (`light`, `medium`, `strong`): noise removed from the picture before encoding, for a smaller file. With a `vmaf`, applied to the conversion only, after the `crf` is found without it. Left out of the JSON when not set.
- Add `ConvertProgress::gain` (JSON `gain`): on the last progress, the percent of the source's size the conversion saved (negative when larger), with `completed`, or with `canceled` when it saved less than `min_gain`. Left out of the JSON when not set.
- Breaking for struct literals of `VideoConvertRequest` and `ConvertProgress` without `..Default::default()`: add `min_gain: None, denoise: None` and `gain: None`.

## [0.76.0]

- Add `ConvertProgress::measuring` (JSON `measuring`): true while the converter measures the quality to keep for a request's `vmaf`, before converting (`status` is then `processing` and `percent` how far the measure is, an estimate that never goes back, starting again from 0 for the conversion once `measuring` is false), so an app shows that step and its progress instead of a wait. Read as false when left out, and left out of the JSON when false. Breaking for a struct literal of `ConvertProgress` without `..Default::default()`: add `measuring: false`.

## [0.75.0]

- Add `VideoConvertRequest::vmaf` (JSON `vmaf`): a target quality, the VMAF score (0 to 100) the converted video must keep against its source (95: no visible difference at a normal viewing distance). The converter picks the highest `crf` that keeps it, measured on samples of the video, and ignores `crf`; one that cannot measure it uses `crf`. Left out of the JSON when not set. Breaking for a struct literal of `VideoConvertRequest` without `..Default::default()`: add `vmaf: None`.

## [0.74.0]

- Add `MediaGeoCell` (`lat`, `long`, the average position of a cell's medias; `count`; `media`, the id of its most recent media, by `created` else `added`), an entry of the answer of `GET /libraries/{id}/medias/geo` on the Redseat server, which groups the medias with a position into the cells of a map grid, and `MediaGeoQuery` (`cell`, the size of a cell in degrees, cells aligned on a world grid from latitude -90 and longitude -180), sent in that query beside the filters of a `MediaQuery`.
- Document `MediaQuery::gps_square`: `[west, south, east, north]`, a west greater than east crossing the 180th meridian (the Redseat server reads it so from this version).

## [0.73.0]

- Add the management of a tagging model's tags in a library (`/libraries/{id}/medias/tagging/models/{plugin}/tags` on the Redseat server). `ModelTag` (`id`, the model's id of the tag; `name`, in the model's tag list; `state`; `tag`, the holding tag as a `ModelTagHolder` with `id`, `name` and `path`; `medias`; `merges`, whether moving the id merges its holding tag into the target, the model's own tag holding only that id without child tags, or moves only the id, read as false when left out) with `ModelTagState` (`generated`, `validated`, `merged`, `absent`), and `ModelTagsPage` (`tags`, `total`, `counts` as `ModelTagCounts`, `listAvailable`), the answer of `GET .../tags` and its query `ModelTagsQuery` (`q`, `state`, `all`, `offset`, `limit`). `ModelTagMove` (`tag`), the body of `PUT .../tags/{model tag id}`, which moves a model's id to a tag (answered with the `ModelTag`). `ModelTagsCopyRequest` (`from`, `dryRun`) and `ModelTagsCopyResult` (`copied`, `merged`, `conflicts`, `unmatched` as `ModelTagCopyItem` with `tag`, `sourceId`, `targetId`, `name` and `conflictWith`; `sourceAssigned`; `applied`), the body and answer of `POST .../tags/copy`, which gives a model the choices people made on the tags of another model, matched by name.
- Add `MediaItemReference::model` (JSON `model`): of a media's tag, the id prefix of the tagging model whose score `conf` is (`wd-v3`, `ram-plus`, the file name of a model installed by hand), set by the Redseat server when it reads a media's tags, so a client shows a model's score (100 included) as one a person can validate and names the model. Left out: a person's choice or a tag found during an import. Never read from a client's write. `MediaItemReference::from_str` reads `id|conf|model`; a confidence of 100 without a model is still a person's (no `conf`). `MediaItemReference` now derives `Default`. Breaking for a struct literal of `MediaItemReference`: add `model: None` (or `..Default::default()`).

## [0.72.0]

- Add `MediaTaggingCounts::outdated` (JSON `outdated`, beside the other counts of a `MediaTaggingModelStatus`): of the medias a model tagged (`done`, now in any of its versions), those tagged by an older version of the model (not those recorded as tagged before the server tracked versions: they stay as they are). The server tags them again only when asked (`POST /libraries/{id}/medias/tagging/models/{plugin}/retag`). Read as 0 from a server without it. Breaking for a struct literal of `MediaTaggingCounts` without `..Default::default()`.

## [0.71.0]

- Add `Plugin::domains` (JSON `domains`): the sites a plugin reads (its `PluginInformation::domains`), as the Redseat server reports its plugins. A session stored for one of them signs the plugin in, so an app can offer to sign in on the site itself instead of asking for a credential. Left out of the JSON when empty. Breaking for a struct literal of `Plugin` without `..Default::default()`.
- Add `PluginSignIn` (`none`, `optional`, `required`) with `PluginInformation::sign_in` and `Plugin::sign_in` (JSON `signIn`): how much a plugin's site wants the user signed in, through a session stored for one of its domains, so an app shows Sign in by default when it is required (as gallery-dl sites tell their `login`). `none` by default and then left out of the JSON: a plugin may declare domains only for the sessions of anti-bot checks. Breaking for a struct literal of `PluginInformation`: add `sign_in: PluginSignIn::None` (or its need).

## [0.70.0]

- Add `RsHttpResponse::error` (JSON `error`) and `RsHttpResponse::failed`: why an `rs_http_request` call got no answer (status 0): an invalid request, a network failure, a timeout, too many redirects, a body over the server's limit. The server answers these instead of failing the plugin's whole call, so a plugin handles them as a failed request of its own. Left out of the JSON when not set. Breaking for a struct literal of `RsHttpResponse` without `..Default::default()`.

## [0.69.0]

- Add `PluginInformation::domains` (JSON `domains`): the sites a plugin reads, each a domain covering its subdomains. For these only, the Redseat server adds the session a person stored for the site (its cookies and the exact user agent of the browser that passed its check) to the plugin's calls through the `rs_http_request` host function. The plugin never sees the session. Left out of the JSON when empty. Breaking for a struct literal of `PluginInformation`: add `domains: vec![]` (or the sites).
- Add `http`: `RsHttpRequest` (`method`, `url`, `headers` as name and value pairs, a name given several times sending each value, `body` in standard base64, `noRedirect`) with `get`, `new`, `header` and `body` builders, and `RsHttpResponse` (`status`, `url` once redirects were followed, `headers` in order with every `Set-Cookie`, `body` in standard base64) with `header`, `headers_named`, `bytes`, `text`, `json` and `is_success`: the input and output of the `rs_http_request` host function, an HTTP call the server makes for a plugin, cookies kept across its redirects.

## [0.68.0]

- Add `blocker`: what the Redseat server needs a person for before some of its work can go on, and the sessions that solve an anti-bot check. `Blocker` (`id`, `need`, `opened`, `waiting`), `BlockerNeed` (tagged by `type`: `verify` with the `domain` whose check to pass and the `url` to open; `signIn` with the `plugin`, the refused `credential` when it has one and the site's `reason`), `BlockedWork` (`kind`, `library`, `name`) with `BlockedWorkKind` (`download`, `queueImport`, `autoImport`, `followCheck`, `personSearch`), and `BlockersMessage` with `BlockerWithAction`, the payload of the `blockers` event. `SiteSession` (`domain`, `userAgent`, `cookies`, `stored`): the cookies a browser got by passing a site's check and its exact user agent, kept by the server per domain (and its subdomains); `stored` is set by the server.

## [0.67.0]

- Add `tagging`: the background tagging of a library's medias by its image classification models on the Redseat server. `MediaTaggingStatus` (`GET /libraries/{id}/medias/tagging/status`: `running` and, per model assigned, `MediaTaggingModelStatus`: `plugin`, `path`, `name`, `version`, `start`, `model` as `TaggingModelState` and the `MediaTaggingCounts` `total`, `done`, `pending`, `failed`, `skipped`), `MediaTaggingProcessResult` and `MediaTaggingProcessStatus` (the answer of `POST .../tagging/process`), and `TaggingProgressMessage` with `TaggingPassState`, the payload of the `tagging_progress` event.
- Add `PluginForUpdate::only_new_medias` (JSON `onlyNewMedias`): the libraries an update assigns an image classification model to get only their new medias tagged, not those they hold. Left out of the JSON when false. Breaking for a struct literal of `PluginForUpdate` without `..Default::default()`.
- Add `LibraryProcessing::tagging` (JSON `tagging`): the status of each model assigned to the library, in the library stats. Left out of the JSON when empty. Breaking for a struct literal of `LibraryProcessing`.

## [0.66.0]

- Add `RsLink::user_name` (JSON `user_name`): the name the account that posted a media shows, next to its id `user`, when it is known. The Redseat server keeps it in a media's origin, so a client can offer to make a person of the account later. Left out of the JSON when not set. Breaking for a struct literal of `RsLink` without `..Default::default()`.

## [0.65.0]

- Add `RsGroupDownload::in_library` (JSON `inLibrary`): of the medias of a person found online, the library already has this one, so a client shows it as added. Set by the Redseat server in its answer, never by a plugin. Left out of the JSON when false. Breaking for a struct literal of `RsGroupDownload` without `..Default::default()`.
- Add `RsRequest::file_count` (JSON `fileCount`): how many files a request has, when its source knows it without listing them in `files` (a post of several photos). Left out of the JSON when not set. Breaking for a struct literal of `RsRequest` without `..Default::default()`.

## [0.64.0]

- Add `SseLookupSearchEvent::checked` (JSON `checked`, ms): when the source was read, from a server that keeps a source's results for a while (the medias of a person found online); `refresh=true` in the query reads it again. Left out of the JSON when not set. Breaking for a struct literal of `SseLookupSearchEvent`.
- Add `RsRequest::saved_picture` (JSON `savedPicture`): of a thumbnail, the id of the small copy of it the Redseat server keeps. A client then shows the thumbnail through the server, sending it as it is, so it still shows once its link has expired. Left out of the JSON when not set. Breaking for a struct literal of `RsRequest` without `..Default::default()`.

## [0.63.0]

- Add `RsRequest::manifest` (JSON `manifest`), `RsRequestManifest` and `RsManifestKind` (`dash`, `hls`): a video the Redseat server reads from a streaming manifest with yt-dlp instead of opening the request's `url`, with the request's headers and cookies. `data` holds the manifest itself (the `url` is then only a name, never opened, and the manifest's links must be absolute `http(s)`); without it the `url` is the manifest's link. `fallback`, a plain file link read instead when reading the manifest fails (`RsRequest::manifest_fallback`). Left out of the JSON when not set. Breaking for a struct literal of `RsRequest` without `..Default::default()`.

## [0.62.0]

- Add `gallery_dl`: `GalleryDlSite`, a site gallery-dl can read, an entry of the Redseat server's list of gallery-dl sites (`GET /plugins/gallerydl/sites`): its `category` (gallery-dl's name for it, the plugin path `gallery-dl:{category}` once added), `name`, `domains` (its root URLs), `capabilities` (`GalleryDlCapability`, a kind of page with an example URL), `login` (`GalleryDlLogin`: `none`, `cookies`, `login`, `loginRequired`, `apiKey`, `oauth`), `credentialHelp` and `plugin` (the id of the plugin made when an admin added the site). Left out of the JSON when empty: `domains`, `capabilities`, `credentialHelp`, `plugin`.

## [0.61.0]

- Add `Credential::refused` (ms since epoch) and `refused_reason` (JSON `refused`, `refusedReason`): a plugin refused the credential (it answered 401), so the Redseat server sends it to no plugin until it is changed. Left out of the JSON when not refused.
- Add `ServerLibraryForRead::sign_in` (JSON `signIn`), `LibrarySignIn` (`plugin`, `name`, `since`): the plugins of a library whose credential was refused, for a library user who can't read credentials. Left out when empty.
- Add `CredentialType::Cookies { url }`: the cookies of a browser signed in to the site (`url`, its sign-in page), held by the credential's `password` as Netscape cookies.txt text, with the browser's user agent in `settings.userAgent`. Breaking for an exhaustive `match` on `CredentialType`.
- Add `PluginInformation::credential_help` and `Plugin::credential_help` (JSON `credentialHelp`): what the user does to connect the plugin's credential.

## [0.59.0]

- `RsRequestStatus` has one meaning per status, what reading the request takes next: `unprocessed` (the server's request plugins, then its fallback), `needFileSelection`, `requireAdd`, `requireUser` (new), `finalPrivate`, `finalPublic`. Breaking: `processed`, `intermediate` and `needParsing` are removed and no longer read; a page link handed to another plugin is `unprocessed`, and the server runs its plugins again while a plugin changes the link.
- Add `RsRequest::require_user` (JSON `requireUser`), with `requireUser`: `RsRequireUser`, the action a person must take (`RsUserAction`: `verify`, an anti-bot check on a domain, the request is processed again once solved; `browser`, only the user's browser can get the file, the request stops there) and the URL to open.
- Add `MediaReadiness` (`domain::request_processing`): whether a media can be read now, `ready`, `requireAdd` or `requireUser` (with the request), or `preparing` (with its `RsRequestProcessing`); the answer of the Redseat server's `GET /libraries/{id}/medias/{media}/readiness` and the body of the 409 a read of a media that isn't ready answers.
- `RsRequest::permanent` means only "the link stays valid and can be stored", checked only when the server stores a link (a virtual library).

## [0.58.0]

- Thumbnails are requests, so one that loads only with headers (a referer, cookies) can say so: `RsRequest::thumbnail_url` (a string) becomes `thumbnail` (`Option<Box<RsRequest>>`, JSON `thumbnail`), `RsGroupDownload::group_thumbnail_url` becomes `group_thumbnail` (JSON `groupThumbnail`), and `PersonQueued::thumbnail` becomes an `RsRequest`. A client loads a thumbnail's `url` directly, unless it needs headers (`RsRequest::needs_headers`), which a client can't send: then it shows it through the Redseat server (`GET /libraries/{id}/plugins/requests/thumbnail?request={JSON}`).
- Add `RsRequest::from_url`, a plain request (a plain thumbnail), and `RsRequest::needs_headers`.
- Breaking: the JSON of the thumbnails changes (`thumbnailUrl` and `groupThumbnailUrl` are no longer read or written), so plugins, servers and clients move to this version together.

## [0.57.0]

- Add `PersonFollowMode` to `PersonFollow` and `PersonFollowForAdd`: `queue` ("Follow": what a check finds waits in the library's import queue) or `import` ("Auto import", what a follow made before the modes does). Following again on the same plugin keeps the follow, in the mode asked.
- Add the people import queue: `PersonQueued` with `PersonQueuedContent` (a post's requests, or a book, movie or show found by a metadata source), `PersonQueueIds` (`POST /libraries/{id}/people/queue/import` and `/dismiss`) and the `person_queue` event, `PersonQueueMessage` with `PersonQueuedWithAction`.

## [0.56.0]

- Add `person_follow`: `PersonFollow`, a person followed on a lookup plugin (the Redseat server checks it once a day and adds what is new, tagged with the person), `PersonFollowForAdd` (`POST /libraries/{id}/people/{person}/follows`) and the `person_follows` event, `PersonFollowsMessage` with `PersonFollowWithAction` (the medias a check added).

## [0.52.0]

- Add `BackupForAdd` (`POST /backups`) and `BackupForUpdate` (`PATCH /backups/{id}`) in `domain::backup`, the bodies of the Redseat server's backup calls, moved from the server so the Rust client `redseat-api` can make them. The JSON the server reads is unchanged; both now leave out of the JSON what they do not set, and `BackupForUpdate::schedule` tells an absent schedule (kept) from `null` (turned off). Checked by `tests/api_types_json.rs`.

## [0.51.0]

- Add `BookType` (`domain::book`): what a book is, `book`, `light_novel`, `comic`, `manga`, `manhwa`, `manhua`, `doujinshi`, or `Custom(String)` for any other value. Its JSON is a string, snake_case, read whatever its case (`"Manga"` is `manga`), as `SerieType`'s.
- `Book::kind` and `BookForUpdate::kind` (JSON `type`) are now `Option<BookType>`. The JSON is unchanged: a stored `"book"` still reads, and any other string is kept. A changed field type, so the minor version changes.

## [0.50.0]

- Add `MediaEmbedding` (`embedding`): a media's search vector, `embedder` and `values` (the first `searchDimension` int8 values, in JSON their bytes in standard base64).
- Add `embedding` to `Media`: its vector, only when the request asks for it. Left out of the JSON when not set. A new field of `Media`, so the minor version changes.
- Add `embedding` to `MediaQuery`: `embedding=true` on the Redseat server's media listing adds the vectors.

## [0.49.2]

- Add the bodies and answers of the Redseat server's library settings calls, moved from the server so the Rust client `redseat-api` can make them:
  - `ServerLibraryForAdd` (`POST /libraries`) and `ServerLibraryForUpdate` (`PATCH /libraries/{id}`; a `password` key is still refused, the password changes through the encryption call). `ServerLibraryForUpdate` now leaves out of the JSON what it does not change.
  - `LibraryEncryptionRequest` and `LibraryEncryptionStatus` (`/libraries/{id}/encryption`).
  - In `embedding`: `MediaEmbeddingStatus` with `MediaEmbeddingCounts` and `EmbeddingModelState` (`.../medias/embeddings/status`, pause, resume), and `MediaEmbeddingProcessResult` (`.../embeddings/process`).
  - A new `library_stats` module: `LibraryStats` and its parts (`GET /libraries/{id}/stats`).
- JSON is unchanged, checked by `tests/api_types_json.rs`.

## [0.49.1]

- Add `VideoConvertPlugin` (`video`), a library's video converter plugin as `GET /libraries/{id}/plugins/videoconvert` lists it (`id`, `name`, `credential`, `capabilities`), moved from the Redseat server so the Rust client `redseat-api` can offer the converters. JSON is unchanged, checked by `tests/api_types_json.rs`.
- Add `remaining` to `RsVideoTranscodeJobStatus`: the seconds left until a converter plugin's job ends, when its service can tell (left out of the JSON when unknown). `progress` is documented as the whole job's, from 0 to 1.

## [0.49.0]

- Add the bodies of the Redseat server's face assignment calls, so the Rust client `redseat-api` can make them: `FaceAssign` (`POST .../people/faces/assign`: `faceIds`, `personId`) and `FaceUnassign` (`POST .../people/faces/unassign`: `faceIds`), in `domain::media` next to `FaceEmbedding`.
- Add `DetectedFaceResult` (`faceId`, `confidence`, `bbox`), the answer of `POST .../medias/{id}/faces` (the media's faces detected again).
- JSON is unchanged: the types give the JSON of the server's private structs, checked by `tests/api_types_json.rs`.
- Add `removeMovie` and `removeBook` to `MediaForUpdate`: they take the media from that movie or book, if it is its one (`movie` and `book` win). Left out of the JSON when not set. `MediaForUpdate::merge_from` keeps them: a patch's movie, set or removed, replaces the one before (the same for the book).

## [0.48.0]

- Add the payloads of the Redseat server's search streams (the `results` events of the `.../searchstream` routes) to `lookup`, so the Rust client `redseat-api` can read them: `SearchResultGroup` (the metadata one source found: movies, series, books, people) and `SseLookupSearchEvent` with `SseLookupSearchResult` (the files one source found for a movie, an episode or a book).
- The server's own structs borrow their data; these are owned, so they also deserialize. `SseLookupSearchEvent::new` builds an event from a source's downloads, repeating their requests in `results` as the server does.
- JSON is unchanged: the types give the JSON of the server's structs, checked by `tests/api_types_json.rs`.

## [0.47.0]

- Add the types of calls the Redseat apps make, moved from the Redseat server so the Rust client `redseat-api` can make them: `TagForAdd` (create a tag), `PersonForAdd` and `PersonForUpdate` (create and change a person), `SerieForUpdate` (change a series), `ChannelQuery` (the filter of a channel list), and in the new `domain::image` module `ImageSize` and `ImageRequestOptions` (the query of an image request).
- `ChannelQuery` now also serializes, and the fields of `ImageRequestOptions` are public: clients build them.
- JSON is unchanged: the types keep the server's serialization, checked by `tests/api_types_json.rs`.

## [0.46.0]

- Add the list queries of the Redseat server, moved from the server so the Rust client `redseat-api` can sync a library with `after`: `TagQuery`, `PeopleQuery`, `SerieQuery`, `MovieQuery` (with `RsMovieSort`), `EpisodeQuery`, `BookQuery` (with `RsBookSort`) and `DeletedQuery`. `after` keeps only items modified strictly after it, in unix milliseconds.
- Add `ServerLibraryForRead`, the library as a user sees it (`GET /libraries`), with `ServerLibraryForRead::with_roles` and `is_crypted`, and `LibrarySocketMessage`, the payload of the `library` event.
- Add the payloads of the `media_progress`, `media_rating` and `embedding_progress` events: `MediasProgressMessage`, `MediasRatingMessage`, and `EmbeddingProgressMessage` with `EmbeddingPassState` in the new `domain::embedding` module.
- JSON is unchanged: the types keep the server's serialization, checked by `tests/api_types_json.rs`.

## [0.45.0]

- Add the Redseat server's API types, moved from the server so the server and the Rust client `redseat-api` share them. In `domain`: `library` (`ServerLibrary`, `LibraryType`, `LibraryRole`, `ServerLibrarySettings`, `ServerLibrarySettingsPatch`...), `channel`, `plugin`, `credential`, `deleted`, `watched`, `view_progress`, `media_progress`, `media_rating`, `progress`, `request_processing`, `plugin_convert_queue`, plus `Backup` types in `backup`, `MediaForAdd`, `MediaQuery`, `RsSort`, `SqlOrder` in `media` and `MovieForUpdate` in `movie`.
- Add the server event types (`ElementAction`, `*WithAction`, `*Message`) and `merge_refresh_ids`.
- With the `rusqlite` feature: database conversions for `LibraryRole`, `LibraryType`, `ServerLibrarySettings`, `LibraryLimits`, `PluginSettings` and `MediaQuery`.
- JSON is unchanged: the types keep the server's serialization.

## [0.44.0]

- Add `Episode.progress_modified` (`progressModified`), like `Movie`: when the requesting user's `progress` last changed, in unix milliseconds. Omitted from JSON when `None`.

## [0.43.0]

- Add `Movie.progress_modified` (`progressModified`): when the requesting user's `progress` last changed, in unix milliseconds. Omitted from JSON when `None`.

## [0.42.0]

- Add `Serie.lang` (original language, ISO 639-1), `Serie.original` (original title) and `Serie.overview` (synopsis), like `Movie`. They are omitted from JSON when `None`.

## [0.40.0]

- Represent plugin credits and title snapshots as `Relations.peopleDetails: Vec<PersonWithRoles>`, with optional inline `roles`, `characters`, integer `rank`, and stored relationship confidence (`conf`). Lower ranks come first; zero is valid.
- Remove `peopleRoles`, `peopleCharacters`, and `peopleRanks` maps and their compatibility helper. Credit producers and consumers must adopt the new format together.

## [0.38.0]

- Replace `Person.kind: Option<String>` with `Option<PersonType>` (Rust API breaking change).
- Add canonical person types and a lossless custom string fallback; JSON `type` and SQLite values remain strings.
- Plugins are responsible for mapping provider labels to canonical types.

## [0.36.0] - 2026-04-29

- Documented `RsVideoCapabilities.maxConcurrentJobs` host-side concurrency semantics.
- `null`/missing uses the host default, `0` means unlimited, and positive values are strict per-plugin limits.

## [0.22.0] - 2026-02-13

- Extended `RsIds` with optional books/manga fields:
  - `isbn13: Option<String>`
  - `openlibrary_edition_id: Option<String>`
  - `openlibrary_work_id: Option<String>`
  - `google_books_volume_id: Option<String>`
  - `anilist_manga_id: Option<u64>`
  - `mangadex_manga_uuid: Option<String>`
  - `myanimelist_manga_id: Option<u64>`
  - `volume: Option<f64>`
  - `chapter: Option<f64>`
  - `asin: Option<String>`
- Added canonical short output prefixes for new IDs:
  - `isbn13`
  - `oleid`
  - `olwid`
  - `gbvid`
  - `anilist`
  - `mangadex`
  - `mal`
  - `asin`
- Added accepted aliases in parsing:
  - `openlibrary_edition_id` -> `oleid`
  - `openlibrary_work_id` -> `olwid`
  - `google_books_volume_id` -> `gbvid`
  - `anilist_manga_id` -> `anilist`
  - `mangadex_manga_uuid` -> `mangadex`
  - `myanimelist_manga_id` -> `mal`
- Parsing is now case-insensitive for ID sources.
- `anilist` and `mal` values are validated as `u64`.
- Added pipe-suffix chapter/volume parsing for manga providers:
  - `anilist:<id>|volume:<v>|chapter:<c>`
  - `mal:<id>|volume:<v>|chapter:<c>`
  - `mangadex:<id>|volume:<v>|chapter:<c>`
- Added detailed output helpers while keeping existing base `as_*` methods unchanged:
  - `as_anilist_manga_id_with_details()`
  - `as_myanimelist_manga_id_with_details()`
  - `as_mangadex_manga_uuid_with_details()`
- Updated best-external selection fallback order to include the new book/manga IDs after `trakt`, `imdb`, `tmdb`, `tvdb`.
- Fixed `as_id()` `tvdb` formatting to emit `tvdb:<id>` instead of `tmdb:<id>`.
