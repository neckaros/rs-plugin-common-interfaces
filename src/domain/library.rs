use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumString};

use super::ElementAction;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ServerLibrary {
    pub id: String,
    pub name: String,
    pub source: String,
    pub root: Option<String>,
    #[serde(rename = "type")]
    pub kind: LibraryType,
    pub crypt: Option<bool>,
    pub settings: ServerLibrarySettings,
    pub credentials: Option<String>,
    pub plugin: Option<String>,
    pub password: Option<String>,
    /// As [`ServerLibraryForRead::keyring`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyring: Option<String>,

    #[serde(default)]
    pub hidden: bool,
}

impl ServerLibrary {
    pub fn is_virtual(&self) -> bool {
        self.source == "virtual"
    }
}

/// Space of the storage holding a library, in bytes. A provider gives what it knows:
/// one without a quota leaves out `free` and `total`.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStorage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// Libraries with the same value share this storage: count its space once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, EnumString, Default)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum LibraryRole {
    Admin,
    Read,
    Write,
    #[default]
    None,
}

impl From<u8> for &LibraryRole {
    fn from(level: u8) -> Self {
        if level < 9 {
            &LibraryRole::None
        } else if level < 20 {
            &LibraryRole::Read
        } else if level < 30 {
            &LibraryRole::Write
        } else if level == 254 {
            &LibraryRole::Admin
        } else {
            &LibraryRole::None
        }
    }
}

impl From<&LibraryRole> for u8 {
    fn from(role: &LibraryRole) -> Self {
        match role {
            LibraryRole::Admin => 254,
            LibraryRole::Write => 20,
            LibraryRole::Read => 10,
            LibraryRole::None => 0,
        }
    }
}

impl PartialOrd for LibraryRole {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let a = u8::from(self);
        let b = u8::from(other);
        Some(a.cmp(&b))
    }
}

impl core::fmt::Display for LibraryRole {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self {
            LibraryRole::Admin => write!(f, "admin"),
            LibraryRole::Read => write!(f, "read"),
            LibraryRole::Write => write!(f, "write"),
            LibraryRole::None => write!(f, "none"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct LibraryLimits {
    #[serde(default)]
    pub tags: bool,
    #[serde(default)]
    pub people: bool,
    #[serde(default)]
    pub albums: bool,
    #[serde(default)]
    pub delay: Option<i64>,
    #[serde(default)]
    pub user_id: Option<String>,
}

impl LibraryLimits {
    pub fn init_with_user(user_id: Option<String>) -> Self {
        LibraryLimits {
            user_id,
            ..Default::default()
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default, EnumString, Display)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum LibraryType {
    Photos,
    Shows,
    Movies,
    Iptv,
    Books,
    #[default]
    Other,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserMapping {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ServerLibrarySettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_threshold: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_groups: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preduction_model: Option<String>,
    /// Compute media embeddings in the background (semantic search). Off when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeddings: Option<bool>,
    /// Background embedding is suspended until it is resumed. Stored here so a
    /// pause survives a restart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeddings_paused: Option<bool>,
    /// [`ServerLibraryForRead::database_restored`]. Written by the server only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub database_restored: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_progress: Option<Vec<UserMapping>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_path: Option<String>,

    // IPTV settings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epg_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_streams: Option<u32>,
}

impl ServerLibrarySettings {
    /// Applies a change: the settings the patch does not name are kept.
    pub fn apply(&mut self, patch: ServerLibrarySettingsPatch) {
        patch_setting(&mut self.face_threshold, patch.face_threshold);
        patch_setting(&mut self.ignore_groups, patch.ignore_groups);
        patch_setting(&mut self.preduction_model, patch.preduction_model);
        patch_setting(&mut self.embeddings, patch.embeddings);
        patch_setting(&mut self.embeddings_paused, patch.embeddings_paused);
        patch_setting(&mut self.database_restored, patch.database_restored);
        patch_setting(&mut self.map_progress, patch.map_progress);
        patch_setting(&mut self.data_path, patch.data_path);
        patch_setting(&mut self.epg_url, patch.epg_url);
        patch_setting(&mut self.max_streams, patch.max_streams);
    }
}

fn patch_setting<T>(setting: &mut Option<T>, change: Option<Option<T>>) {
    if let Some(value) = change {
        *setting = value;
    }
}

/// Change to the settings of a library, read as a JSON Merge Patch (RFC 7396): a
/// setting that is absent is kept, `null` clears it and a value replaces it.
/// An unknown setting is refused instead of being dropped silently.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ServerLibrarySettingsPatch {
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub face_threshold: Option<Option<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub ignore_groups: Option<Option<bool>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub preduction_model: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub embeddings: Option<Option<bool>>,
    /// Owned by the server: only the pause and resume endpoints change it. What a
    /// client sends is read and dropped, so it can send back the settings it got.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "double_option::serialize",
        deserialize_with = "ignore_server_owned_setting"
    )]
    pub embeddings_paused: Option<Option<bool>>,
    /// Owned by the server, as [`Self::embeddings_paused`].
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "double_option::serialize",
        deserialize_with = "ignore_server_owned_setting"
    )]
    pub database_restored: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub map_progress: Option<Option<Vec<UserMapping>>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub data_path: Option<Option<String>>,

    // IPTV settings
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub epg_url: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "double_option")]
    pub max_streams: Option<Option<u32>>,
}

impl ServerLibrarySettingsPatch {
    /// Refuses values the server cannot work with. Only what the patch sets is
    /// checked, so a library keeps accepting changes whatever it has stored.
    pub fn validate(&self) -> Result<(), String> {
        // Faces match when their cosine similarity reaches the threshold: at 0 or
        // below every face is the same person, above 1 none ever match.
        if let Some(Some(threshold)) = self.face_threshold {
            if !(threshold > 0.0 && threshold <= 1.0) {
                return Err(format!(
                    "faceThreshold must be above 0 and at most 1, got {threshold}"
                ));
            }
        }
        // No stream could ever start with zero slots.
        if self.max_streams == Some(Some(0)) {
            return Err("maxStreams must be at least 1".to_string());
        }
        Ok(())
    }
}

fn ignore_server_owned_setting<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde::de::IgnoredAny::deserialize(deserializer)?;
    Ok(None)
}

/// Tells a missing field (`None`, with `#[serde(default)]`) from an explicit
/// `null` (`Some(None)`) and a value (`Some(Some(value))`).
/// A JSON Merge Patch field: absent keeps the value (`None`), `null` clears it
/// (`Some(None)`), a value replaces it.
pub(crate) mod double_option {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S, T>(value: &Option<Option<T>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        T: Serialize,
    {
        match value {
            None => serializer.serialize_unit(),
            Some(None) => serializer.serialize_none(),
            Some(Some(value)) => serializer.serialize_some(value),
        }
    }

    pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de>,
    {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}

/// A library to create (`POST /libraries`).
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ServerLibraryForAdd {
    pub name: String,
    /// `PathProvider` (a folder on the server), `VirtualProvider` (media stay at their
    /// source URL) or `PluginProvider`. An IPTV library is always virtual.
    pub source: String,
    /// The folder, or the playlist URL of an IPTV library.
    pub root: Option<String>,
    pub settings: ServerLibrarySettings,
    #[serde(rename = "type")]
    pub kind: LibraryType,
    pub crypt: Option<bool>,
    pub credentials: Option<String>,
    pub plugin: Option<String>,
    /// Protects the files the server stores for the library.
    pub password: Option<String>,
    /// Only in the backup of a library that has one ([`ServerLibraryForRead::keyring`]),
    /// for its restoration. Refused in a new library: its keyring names it, so it is set
    /// once the library has its id ([`LibraryKeyringUpdate`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyring: Option<String>,
}

/// A change to a library (`PATCH /libraries/{id}`): what is left out is kept.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ServerLibraryForUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    /// Merged into the stored settings: the settings it does not name are kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<ServerLibrarySettingsPatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credentials: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// Never sent: a `password` key is refused, the password changes through the
    /// library's encryption (`LibraryEncryptionRequest`).
    #[serde(default, skip_serializing, deserialize_with = "refuse_password_update")]
    pub password: Option<()>,
}

fn refuse_password_update<'de, D>(deserializer: D) -> Result<Option<()>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde::de::IgnoredAny::deserialize(deserializer)?;
    Err(<D::Error as serde::de::Error>::custom(
        "password changes must use the library encryption endpoint",
    ))
}

/// Sets or changes the password of a library (`PUT /libraries/{id}/encryption`).
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEncryptionRequest {
    pub password: String,
}

/// Sets the keyring of a library its clients encrypt (`PUT /libraries/{id}/keyring`, by an
/// admin of the library): the first one, or one that follows the one the server has (its
/// revision plus one). Answers the library. `409` when another device changed it first:
/// read the library again, and make the change on its new keyring.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryKeyringUpdate {
    /// As [`ServerLibraryForRead::keyring`].
    pub keyring: String,
}

/// Where the password protection of a library stands (`/libraries/{id}/encryption`).
/// Setting, changing or removing the password re-encrypts the stored files in the
/// background: the library's files cannot be read or written meanwhile.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEncryptionStatus {
    /// `idle` (never changed), `running`, `completed`, or `failed` (the server tries
    /// again by itself).
    pub phase: String,
    pub processed_items: u64,
    pub total_items: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    pub password_protected: bool,
    /// While the files are re-encrypted: whether the library will have a password.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_password_protected: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LibraryMessage {
    pub action: ElementAction,
    pub library: ServerLibrary,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStatusMessage {
    pub message: String,
    pub library: String,
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use serde_json::{json, Value};

    use super::{
        LibraryRole, LibraryType, ServerLibrary, ServerLibraryForRead, ServerLibrarySettings,
        ServerLibrarySettingsPatch, UserMapping,
    };

    fn patch(value: Value) -> ServerLibrarySettingsPatch {
        serde_json::from_value(value).unwrap()
    }

    /// Every setting filled in. A new setting has to be added here, which makes
    /// `every_setting_can_be_patched` check that the patch knows it too.
    fn full_settings() -> ServerLibrarySettings {
        ServerLibrarySettings {
            face_threshold: Some(0.5),
            ignore_groups: Some(true),
            preduction_model: Some("model".to_string()),
            embeddings: Some(true),
            embeddings_paused: Some(true),
            database_restored: Some(1),
            map_progress: Some(vec![UserMapping {
                from: "user-a".to_string(),
                to: "user-b".to_string(),
            }]),
            data_path: Some("/data".to_string()),
            epg_url: Some("http://epg".to_string()),
            max_streams: Some(2),
        }
    }

    #[test]
    fn settings_patch_keeps_what_it_does_not_name() {
        let mut settings = full_settings();
        settings.apply(patch(json!({ "maxStreams": 4, "epgUrl": null })));

        let mut expected = serde_json::to_value(full_settings()).unwrap();
        expected["maxStreams"] = json!(4);
        expected.as_object_mut().unwrap().remove("epgUrl");
        assert_eq!(serde_json::to_value(&settings).unwrap(), expected);

        settings.apply(patch(json!({})));
        assert_eq!(serde_json::to_value(&settings).unwrap(), expected);
    }

    #[test]
    fn every_setting_can_be_patched() {
        // A client may send back the settings it read: all of them are accepted,
        // and all but those the server owns are applied.
        let full = serde_json::to_value(full_settings()).unwrap();
        let mut settings = ServerLibrarySettings::default();
        settings.apply(patch(full.clone()));
        let mut expected = full.clone();
        for owned in ["embeddingsPaused", "databaseRestored"] {
            expected.as_object_mut().unwrap().remove(owned);
        }
        assert_eq!(serde_json::to_value(&settings).unwrap(), expected);

        let mut cleared = full.clone();
        for value in cleared.as_object_mut().unwrap().values_mut() {
            *value = Value::Null;
        }
        let mut settings = full_settings();
        settings.apply(patch(cleared));
        assert_eq!(
            serde_json::to_value(&settings).unwrap(),
            json!({ "embeddingsPaused": true, "databaseRestored": 1 })
        );
    }

    #[test]
    fn settings_patch_serializes_null_and_values_and_skips_missing() {
        let patch = ServerLibrarySettingsPatch {
            max_streams: Some(Some(3)),
            epg_url: Some(None),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({ "maxStreams": 3, "epgUrl": null })
        );
    }

    #[test]
    fn settings_patch_refuses_unknown_settings() {
        for value in [
            json!({ "faceTreshold": 0.5 }),
            json!({ "faceTreshold": null }),
        ] {
            let error = serde_json::from_value::<ServerLibrarySettingsPatch>(value).unwrap_err();
            assert!(error.to_string().contains("faceTreshold"), "{error}");
        }
        assert!(serde_json::from_value::<ServerLibrarySettingsPatch>(
            json!({ "maxStreams": "two" })
        )
        .is_err());
    }

    #[test]
    fn settings_patch_from_a_client_cannot_change_the_pause() {
        for sent in [json!(true), json!(false), Value::Null] {
            let from_client = patch(json!({ "embeddingsPaused": sent }));
            assert_eq!(from_client.embeddings_paused, None);
        }

        // The server sets it and clears it through the same patch.
        let mut settings = ServerLibrarySettings::default();
        settings.apply(ServerLibrarySettingsPatch {
            embeddings_paused: Some(Some(true)),
            ..Default::default()
        });
        assert_eq!(settings.embeddings_paused, Some(true));
        settings.apply(ServerLibrarySettingsPatch {
            embeddings_paused: Some(None),
            ..Default::default()
        });
        assert_eq!(settings.embeddings_paused, None);
    }

    #[test]
    fn settings_patch_from_a_client_cannot_change_when_the_database_was_restored() {
        for sent in [json!(5), Value::Null] {
            let from_client = patch(json!({ "databaseRestored": sent }));
            assert_eq!(from_client.database_restored, None);
        }
        let mut settings = ServerLibrarySettings::default();
        settings.apply(ServerLibrarySettingsPatch {
            database_restored: Some(Some(5)),
            ..Default::default()
        });
        assert_eq!(
            serde_json::to_value(&settings).unwrap(),
            json!({ "databaseRestored": 5 })
        );
    }

    #[test]
    fn settings_patch_checks_only_the_values_it_sets() {
        for refused in [
            json!({ "faceThreshold": 0 }),
            json!({ "faceThreshold": -0.2 }),
            json!({ "faceThreshold": 1.5 }),
            json!({ "maxStreams": 0 }),
        ] {
            assert!(patch(refused.clone()).validate().is_err(), "{refused}");
        }
        for accepted in [
            json!({}),
            json!({ "faceThreshold": 0.4, "maxStreams": 1 }),
            json!({ "faceThreshold": 1 }),
            json!({ "faceThreshold": null, "maxStreams": null }),
        ] {
            assert!(patch(accepted.clone()).validate().is_ok(), "{accepted}");
        }
    }

    #[test]
    fn library_for_read_keeps_the_hidden_flag() {
        let library = ServerLibrary {
            id: "lib".into(),
            source: "PathProvider".into(),
            password: Some("secret".into()),
            hidden: true,
            ..Default::default()
        };
        let read = ServerLibraryForRead::from(library.clone());
        assert!(read.hidden);
        assert!(read.password_protected);
        assert_eq!(read.roles, None);

        let with_roles = ServerLibraryForRead::with_roles(library, &[LibraryRole::Read]);
        assert!(with_roles.hidden);
        assert_eq!(with_roles.roles, Some(vec![LibraryRole::Read]));

        let visible = ServerLibraryForRead::from(ServerLibrary::default());
        assert!(!visible.hidden);
    }

    #[test]
    fn library_for_read_tells_when_its_database_was_restored() {
        let mut library = ServerLibrary::default();
        let read = serde_json::to_value(ServerLibraryForRead::from(library.clone())).unwrap();
        assert!(read.get("databaseRestored").is_none());

        library.settings.database_restored = Some(5);
        // Also to who doesn't see the settings.
        let mut read = ServerLibraryForRead::with_roles(library, &[LibraryRole::Read]);
        read.settings = None;
        let read = serde_json::to_value(read).unwrap();
        assert_eq!(read["databaseRestored"], 5);
    }

    #[test]
    fn library_type_books_serde_roundtrip() {
        let parsed: LibraryType = serde_json::from_str("\"books\"").unwrap();
        assert_eq!(parsed, LibraryType::Books);

        let serialized = serde_json::to_string(&LibraryType::Books).unwrap();
        assert_eq!(serialized, "\"books\"");
    }

    #[test]
    fn library_type_books_strum_roundtrip() {
        let parsed = LibraryType::from_str("books").unwrap();
        assert_eq!(parsed, LibraryType::Books);
        assert_eq!(LibraryType::Books.to_string(), "books");
    }
}

/// A library as a user sees it: what `GET /libraries` returns, and the `library` event
/// carries. Without the credentials and the password.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ServerLibraryForRead {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(rename = "type")]
    pub kind: LibraryType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crypt: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<ServerLibrarySettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<LibraryRole>>,
    #[serde(default)]
    #[serde(rename = "passwordProtected")]
    pub password_protected: bool,

    /// The keys of a library its clients encrypt (`crypt`), which only its passphrase opens:
    /// the bytes of a `redseat_crypto::v2::Keyring`, in base64url without padding. A library
    /// that has one takes only files, thumbnails and medias' records encrypted in the second
    /// version of the format, with its current key; what it had before stays readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyring: Option<String>,

    #[serde(default)]
    pub hidden: bool,

    /// Plugins of the library whose credential was refused: someone has to sign in
    /// again before they are used. Empty when none.
    #[serde(default, rename = "signIn", skip_serializing_if = "Vec::is_empty")]
    pub sign_in: Vec<LibrarySignIn>,

    /// The library comes from a backup and isn't whole yet: without its database, or with
    /// files left to bring back (`POST /libraries/{id}/restore`).
    #[serde(default, rename = "toRestore", skip_serializing_if = "std::ops::Not::not")]
    pub to_restore: bool,

    /// When the library got its database back from a backup (Unix milliseconds): what was
    /// read from it before may be newer than what it has now, so a copy reads it all again.
    #[serde(
        default,
        rename = "databaseRestored",
        skip_serializing_if = "Option::is_none"
    )]
    pub database_restored: Option<i64>,
}

/// A plugin of a library whose credential a plugin refused: it is not used until
/// an admin signs in again (changes the credential).
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySignIn {
    /// The plugin's id.
    pub plugin: String,
    /// The plugin's name.
    pub name: String,
    /// Since when (ms since epoch).
    pub since: i64,
}

impl From<ServerLibrary> for ServerLibraryForRead {
    fn from(lib: ServerLibrary) -> Self {
        ServerLibraryForRead {
            id: lib.id,
            name: lib.name,
            source: Some(lib.source),
            root: lib.root,
            kind: lib.kind,
            crypt: lib.crypt,
            database_restored: lib.settings.database_restored,
            settings: Some(lib.settings),
            roles: None,
            password_protected: lib.password.is_some(),
            keyring: lib.keyring,
            hidden: lib.hidden,
            sign_in: vec![],
            to_restore: false,
        }
    }
}

impl ServerLibraryForRead {
    /// The library as seen by a user with these roles.
    pub fn with_roles(lib: ServerLibrary, roles: &[LibraryRole]) -> Self {
        ServerLibraryForRead {
            roles: Some(roles.to_vec()),
            ..ServerLibraryForRead::from(lib)
        }
    }

    pub fn is_virtual(&self) -> bool {
        self.source.as_deref() == Some("virtual")
    }

    /// Whether its files are encrypted.
    pub fn is_crypted(&self) -> bool {
        self.crypt == Some(true)
    }
}

/// Payload of the `library` event, as a user sees it.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySocketMessage {
    pub action: ElementAction,
    pub library: ServerLibraryForRead,
}
