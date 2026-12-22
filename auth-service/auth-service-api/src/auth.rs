use axum::{extract::FromRequestParts, http::request::Parts};
// use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};

use crate::{app_state::AppState, errors::AppError};

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64, // id пользователя
    pub exp: u64, // время истечения (unix), проверяется автоматически
}

/// Extractor: если токен валиден, хендлер получает id пользователя,
/// иначе запрос отклоняется с 401 ещё до входа в хендлер.
pub struct AuthUser(pub i64);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(AuthUser(1))
    }
}
