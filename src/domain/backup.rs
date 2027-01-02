use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupFile {
    pub backup: String,
    pub library: Option<String>,
    pub file: String,
    pub id: String,
    pub path: String,
    pub hash: String,
    pub sourcehash: String,
    pub size: u64,
    pub modified: i64,
    pub added: i64,
    /// Only of a file encrypted in the first version of the format.
    pub iv: Option<String>,
    /// The id of the key it is encrypted with, in the second version of the format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub thumb_size: Option<u64>,
    pub info_size: Option<u64>,
    pub error: Option<String>,
}

/// What a file of a backup is.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BackupFileKind {
    /// A media of a library, as the library stores it.
    Media,
    /// The package that restores a library: its settings and its database.
    Library,
    /// The database of the server.
    Database,
    /// The configuration of the server.
    Config,
}

/// What a file of a backup says it is, in JSON, before the file itself when the backup is
/// encrypted: enough to list the files of a backup again without the server that made it.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackupFileInfos {
    #[serde(rename = "type")]
    pub kind: BackupFileKind,
    /// The backup it was made for.
    pub backup: String,
    /// None for the files of the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    /// As [`BackupFile::file`]: the id of the media, `db` or `config`.
    pub file: String,
    pub sourcehash: String,
    pub modified: i64,
    pub added: i64,
    /// The size of the file, when it was known before it was sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// What the library knew of the media, for [`BackupFileKind::Media`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<crate::domain::media::Media>,
}

// region:    --- Backups

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub id: String,
    pub name: String,
    pub source: String,
    pub plugin: Option<String>,
    pub credentials: Option<String>,
    pub library: Option<String>,
    pub path: String,
    /// Standard five-field cron expression evaluated in UTC.
    pub schedule: Option<String>,
    pub filter: Option<crate::domain::media::MediaQuery>,
    pub last: Option<i64>,
    pub password: Option<String>,
    pub size: u64,
    pub max_versions: u32,
    pub max_database_versions: u32,
}

/// A backup to create (`POST /backups`). A server backup (its database and
/// configuration) has no `library`.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BackupForAdd {
    pub name: String,
    /// `PathProvider` (a folder on the server) or `PluginProvider` (a provider
    /// plugin's storage, `plugin`, with its `credentials`).
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credentials: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    pub path: String,
    /// Standard five-field cron expression evaluated in UTC. None: run on demand only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<crate::domain::media::MediaQuery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<i64>,
    /// Encrypts the backup's files with this password.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Encrypts the files of a library with a password the server makes, when none is given:
    /// the answer has it. Refused for a server backup, whose password has to be kept out of
    /// the server.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub encrypt: bool,
    /// Versions kept of each media file. 1 when absent.
    #[serde(default = "default_backup_max_versions")]
    pub max_versions: u32,
    /// Versions kept of the database and configuration. 3 when absent.
    #[serde(default = "default_backup_max_database_versions")]
    pub max_database_versions: u32,
}

/// A change to a backup (`PATCH /backups/{id}`): what is absent is kept.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct BackupForUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credentials: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Omitted leaves the schedule unchanged; null disables it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::domain::library::double_option"
    )]
    pub schedule: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<crate::domain::media::MediaQuery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// As [`BackupForAdd::encrypt`]. A backup that has a password keeps it, and `false`
    /// changes nothing: an encrypted backup stays so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub encrypt: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_versions: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_database_versions: Option<u32>,
}

const fn default_backup_max_versions() -> u32 {
    1
}

const fn default_backup_max_database_versions() -> u32 {
    3
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BackupError {
    pub id: String,
    pub backup: String,
    pub library: String,
    pub file: String,
    pub date: i64,
    pub error: String,
}

#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    PartialEq,
    strum_macros::Display,
    strum_macros::EnumString,
    Default,
)]
#[strum(serialize_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub enum BackupStatus {
    InProgress,
    Done,
    Error,
    #[default]
    Idle,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BackupProcessStatus {
    pub library: Option<String>,
    pub backup: String,
    pub status: BackupStatus,
    pub time: i64,
    pub total: u64,
    pub current: u64,
    pub total_size: u64,
    pub current_size: u64,

    pub estimated_remaining_seconds: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BackupWithStatus {
    pub backup: Backup,
    pub status: Option<BackupProcessStatus>,
}

impl BackupProcessStatus {
    /// A backup in progress, at `time` (milliseconds since the Unix epoch).
    pub fn new_from_backup_at(
        backup: &Backup,
        time: i64,
        total: u64,
        current: u64,
        total_size: u64,
        current_size: u64,
    ) -> Self {
        BackupProcessStatus {
            library: backup.library.clone(),
            backup: backup.id.clone(),
            status: BackupStatus::InProgress,
            time,
            total,
            current,
            total_size,
            current_size,

            estimated_remaining_seconds: None,
        }
    }

    pub fn new_from_backup_idle(backup: &Backup) -> Self {
        Self::new_from_backup_with_status(backup, BackupStatus::Idle)
    }

    pub fn new_from_backup_done(backup: &Backup) -> Self {
        Self::new_from_backup_with_status(backup, BackupStatus::Done)
    }

    pub fn new_from_backup_error(backup: &Backup) -> Self {
        Self::new_from_backup_with_status(backup, BackupStatus::Error)
    }

    fn new_from_backup_with_status(backup: &Backup, status: BackupStatus) -> Self {
        BackupProcessStatus {
            library: backup.library.clone(),
            backup: backup.id.clone(),
            status,
            time: 0,
            total: 0,
            current: 0,
            total_size: 0,
            current_size: 0,

            estimated_remaining_seconds: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BackupFileProgress {
    pub name: Option<String>,
    pub backup: String,
    pub library: Option<String>,
    pub file: String,
    pub id: String,
    pub size: Option<u64>,
    pub status: BackupStatus,
    pub progress: u64,
    pub error: Option<String>,

    pub estimated_remaining_seconds: Option<u64>,
}

impl BackupFileProgress {
    pub fn new_from(
        backup: &Backup,
        media: &crate::domain::media::Media,
        id: String,
        status: BackupStatus,
        progress: u64,
        error: Option<String>,
    ) -> Self {
        BackupFileProgress {
            name: Some(media.name.clone()),
            backup: backup.id.clone(),
            library: backup.library.clone(),
            file: media.id.clone(),
            status,
            id,
            size: media.size,
            progress,
            error,
            estimated_remaining_seconds: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        file: String,
        backup: String,
        library: Option<String>,
        name: Option<String>,
        size: Option<u64>,
        id: String,
        status: BackupStatus,
        progress: u64,
        error: Option<String>,
    ) -> Self {
        BackupFileProgress {
            name,
            backup,
            library,
            file,
            status,
            id,
            size,
            progress,
            error,
            estimated_remaining_seconds: None,
        }
    }

    pub fn new_light(
        backup_id: String,
        file_id: String,
        id: String,
        size: Option<u64>,
        status: BackupStatus,
        progress: u64,
        error: Option<String>,
    ) -> Self {
        BackupFileProgress {
            name: None,
            backup: backup_id,
            library: None,
            file: file_id,
            status,
            id,
            size,
            progress,
            error,
            estimated_remaining_seconds: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BackupMessage {
    pub action: crate::domain::ElementAction,
    pub backup: BackupWithStatus,
}

// region:    --- Restore

/// The place of a backup to restore on a server that doesn't have it (`POST
/// /backups/restore`), and its password.
///
/// The backup of a server is restored on one without any library: it gets its database, and
/// its libraries are then restored one by one (`POST /libraries/{id}/restore`). The backup of
/// a library adds that library and the backup itself, to be restored the same way.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BackupRestoreRequest {
    /// As [`BackupForAdd::source`].
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials: Option<String>,
    pub path: String,
    pub password: String,
    /// The server saved still runs: the restored one keeps its own registration, and its
    /// backups have no schedule. Only for the backup of a server.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copy: bool,
}

/// What a restore is doing.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum RestorePhase {
    /// Reading what the files of the backup are.
    #[default]
    Listing,
    /// Getting a database: the server's or a library's.
    Database,
    /// Getting the files of a library.
    Files,
    /// A server restored its database and starts again.
    Restarting,
    Done,
    /// It was asked to stop. Asked for again, it goes on where it was.
    Stopped,
    /// It stopped before its end, `error` says why. Asked for again, it goes on where it was.
    Failed,
}

impl RestorePhase {
    /// Whether the restore is at work.
    pub fn is_running(self) -> bool {
        !matches!(self, Self::Done | Self::Stopped | Self::Failed)
    }
}

/// Why a restore failed, for an app to say it.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RestoreFailure {
    /// The place has files of encrypted backups, which the password doesn't open.
    WrongPassword,
    /// The place has no file a restore can use.
    NothingFound,
    /// The server saved had a newer version than this one.
    NewerServer,
    /// The server has libraries already, or the one of the backup.
    AlreadyThere,
    /// Some files couldn't be read or written.
    Files,
    Other,
}

/// A restore (`GET /backups/restore`, event `restores`).
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RestoreStatus {
    /// The library restored; none for a backup given by its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    pub phase: RestorePhase,
    /// Files read, or medias looked at, in this phase.
    pub current: u64,
    pub total: u64,
    /// Files written to the library. Those still there are left as they are.
    pub restored: u64,
    /// Medias whose file is neither in the library nor in its backups.
    pub missing: u64,
    /// Files that couldn't be read or written: tried again by the next restore.
    pub failed: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<RestoreFailure>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

// endregion: --- Restore

// endregion: --- Backups

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restore_says_only_what_it_has() {
        let request: BackupRestoreRequest = serde_json::from_str(
            r#"{"source":"PathProvider","path":"/backups/server","password":"kept"}"#,
        )
        .unwrap();
        assert!(!request.copy);

        let status = RestoreStatus {
            phase: RestorePhase::Failed,
            failure: Some(RestoreFailure::WrongPassword),
            ..Default::default()
        };
        assert!(!status.phase.is_running());
        assert_eq!(
            serde_json::to_value(&status).unwrap(),
            serde_json::json!({
                "phase": "failed", "current": 0, "total": 0, "restored": 0, "missing": 0,
                "failed": 0, "failure": "wrongPassword"
            })
        );
    }
}
