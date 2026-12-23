use axum::{Json, extract::State, http::StatusCode};
use utoipa_axum::{router::OpenApiRouter, routes};

use auth_service_core::contracts::{
    dtos::{LoginRequest, RefreshRequest, RegisterRequest, TokenResponse},
    usecases::{LoginUsecase, RefreshTokensUsecase, RegistrationUsecase},
};

use crate::{app_state::AppState, errors::AppError};

const AUTH_TAG: &str = "Auth";

#[tracing::instrument(skip_all, fields(?req.email))]
#[utoipa::path(
    post,
    path = "/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "Пользователь создан", body = TokenResponse),
        (status = 409, description = "Пользователь уже существует")
    ),
    tag = AUTH_TAG
)]
async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<TokenResponse>), AppError> {
    let result = state.registration_usecase.register(req).await?;

    Ok((StatusCode::CREATED, Json(result)))
}

#[tracing::instrument(skip_all, fields(?req.email))]
#[utoipa::path(
    post,
    path = "/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Успешный вход", body = TokenResponse),
        (status = 401, description = "Неверные данные")
    ),
    tag = AUTH_TAG
)]
async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let result = state.login_usecase.login(req).await?;

    Ok(Json(result))
}

#[tracing::instrument(skip_all)]
#[utoipa::path(
    post,
    path = "/refresh",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "Успешнjt обновление токенов", body = TokenResponse),
        (status = 401, description = "Неверные данные")
    ),
    tag = AUTH_TAG
)]
async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let result = state.refresh_tokens_usecase.refresh(req).await?;

    Ok(Json(result))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(register))
        .routes(routes!(login))
        .routes(routes!(refresh))
}
