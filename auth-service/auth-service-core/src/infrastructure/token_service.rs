use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};
use jsonwebtoken::{EncodingKey, Header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::contracts::{
    dtos::TokenResponse,
    ports::{TokenService as ITokenService, TokenServiceError},
};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TokenServiceSetting {
    pub jwt_secret: String,
    pub access_ttl_in_minuts: i64,
    pub refresh_ttl_in_minuts: i64,
}

#[derive(Clone)]
pub struct TokenService {
    jwt_secret: Arc<[u8]>,
    access_ttl: SignedDuration,
    refresh_ttl: SignedDuration,
}

impl TokenService {
    pub fn new(setting: &TokenServiceSetting) -> Self {
        Self {
            jwt_secret: Arc::from(setting.jwt_secret.clone().into_bytes()),
            access_ttl: SignedDuration::from_mins(setting.access_ttl_in_minuts),
            refresh_ttl: SignedDuration::from_mins(setting.refresh_ttl_in_minuts),
        }
    }
}

impl ITokenService for TokenService {
    #[tracing::instrument(skip(self))]
    async fn issue_pair(
        &self,
        user_id: Uuid,
        _family: Option<Uuid>,
    ) -> Result<TokenResponse, TokenServiceError> {
        let now = Timestamp::now();
        let access_exp = now + self.access_ttl;

        let claims = AccessClaims {
            sub: user_id,
            exp: access_exp.as_second(),
            iat: now.as_second(),
            typ: "access".into(),
        };

        let secret = EncodingKey::from_secret(&self.jwt_secret)
            .map_err(|e| TokenServiceError::Other(e.to_string()))?;

        let access_token = jsonwebtoken::encode(&Header::default(), &claims, &secret)
            .map_err(|e| TokenServiceError::Other(e.to_string()))?;

        let refresh_hash = Uuid::new_v4().to_string();
        let refresh_exp = now + self.refresh_ttl;

        Ok(TokenResponse {
            access_token,
            access_expires_at: access_exp,
            refresh_token: refresh_hash,
            refresh_expires_at: refresh_exp,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessClaims {
    sub: Uuid,
    exp: i64,
    iat: i64,
    typ: String,
}
