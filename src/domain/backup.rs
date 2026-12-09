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
    pub iv: Option<String>,
    pub thumb_size: Option<u64>,
    pub info_size: Option<u64>,
    pub error: Option<String>,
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

// endregion: --- Backups
