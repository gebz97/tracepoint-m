mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

fn api_key_header() -> (&'static str, &'static str) {
    ("x-api-key", common::TEST_API_KEY)
}

fn repo_json(name: &str, url: &str) -> String {
    serde_json::json!({
        "name": name,
        "url": url,
        "repo_type": "rpm"
    })
    .to_string()
}

async fn setup() -> Result<(axum::Router, sea_orm::DatabaseConnection), Box<dyn std::error::Error>> {
    let state = common::setup().await?;
    let db = state.db.clone();
    let app = common::test_app(state);
    Ok((app, db))
}

#[tokio::test]
async fn test_create_repo() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/repos")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(repo_json(
                    "baseos",
                    "https://mirror.example.com/baseos",
                )))?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["name"], "baseos");
    assert_eq!(json["url"], "https://mirror.example.com/baseos");
    assert_eq!(json["repo_type"], "rpm");
    assert_eq!(json["sync_status"], "pending");
    assert_eq!(json["package_count"], 0);
    assert!(json["id"].is_string());
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_create_repo_default_type() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/repos")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({"name": "appstream", "url": "https://x.com/repo"})
                        .to_string(),
                ))?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["repo_type"], "rpm");
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_list_repos_empty() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/repos")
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
async fn test_list_repos_with_data() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    for name in &["baseos", "appstream", "extras"] {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/repos")
                    .header("content-type", "application/json")
                    .header(api_key_header().0, api_key_header().1)
                    .body(Body::from(repo_json(name, &format!("https://x.com/{}", name))))?,
            )
            .await?;
        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/repos")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["total_count"], 3);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_repo_by_id() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/repos")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(repo_json("target", "https://x.com/target")))?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let id = json["id"].as_str().ok_or("missing id")?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/repos/{}", id))
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["name"], "target");
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_repo_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/repos/00000000-0000-0000-0000-000000000000")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_update_repo() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/repos")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(repo_json("old-name", "https://x.com/old")))?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let id = json["id"].as_str().ok_or("missing id")?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/v1/repos/{}", id))
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({"name": "new-name"}).to_string(),
                ))?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["name"], "new-name");
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_delete_repo() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/repos")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(repo_json("deleteme", "https://x.com/del")))?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let id = json["id"].as_str().ok_or("missing id")?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/v1/repos/{}", id))
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    let resp = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/repos/{}", id))
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_list_repo_packages_empty() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/repos")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(repo_json("empty", "https://x.com/empty")))?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let id = json["id"].as_str().ok_or("missing id")?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/repos/{}/packages", id))
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["total_count"], 0);
    assert_eq!(json["items"], serde_json::json!([]));
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_list_repo_packages_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/repos/00000000-0000-0000-0000-000000000000/packages")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}
