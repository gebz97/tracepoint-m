mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

fn api_key_header() -> (&'static str, &'static str) {
    ("x-api-key", common::TEST_API_KEY)
}

async fn setup() -> Result<(axum::Router, sea_orm::DatabaseConnection), Box<dyn std::error::Error>> {
    let state = common::setup().await?;
    let db = state.db.clone();
    let app = common::test_app(state);
    Ok((app, db))
}

#[tokio::test]
async fn test_list_packages_empty() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/packages")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["items"], serde_json::json!([]));
    assert_eq!(json["total_count"], 0);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_package_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/packages/00000000-0000-0000-0000-000000000000")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_package_invalid_uuid() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/packages/not-a-uuid")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_list_packages_unauthorized() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/packages")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    common::truncate_all(&db).await;
    Ok(())
}
