use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;

use crate::{
    entities::{refresh_token::RefreshToken, repositories::RefreshRepository},
    errors::RepositoryError,
};

#[derive(Clone, Default)]
pub struct InMemoryRefreshRepository(Arc<RwLock<HashMap<String, RefreshToken>>>);

impl RefreshRepository for InMemoryRefreshRepository {
    #[tracing::instrument(skip_all)]
    async fn insert(&self, token: RefreshToken) -> Result<(), RepositoryError> {
        let mut storage = self.0.write().await;

        storage.insert(token.token_hash.clone(), token);

        Ok(())
    }

    #[tracing::instrument(skip_all)]
    async fn find_by_hash(&self, token_hash: &str) -> Result<RefreshToken, RepositoryError> {
        let storage = self.0.read().await;

        let token = storage
            .get(token_hash)
            .ok_or(RepositoryError::NotFound)?
            .clone();

        Ok(token)
    }

    #[tracing::instrument(skip_all)]
    async fn revoke(&self, token_hash: String) -> Result<(), RepositoryError> {
        let mut storage = self.0.write().await;

        storage
            .remove(&token_hash)
            .ok_or(RepositoryError::NotFound)?;

        Ok(())
    }
}
