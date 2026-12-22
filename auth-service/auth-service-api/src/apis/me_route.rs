use axum::Json;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{app_state::AppState, auth::AuthUser};

const ME_TAG: &str = "Me";

#[tracing::instrument(skip(user))]
#[utoipa::path(
    get,
    path = "",
    responses(
        (status = 200, description = "ID текущего пользователя", body = i64),
        (status = 401, description = "Нет или невалидный токен")
    ),
    security(("bearer" = [])),
    tag = ME_TAG
)]
pub async fn me(user: AuthUser) -> Json<i64> {
    todo!()
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(me))
}
