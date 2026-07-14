mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

fn api_key_header() -> (&'static str, &'static str) {
    ("x-api-key", common::TEST_API_KEY)
}

fn host_json(name: &str) -> String {
    serde_json::json!({
        "name": name,
        "os_family": "rhel",
        "ip_address": "10.0.0.1"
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
async fn test_create_host() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(host_json("web-01")))?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["name"], "web-01");
    assert_eq!(json["os_family"], "rhel");
    assert_eq!(json["status"], "active");
    assert!(json["id"].is_string());
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_create_host_minimal_fields() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({"name": "minimal", "os_family": "debian"}).to_string(),
                ))?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["name"], "minimal");
    assert_eq!(json["os_family"], "debian");
    assert!(json["ip_address"].is_null());
    assert!(json["location_id"].is_null());
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_create_host_bad_json() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from("not json"))?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_create_host_missing_required_field() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({"name": "no-os"}).to_string(),
                ))?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_list_hosts_empty() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts")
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
async fn test_list_hosts_with_data() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    for i in 0..3 {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/hosts")
                    .header("content-type", "application/json")
                    .header(api_key_header().0, api_key_header().1)
                    .body(Body::from(host_json(&format!("host-{}", i))))?,
            )
            .await?;
        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;

    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["total_count"], 3);
    assert_eq!(json["items"].as_array().ok_or("items is not array")?.len(), 3);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_list_hosts_pagination() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    for i in 0..5 {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/hosts")
                    .header("content-type", "application/json")
                    .header(api_key_header().0, api_key_header().1)
                    .body(Body::from(host_json(&format!("host-{}", i))))?,
            )
            .await?;
        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts?page=1&per_page=2")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(
        json["items"]
            .as_array()
            .ok_or("items is not array")?
            .len(),
        2
    );
    assert_eq!(json["total_count"], 5);
    assert_eq!(json["page"], 1);
    assert_eq!(json["per_page"], 2);

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts?page=3&per_page=2")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(
        json["items"]
            .as_array()
            .ok_or("items is not array")?
            .len(),
        1
    );
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_list_hosts_search() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    for name in &["web-01", "db-01", "web-02"] {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/hosts")
                    .header("content-type", "application/json")
                    .header(api_key_header().0, api_key_header().1)
                    .body(Body::from(host_json(name)))?,
            )
            .await?;
        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts?search=name~web")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["total_count"], 2);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_host_by_id() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(host_json("target")))?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let id = json["id"].as_str().ok_or("missing id field")?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/hosts/{}", id))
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
async fn test_get_host_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts/00000000-0000-0000-0000-000000000000")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_host_invalid_uuid() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts/not-a-uuid")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_update_host() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(host_json("original")))?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let id = json["id"].as_str().ok_or("missing id field")?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/v1/hosts/{}", id))
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({"name": "renamed"}).to_string(),
                ))?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["name"], "renamed");
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_delete_host() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(host_json("deleteme")))?,
        )
        .await?;
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let id = json["id"].as_str().ok_or("missing id field")?;

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/v1/hosts/{}", id))
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    let resp = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/hosts/{}", id))
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_delete_host_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/v1/hosts/00000000-0000-0000-0000-000000000000")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_unauthorized_without_api_key() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_forbidden_with_invalid_api_key() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts")
                .header("x-api-key", "invalid-key-12345")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_register_host() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts/register")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({
                        "name": "registered-host-01",
                        "ip_address": "10.0.0.50",
                        "os_family": "rhel"
                    })
                    .to_string(),
                ))?,
        )
        .await?;

    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["name"], "registered-host-01");
    assert_eq!(json["registered"], true);
    assert!(json["id"].is_string());
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_register_host_idempotent() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts/register")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({
                        "name": "idempotent-host",
                        "ip_address": "10.0.0.51"
                    })
                    .to_string(),
                ))?,
        )
        .await?;
    assert_eq!(resp1.status(), StatusCode::CREATED);

    let resp2 = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts/register")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(
                    serde_json::json!({
                        "name": "idempotent-host",
                        "ip_address": "10.0.0.51"
                    })
                    .to_string(),
                ))?,
        )
        .await?;
    assert_eq!(resp2.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp2.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["registered"], false);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_register_host_unauthorized() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "name": "no-auth-host"
                    })
                    .to_string(),
                ))?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_facts_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/hosts/00000000-0000-0000-0000-000000000000/facts")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    common::truncate_all(&db).await;
    Ok(())
}

#[tokio::test]
async fn test_get_facts_empty() -> Result<(), Box<dyn std::error::Error>> {
    let (app, db) = setup().await?;

    let create_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/hosts")
                .header("content-type", "application/json")
                .header(api_key_header().0, api_key_header().1)
                .body(Body::from(host_json("facts-host-01")))?,
        )
        .await?;
    let body = axum::body::to_bytes(create_resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    let host_id = match json["id"].as_str() {
        Some(v) => v,
        None => return Err("missing id field".into()),
    };

    let resp = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/hosts/{}/facts", host_id))
                .header(api_key_header().0, api_key_header().1)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let json: serde_json::Value = serde_json::from_slice(&body)?;
    assert_eq!(json["installed_packages_count"], 0);
    assert!(json["facts"].is_object());
    common::truncate_all(&db).await;
    Ok(())
}
