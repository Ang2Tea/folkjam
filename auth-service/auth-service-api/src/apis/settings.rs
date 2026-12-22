use serde::Deserialize;

use crate::apis::cors_middleware::CorsSettings;

#[derive(Debug, Deserialize)]
pub struct AppSettings {
    pub host: String,
    pub port: u16,
    pub cors: CorsSettings,
}
