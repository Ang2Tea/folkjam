use auth_service_core::infrastructure::{
    argon2_hasher::Argon2HasherSetting, diesel_repositories::DatabaseSetting,
    token_service::TokenServiceSetting,
};
use config::{Config, ConfigError};
use serde::Deserialize;

use crate::apis::AppSettings;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub app_setting: AppSettings,
    pub argon2_hasher_setting: Argon2HasherSetting,
    pub database_setting: DatabaseSetting,
    pub token_service_setting: TokenServiceSetting,
}

impl AppConfig {
    pub fn try_new(path: &str) -> Result<Self, ConfigError> {
        let config = Config::builder()
            .set_default("app_settings.host", "0.0.0.0")?
            .set_default("app_settings.port", 4242)?
            .add_source(config::File::with_name(path).required(false))
            .add_source(
                config::Environment::with_prefix("APP")
                    .try_parsing(true)
                    .separator("__"),
            )
            .build()?;

        config.try_deserialize::<Self>()
    }
}
