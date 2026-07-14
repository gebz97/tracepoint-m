pub mod content_views;
pub mod environments;
pub mod hosts;
pub mod packages;
pub mod repos;
pub mod search;

use axum::http::Method;
use axum::http::StatusCode;
use axum::middleware;
use axum::response::IntoResponse;
use axum::Router;
use serde::Serialize;
use tower_http::cors::{Any, CorsLayer};

use crate::middleware::{require_api_key, request_logging};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct Paginated<T: Serialize> {
    pub items: Vec<T>,
    pub total_count: u64,
    pub page: u64,
    pub per_page: u64,
}

pub fn router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::PATCH])
        .allow_headers(Any);

    let public_routes = Router::new()
        .route("/health", axum::routing::get(health))
        .route("/ready", axum::routing::get(ready));

    let protected_routes = Router::new()
        .nest(
            "/api/v1",
            Router::new()
                .route("/hosts", axum::routing::get(hosts::list).post(hosts::create))
                .route(
                    "/hosts/{id}",
                    axum::routing::get(hosts::get)
                        .put(hosts::update)
                        .delete(hosts::delete),
                )
                .route("/hosts/{id}/facts", axum::routing::get(hosts::get_facts).post(hosts::collect_facts))
                .route("/hosts/{id}/deploy-repos", axum::routing::post(hosts::deploy_repos))
                .route("/hosts/register", axum::routing::post(hosts::register))
                .route("/repos", axum::routing::get(repos::list).post(repos::create))
                .route(
                    "/repos/{id}",
                    axum::routing::get(repos::get)
                        .put(repos::update)
                        .delete(repos::delete),
                )
                .route("/repos/{id}/packages", axum::routing::get(repos::list_packages))
                .route("/repos/{id}/sync", axum::routing::post(repos::sync))
                .route("/packages", axum::routing::get(packages::list))
                .route("/packages/{id}", axum::routing::get(packages::get))
                .route(
                    "/environments",
                    axum::routing::get(environments::list).post(environments::create),
                )
                .route(
                    "/environments/{id}",
                    axum::routing::get(environments::get)
                        .put(environments::update)
                        .delete(environments::delete),
                )
                .route(
                    "/environments/{id}/promote",
                    axum::routing::post(environments::promote),
                )
                .route(
                    "/content_views",
                    axum::routing::get(content_views::list).post(content_views::create),
                )
                .route(
                    "/content_views/{id}",
                    axum::routing::get(content_views::get)
                        .put(content_views::update)
                        .delete(content_views::delete),
                )
                .route(
                    "/content_views/{id}/publish",
                    axum::routing::post(content_views::publish),
                ),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_api_key,
        ));

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(middleware::from_fn(request_logging))
        .layer(cors)
        .with_state(state)
}

async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({ "status": "ok" }))
}

async fn ready(
    axum::extract::State(state): axum::extract::State<crate::state::AppState>,
) -> Result<axum::Json<serde_json::Value>, crate::error::AppError> {
    crate::db::health_check(&state.db).await?;
    Ok(axum::Json(serde_json::json!({ "status": "ok" })))
}

pub async fn unauthorized_handler() -> impl IntoResponse {
    (StatusCode::UNAUTHORIZED, axum::Json(serde_json::json!({
        "error": { "code": 401, "message": "missing or invalid API key" }
    })))
}
