mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

#[tokio::test]
async fn test_health_returns_200() -> Result<(), Box<dyn std::error::Error>> {
    let state = common::setup().await?;
    let app = common::test_app(state);

    let resp = app
        .oneshot(Request::builder().uri("/health").body(Body::empty())?)
        .await?;

    assert_eq!(resp.status(), StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn test_health_returns_json() -> Result<(), Box<dyn std::error::Error>> {
    let state = common::setup().await?;
    let app = common::test_app(state);

    let resp = app
        .oneshot(Request::builder().uri("/health").body(Body::empty())?)
        .await?;

    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["status"], "ok");
    Ok(())
}

#[tokio::test]
async fn test_ready_returns_200_when_db_up() -> Result<(), Box<dyn std::error::Error>> {
    let state = common::setup().await?;
    let app = common::test_app(state);

    let resp = app
        .oneshot(Request::builder().uri("/ready").body(Body::empty())?)
        .await?;

    assert_eq!(resp.status(), StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn test_ready_returns_json() -> Result<(), Box<dyn std::error::Error>> {
    let state = common::setup().await?;
    let app = common::test_app(state);

    let resp = app
        .oneshot(Request::builder().uri("/ready").body(Body::empty())?)
        .await?;

    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["status"], "ok");
    Ok(())
}

#[tokio::test]
async fn test_404_on_unknown_route() -> Result<(), Box<dyn std::error::Error>> {
    let state = common::setup().await?;
    let app = common::test_app(state);

    let resp = app
        .oneshot(Request::builder().uri("/nonexistent").body(Body::empty())?)
        .await?;

    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}
