use std::{fmt::Debug, str::FromStr, time::Duration};

use axum::http::{HeaderName, HeaderValue, Method};
use tower_http::cors::{AllowHeaders, AllowMethods, Any, CorsLayer, ExposeHeaders, Vary};

use serde::Deserialize;

fn str_to_vec<T, I>(values: Option<&str>) -> T
where
    T: From<Vec<I>> + Default + From<Any>,
    I: FromStr<Err: Debug>,
{
    if let Some(raw_values) = values {
        if raw_values != "*" {
            // `unwrap` присутствует, только потому, что метод должен вызываться только в начале, и его падение не должно быть неожиданностью
            let values = raw_values
                .split(',')
                .map(str::trim)
                .map(|c| c.parse().unwrap())
                .collect::<Vec<I>>();

            T::from(values)
        } else {
            T::from(Any)
        }
    } else {
        T::default()
    }
}

#[derive(Debug, Deserialize)]
pub struct CorsSettings {
    pub allow_credentials: bool,
    pub allow_headers: Option<String>,
    pub allow_methods: Option<String>,
    pub allow_private_network: bool,
    pub allow_origin: Option<String>,
    pub expose_headers: Option<String>,
    pub max_age_from_secs: u64,
}

pub fn get_cors_layer(setting: &CorsSettings) -> CorsLayer {
    let allow_headers = str_to_vec::<AllowHeaders, HeaderName>(setting.allow_headers.as_deref());
    let allow_methods = str_to_vec::<AllowMethods, Method>(setting.allow_methods.as_deref());
    let expose_headers = str_to_vec::<ExposeHeaders, HeaderName>(setting.expose_headers.as_deref());

    let mut cors = CorsLayer::new()
        .allow_credentials(setting.allow_credentials)
        .allow_headers(allow_headers)
        .allow_methods(allow_methods)
        .allow_private_network(setting.allow_private_network)
        .expose_headers(expose_headers)
        .max_age(Duration::from_secs(setting.max_age_from_secs))
        .vary(Vary::default());

    // handle allow_origin
    if let Some(origin_str) = setting.allow_origin.as_deref() {
        if origin_str.trim() == "*" {
            cors = cors.allow_origin(Any);
        } else {
            let origins: Vec<HeaderValue> = origin_str
                .split(',')
                .filter_map(|origin| {
                    let origin = origin.trim();
                    let value = HeaderValue::from_str(origin).ok();
                    if value.is_none() {
                        tracing::error!(origin, "Invalid header value");
                    }
                    value
                })
                .collect();
            cors = cors.allow_origin(origins);
        }
    } else {
        cors = cors.allow_origin(Any);
    }

    cors
}
