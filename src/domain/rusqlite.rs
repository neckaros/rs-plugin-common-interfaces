use rusqlite::{
    types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef},
    ToSql,
};

use super::media::{FileType, RsGpsPosition};
use super::movie::MovieStatus;
use super::serie::{SerieStatus, SerieType};

impl FromSql for SerieStatus {
    fn column_result(value: ValueRef) -> FromSqlResult<Self> {
        String::column_result(value).and_then(|as_string| {
            SerieStatus::try_from(&*as_string).map_err(|_| FromSqlError::InvalidType)
        })
    }
}

impl ToSql for SerieStatus {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.to_string()))
    }
}

impl FromSql for SerieType {
    fn column_result(value: ValueRef) -> FromSqlResult<Self> {
        String::column_result(value).map(SerieType::from)
    }
}

impl ToSql for SerieType {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.to_string()))
    }
}

// Medias

impl FromSql for RsGpsPosition {
    fn column_result(value: ValueRef) -> FromSqlResult<Self> {
        String::column_result(value).and_then(|as_string| {
            let mut splitted = as_string.split(",");
            let lat = splitted
                .next()
                .and_then(|f| f.parse::<f64>().ok())
                .ok_or(FromSqlError::InvalidType)?;
            let long = splitted
                .next()
                .and_then(|f| f.parse::<f64>().ok())
                .ok_or(FromSqlError::InvalidType)?;
            Ok(RsGpsPosition { lat, long })
        })
    }
}

impl FromSql for FileType {
    fn column_result(value: ValueRef) -> FromSqlResult<Self> {
        String::column_result(value).and_then(|as_string| {
            let r = FileType::try_from(&*as_string).map_err(|_| FromSqlError::InvalidType);
            r
        })
    }
}

impl ToSql for FileType {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.to_string()))
    }
}

// Movie
impl FromSql for MovieStatus {
    fn column_result(value: ValueRef) -> FromSqlResult<Self> {
        String::column_result(value).and_then(|as_string| {
            MovieStatus::try_from(&*as_string).map_err(|_| FromSqlError::InvalidType)
        })
    }
}

impl ToSql for MovieStatus {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.to_string()))
    }
}

// Library, plugin and query types stored as text or JSON by the server

macro_rules! sql_as_json {
    ($($t:ty),*) => {$(
        impl FromSql for $t {
            fn column_result(value: ValueRef) -> FromSqlResult<Self> {
                String::column_result(value).and_then(|as_string| {
                    serde_json::from_str::<$t>(&as_string).map_err(|_| FromSqlError::InvalidType)
                })
            }
        }

        impl ToSql for $t {
            fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
                let r = serde_json::to_string(self)
                    .map_err(|err| rusqlite::Error::ToSqlConversionFailure(Box::new(err)))?;
                Ok(ToSqlOutput::from(r))
            }
        }
    )*};
}

macro_rules! sql_as_string {
    ($($t:ty),*) => {$(
        impl FromSql for $t {
            fn column_result(value: ValueRef) -> FromSqlResult<Self> {
                String::column_result(value).and_then(|as_string| {
                    <$t as std::str::FromStr>::from_str(&as_string)
                        .map_err(|_| FromSqlError::InvalidType)
                })
            }
        }

        impl ToSql for $t {
            fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
                Ok(ToSqlOutput::from(self.to_string()))
            }
        }
    )*};
}

sql_as_json!(
    super::library::ServerLibrarySettings,
    super::library::LibraryLimits,
    super::plugin::PluginSettings,
    super::media::MediaQuery
);
sql_as_string!(super::library::LibraryRole, super::library::LibraryType);
