//! The connection pool every feature's private `app::db` runs its SQL on. No schema lives
//! here: each feature creates its own tables in its `prepare`.

use std::error::Error;
use std::fmt;

use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

#[derive(Debug, Clone)]
pub struct Db(SqlitePool);

impl Db {
    /// One connection that never expires. `sqlite::memory:` is a new, empty database per
    /// connection; sqlx's defaults would close it after ten idle minutes or thirty in all,
    /// and the schema and rows with it.
    pub async fn connect(url: &str) -> Result<Self, ConnectError> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .min_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
            .connect(url)
            .await
            .map_err(ConnectError)?;
        Ok(Self(pool))
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.0
    }
}

/// Keeps `sqlx` out of the signatures of every crate that only opens the database.
#[derive(Debug)]
pub struct ConnectError(sqlx::Error);

impl fmt::Display for ConnectError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the database could not be opened: {}", self.0)
    }
}

impl Error for ConnectError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}
