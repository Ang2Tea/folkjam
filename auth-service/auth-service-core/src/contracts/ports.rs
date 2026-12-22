use uuid::Uuid;

use crate::contracts::dtos::TokenResponse;

#[derive(Debug, Clone, thiserror::Error)]
pub enum PasswordHasherError {
    #[error("Unknown error. {0}")]
    Other(String),
}

pub trait PasswordHasher: Clone + Send + Sync + 'static {
    fn hash_password(
        &self,
        password: &str,
    ) -> impl Future<Output = Result<String, PasswordHasherError>>;

    fn verify_password(
        &self,
        password: &str,
        hash: &str,
    ) -> impl Future<Output = Result<bool, PasswordHasherError>>;
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum TokenServiceError {
    #[error("Unknown error. {0}")]
    Other(String),
}

pub trait TokenService: Clone + Send + Sync + 'static {
    fn issue_pair(
        &self,
        user_id: Uuid,
        _family: Option<Uuid>,
    ) -> impl Future<Output = Result<TokenResponse, TokenServiceError>>;
}
