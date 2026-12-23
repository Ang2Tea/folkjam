use std::fmt::Display;

use auth_service_core::{
    contracts::{
        ports::{PasswordHasherError, TokenServiceError},
        usecases::{LoginError, RefreshTokensError, RegistrationError},
    },
    errors::RepositoryError,
};
use axum::{Json, http::StatusCode};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Error, Serialize)]
pub struct AppError {
    #[serde(skip)]
    pub status_code: StatusCode,
    pub message: String,
}

impl AppError {
    fn new(status_code: StatusCode, message: String) -> Self {
        Self {
            status_code,
            message,
        }
    }
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (self.status_code, Json(self)).into_response()
    }
}

impl Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<PasswordHasherError> for AppError {
    fn from(err: PasswordHasherError) -> Self {
        match &err {
            PasswordHasherError::Other(_) => {
                AppError::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            }
        }
    }
}

impl From<TokenServiceError> for AppError {
    fn from(err: TokenServiceError) -> Self {
        match &err {
            TokenServiceError::Other(_) => {
                AppError::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            }
        }
    }
}

impl From<RepositoryError> for AppError {
    fn from(err: RepositoryError) -> Self {
        match &err {
            RepositoryError::NotFound => AppError::new(StatusCode::NOT_FOUND, err.to_string()),
            RepositoryError::Duplicate => AppError::new(StatusCode::CONFLICT, err.to_string()),
            RepositoryError::Connection => {
                AppError::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            }
            RepositoryError::Serialization => {
                AppError::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            }
            RepositoryError::Other(_) => {
                AppError::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            }
        }
    }
}

impl From<RegistrationError> for AppError {
    fn from(err: RegistrationError) -> Self {
        match err {
            RegistrationError::EmailTaken(_) => {
                AppError::new(StatusCode::CONFLICT, err.to_string())
            }
            RegistrationError::PasswordHasher(e) => e.into(),
            RegistrationError::Repository(e) => e.into(),
            RegistrationError::TokenService(e) => e.into(),
        }
    }
}

impl From<LoginError> for AppError {
    fn from(err: LoginError) -> Self {
        match err {
            LoginError::IncorrectPassword => {
                AppError::new(StatusCode::UNAUTHORIZED, err.to_string())
            }
            LoginError::PasswordHasher(e) => e.into(),
            LoginError::Repository(e) => e.into(),
            LoginError::TokenService(e) => e.into(),
        }
    }
}

impl From<RefreshTokensError> for AppError {
    fn from(err: RefreshTokensError) -> Self {
        match err {
            RefreshTokensError::IncorrectPassword => {
                AppError::new(StatusCode::UNAUTHORIZED, err.to_string())
            }
            RefreshTokensError::PasswordHasher(e) => e.into(),
            RefreshTokensError::Repository(e) => e.into(),
            RefreshTokensError::TokenService(e) => e.into(),
            RefreshTokensError::TokenExpired => {
                AppError::new(StatusCode::UNAUTHORIZED, err.to_string())
            }
        }
    }
}
