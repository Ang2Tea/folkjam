mod apis;
mod app_config;
mod app_state;
mod auth;
mod errors;
mod logger;

use std::{env, error::Error};

use auth_service_core::infrastructure::diesel_repositories;

use crate::{app_config::AppConfig, app_state::AppState};

const APP_SETTINGS_FILE: &str = "APP__SETTINGS_FILE";
const DEFAULT_CONFIG_PATH: &str = "appsetting.toml";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Sync + Send>> {
    let _ = dotenvy::from_path(".env");

    logger::init();

    let config_path = env::var(APP_SETTINGS_FILE).unwrap_or(DEFAULT_CONFIG_PATH.to_string());
    let config = AppConfig::try_new(&config_path)?;

    diesel_repositories::run_migrations(&config.database_setting.db_url).await?;

    let state = AppState::try_new(&config)?;

    apis::serve(&config.app_setting, state).await?;

    Ok(())
}
