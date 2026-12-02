//! Personal API tokens: long-lived bearer credentials that act as their owner
//! on the regular user routes (never with admin rights). Managing tokens
//! requires a browser session, so a leaked token cannot mint new ones.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{delete, get},
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    AppState,
    auth::{API_TOKEN_PREFIX, SessionUser, hash_session, random_token},
    db::now_ts,
    error::{ApiError, ApiResult},
};

const MAX_NAME_CHARS: usize = 100;
const MAX_EXPIRY_DAYS: u32 = 3650;
/// Characters of the secret (after the prefix) kept for display.
const DISPLAY_PREFIX_CHARS: usize = 6;
const DAY_SECONDS: i64 = 24 * 60 * 60;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/tokens", get(list_tokens).post(create_token))
        .route("/tokens/{id}", delete(delete_token))
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct ApiTokenView {
    pub id: String,
    pub name: String,
    /// Leading characters of the secret, to recognise the token.
    pub prefix: String,
    pub created_at: i64,
    /// `null` = never expires.
    pub expires_at: Option<i64>,
    pub last_used_at: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct ApiTokensResponse {
    pub tokens: Vec<ApiTokenView>,
}

#[derive(Deserialize, ToSchema)]
pub struct CreateApiTokenRequest {
    pub name: String,
    /// Lifetime in days (1–3650); omit or `null` for a token that never expires.
    pub expires_in_days: Option<u32>,
}

#[derive(Serialize, ToSchema)]
pub struct CreatedApiTokenResponse {
    pub token: ApiTokenView,
    /// The plaintext token. Returned exactly once; only a digest is stored.
    pub secret: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/tokens",
    tag = "tokens",
    responses(
        (status = 200, body = ApiTokensResponse),
        (status = 403, description = "API tokens cannot manage tokens", body = crate::error::ErrorResponse)
    )
)]
pub(crate) async fn list_tokens(
    State(state): State<AppState>,
    SessionUser(user): SessionUser,
) -> ApiResult<Json<ApiTokensResponse>> {
    let tokens: Vec<ApiTokenView> = sqlx::query_as(
        "SELECT id, name, prefix, created_at, expires_at, last_used_at
         FROM api_tokens WHERE user_id = ?
         ORDER BY created_at DESC, name",
    )
    .bind(&user.id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiTokensResponse { tokens }))
}

#[utoipa::path(
    post,
    path = "/api/v1/tokens",
    tag = "tokens",
    request_body = CreateApiTokenRequest,
    responses(
        (status = 201, body = CreatedApiTokenResponse),
        (status = 400, description = "Invalid name or lifetime", body = crate::error::ErrorResponse),
        (status = 403, description = "API tokens cannot manage tokens", body = crate::error::ErrorResponse)
    )
)]
pub(crate) async fn create_token(
    State(state): State<AppState>,
    SessionUser(user): SessionUser,
    Json(input): Json<CreateApiTokenRequest>,
) -> ApiResult<Response> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(ApiError::BadRequest(format!(
            "name must be 1–{MAX_NAME_CHARS} characters"
        )));
    }
    if let Some(days) = input.expires_in_days
        && !(1..=MAX_EXPIRY_DAYS).contains(&days)
    {
        return Err(ApiError::BadRequest(format!(
            "expires_in_days must be between 1 and {MAX_EXPIRY_DAYS}"
        )));
    }

    let now = now_ts();
    let secret = format!("{API_TOKEN_PREFIX}{}", random_token());
    let view = ApiTokenView {
        id: Uuid::new_v4().to_string(),
        name: name.to_string(),
        prefix: secret[..API_TOKEN_PREFIX.len() + DISPLAY_PREFIX_CHARS].to_string(),
        created_at: now,
        expires_at: input
            .expires_in_days
            .map(|days| now + i64::from(days) * DAY_SECONDS),
        last_used_at: None,
    };
    sqlx::query(
        "INSERT INTO api_tokens (id, user_id, name, token_hash, prefix, created_at, expires_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&view.id)
    .bind(&user.id)
    .bind(&view.name)
    .bind(hash_session(&state.config.session_secret, &secret))
    .bind(&view.prefix)
    .bind(view.created_at)
    .bind(view.expires_at)
    .execute(&state.db)
    .await?;

    let mut response = (
        StatusCode::CREATED,
        Json(CreatedApiTokenResponse {
            token: view,
            secret,
        }),
    )
        .into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

#[utoipa::path(
    delete,
    path = "/api/v1/tokens/{id}",
    tag = "tokens",
    params(("id" = String, Path, description = "Token id")),
    responses(
        (status = 204, description = "Token revoked"),
        (status = 403, description = "API tokens cannot manage tokens", body = crate::error::ErrorResponse),
        (status = 404, description = "No such token for this user", body = crate::error::ErrorResponse)
    )
)]
pub(crate) async fn delete_token(
    State(state): State<AppState>,
    SessionUser(user): SessionUser,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    let result = sqlx::query("DELETE FROM api_tokens WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&user.id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
