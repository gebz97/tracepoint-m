use axum::extract::Request;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use sea_orm::*;
use serde_json::json;
use sha2::Digest;

use crate::entities::api_key;
use crate::state::AppState;

#[derive(Clone)]
pub struct AuthenticatedUser {
    pub key_id: uuid::Uuid,
    pub key_name: String,
    pub scopes: Vec<String>,
}

pub async fn require_api_key(
    State(state): State<AppState>,
    mut request: Request,
    next: axum::middleware::Next,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let headers = request.headers().clone();

    let key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": { "code": 401, "message": "missing X-API-Key header" } })),
            )
        })?;

    let key_hash = {
        let mut hasher = sha2::Sha256::new();
        hasher.update(key.as_bytes());
        hex::encode(hasher.finalize())
    };

    let api_key = api_key::Entity::find()
        .filter(api_key::Column::KeyHash.eq(&key_hash))
        .one(&state.db)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": { "code": 500, "message": "internal server error" } })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": { "code": 403, "message": "invalid API key" } })),
            )
        })?;

    if api_key.revoked_at.is_some() {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({ "error": { "code": 403, "message": "API key has been revoked" } })),
        ));
    }

    if let Some(expires) = api_key.expires_at {
        let now = chrono::Utc::now();
        let expires_dt: chrono::DateTime<chrono::Utc> = expires.into();
        if expires_dt < now {
            return Err((
                StatusCode::FORBIDDEN,
                Json(json!({ "error": { "code": 403, "message": "API key has expired" } })),
            ));
        }
    }

    let user = AuthenticatedUser {
        key_id: api_key.id,
        key_name: api_key.name,
        scopes: api_key.scopes,
    };
    request.extensions_mut().insert(user);

    Ok(next.run(request).await)
}

pub async fn request_logging(
    req: Request,
    next: axum::middleware::Next,
) -> impl IntoResponse {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let start = std::time::Instant::now();

    let response = next.run(req).await;

    let duration = start.elapsed();
    let status = response.status();

    tracing::info!(
        method = %method,
        path = %uri,
        status = status.as_u16(),
        duration_ms = duration.as_millis() as u64,
        "request"
    );

    response
}
