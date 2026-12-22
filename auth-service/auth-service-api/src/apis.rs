mod auth_route;
mod cors_middleware;
mod me_route;
mod settings;

use std::{error::Error, net::SocketAddr};

use tower_http::trace::TraceLayer;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::app_state::AppState;

pub use settings::AppSettings;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(title = "FolkJam Auth Service"),
    modifiers(&SecurityAddon),
)]
struct ApiDoc;

fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .nest("/auth", auth_route::router())
        .nest("/me", me_route::router())
}

pub async fn serve(
    app_settings: &AppSettings,
    state: AppState,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let cors_layer = cors_middleware::get_cors_layer(&app_settings.cors);

    let api_router = OpenApiRouter::new().nest("/api", router());

    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(api_router)
        .split_for_parts();

    let router = router
        .merge(SwaggerUi::new("/swagger").url("/api-docs/openapi.json", api.clone()))
        .layer(cors_layer)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener =
        tokio::net::TcpListener::bind((app_settings.host.as_ref(), app_settings.port)).await?;

    let url: String = format!("http://{0}:{1}", &app_settings.host, app_settings.port);
    println!("Start Server {0} \nSwagger docs {0}/swagger", &url);

    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
