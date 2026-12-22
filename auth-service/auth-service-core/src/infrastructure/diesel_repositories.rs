mod models;
mod schema;
mod user_repository;

use diesel::result::{DatabaseErrorKind, Error};
use diesel_async::{
    AsyncConnection, AsyncMigrationHarness, AsyncPgConnection,
    pooled_connection::{
        AsyncDieselConnectionManager,
        deadpool::{Object, Pool},
    },
};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use serde::Deserialize;

use crate::errors::RepositoryError;

impl From<Error> for RepositoryError {
    fn from(value: Error) -> Self {
        match value {
            Error::NotFound => RepositoryError::NotFound,
            Error::DatabaseError(e, _) => match e {
                DatabaseErrorKind::UniqueViolation => RepositoryError::Duplicate,
                DatabaseErrorKind::ClosedConnection => RepositoryError::Connection,
                _ => RepositoryError::Other(value.to_string()),
            },
            _ => RepositoryError::Other(value.to_string()),
        }
    }
}

const MIGRATIONS: EmbeddedMigrations = embed_migrations!("../migrations");

pub async fn run_migrations(db_url: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let connection = AsyncPgConnection::establish(db_url).await?;

    let _harness = AsyncMigrationHarness::new(connection).run_pending_migrations(MIGRATIONS)?;

    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct DatabaseSetting {
    pub db_url: String,
}

#[derive(Clone)]
pub struct DieselRepository {
    pool: Pool<AsyncPgConnection>,
}

impl DieselRepository {
    pub fn try_new(settings: &DatabaseSetting) -> Result<Self, RepositoryError> {
        let config = AsyncDieselConnectionManager::<AsyncPgConnection>::new(&settings.db_url);
        let pool = Pool::builder(config)
            .build()
            .map_err(|e| RepositoryError::Other(e.to_string()))?;

        Ok(Self { pool })
    }

    async fn get_conn(&self) -> Result<Object<AsyncPgConnection>, RepositoryError> {
        self.pool
            .get()
            .await
            .map_err(|_| RepositoryError::Connection)
    }
}
