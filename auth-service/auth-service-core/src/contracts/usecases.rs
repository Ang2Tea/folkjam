use crate::{
    contracts::{
        dtos::{LoginRequest, RefreshRequest, RegisterRequest, TokenResponse},
        ports::{PasswordHasherError, TokenServiceError},
    },
    errors::RepositoryError,
};

#[derive(Debug, Clone, thiserror::Error)]
pub enum RegistrationError {
    #[error(transparent)]
    PasswordHasher(#[from] PasswordHasherError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),

    #[error("Email address {0} is already taken")]
    EmailTaken(String),

    #[error(transparent)]
    TokenService(#[from] TokenServiceError),
}

pub trait RegistrationUsecase: Clone + Send + Sync + 'static {
    fn register(
        &self,
        input: RegisterRequest,
    ) -> impl Future<Output = Result<TokenResponse, RegistrationError>>;
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum LoginError {
    #[error(transparent)]
    PasswordHasher(#[from] PasswordHasherError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),

    #[error("Incorrect password")]
    IncorrectPassword,

    #[error(transparent)]
    TokenService(#[from] TokenServiceError),
}

pub trait LoginUsecase: Clone + Send + Sync + 'static {
    fn login(&self, input: LoginRequest)
    -> impl Future<Output = Result<TokenResponse, LoginError>>;
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum RefreshTokensError {
    #[error(transparent)]
    PasswordHasher(#[from] PasswordHasherError),

    #[error(transparent)]
    Repository(#[from] RepositoryError),

    #[error("Incorrect password")]
    IncorrectPassword,

    #[error(transparent)]
    TokenService(#[from] TokenServiceError),
}

pub trait RefreshTokensUsecase: Clone + Send + Sync + 'static {
    fn refresh(
        &self,
        input: RefreshRequest,
    ) -> impl Future<Output = Result<TokenResponse, RefreshTokensError>>;
}
