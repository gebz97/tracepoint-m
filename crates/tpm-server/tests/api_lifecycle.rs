use serde_json::json;
use tower::ServiceExt;
use uuid::Uuid;

mod common;

async fn create_test_environment(
    state: &tpm_server::state::AppState,
    name: &str,
    priority: i32,
) -> Uuid {
    let app = common::test_app(state.clone());
    let req = axum::http::Request::builder()
        .method("POST")
        .uri("/api/v1/environments")
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({
                "name": name,
                "priority": priority,
            }))
            .unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 201);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    Uuid::parse_str(v["id"].as_str().unwrap_or_default()).unwrap_or_default()
}

async fn create_test_content_view(
    state: &tpm_server::state::AppState,
    name: &str,
) -> Uuid {
    let app = common::test_app(state.clone());
    let req = axum::http::Request::builder()
        .method("POST")
        .uri("/api/v1/content_views")
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({
                "name": name,
            }))
            .unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 201);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    Uuid::parse_str(v["id"].as_str().unwrap_or_default()).unwrap_or_default()
}

#[tokio::test]
async fn test_environment_crud() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state.clone());

    let env_id = create_test_environment(&state, "dev", 1).await;

    let req = axum::http::Request::builder()
        .uri(format!("/api/v1/environments/{}", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["name"], "dev");
    assert_eq!(v["priority"], 1);

    let req = axum::http::Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/environments/{}", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({"name": "development"})).unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["name"], "development");

    let req = axum::http::Request::builder()
        .uri("/api/v1/environments")
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["total_count"], 1);

    let req = axum::http::Request::builder()
        .method("DELETE")
        .uri(format!("/api/v1/environments/{}", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 204);

    let req = axum::http::Request::builder()
        .uri(format!("/api/v1/environments/{}", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn test_environment_not_found() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state);
    let req = axum::http::Request::builder()
        .uri(format!(
            "/api/v1/environments/{}",
            Uuid::new_v4()
        ))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn test_environment_unauthorized() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state);
    let req = axum::http::Request::builder()
        .uri("/api/v1/environments")
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 401);
}

#[tokio::test]
async fn test_content_view_crud() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state.clone());

    let cv_id = create_test_content_view(&state, "base-view").await;

    let req = axum::http::Request::builder()
        .uri(format!("/api/v1/content_views/{}", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["name"], "base-view");
    assert_eq!(v["status"], "draft");

    let req = axum::http::Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/content_views/{}", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({"description": "base packages"})).unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["description"], "base packages");

    let req = axum::http::Request::builder()
        .method("DELETE")
        .uri(format!("/api/v1/content_views/{}", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 204);
}

#[tokio::test]
async fn test_content_view_publish() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state.clone());

    let cv_id = create_test_content_view(&state, "publish-test").await;

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/content_views/{}/publish", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["id"], cv_id.to_string());
    assert!(v["published_at"].is_string());

    let req = axum::http::Request::builder()
        .uri(format!("/api/v1/content_views/{}", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["status"], "published");

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/content_views/{}/publish", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 400);
}

#[tokio::test]
async fn test_content_view_cannot_update_published() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state.clone());

    let cv_id = create_test_content_view(&state, "locked-view").await;

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/content_views/{}/publish", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);

    let req = axum::http::Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/content_views/{}", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({"name": "hacked"})).unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 400);
}

#[tokio::test]
async fn test_content_view_not_found() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state);
    let req = axum::http::Request::builder()
        .uri(format!("/api/v1/content_views/{}", Uuid::new_v4()))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn test_promote_and_rollback() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state.clone());

    let env_id = create_test_environment(&state, "qa", 2).await;
    let cv_id = create_test_content_view(&state, "promote-test").await;

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/content_views/{}/publish", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/environments/{}/promote", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({"content_view_id": cv_id})).unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["content_view_id"], cv_id.to_string());

    let req = axum::http::Request::builder()
        .uri(format!("/api/v1/environments/{}", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["content_view_id"], cv_id.to_string());

    let cv2_id = create_test_content_view(&state, "promote-test-v2").await;
    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/content_views/{}/publish", cv2_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/environments/{}/promote", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({"content_view_id": cv2_id})).unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);

    let req = axum::http::Request::builder()
        .uri(format!("/api/v1/environments/{}", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
    assert_eq!(v["content_view_id"], cv2_id.to_string());

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/environments/{}/promote", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({"content_view_id": cv_id})).unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn test_promote_unpublished_cv() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state.clone());

    let env_id = create_test_environment(&state, "staging", 3).await;
    let cv_id = create_test_content_view(&state, "draft-only").await;

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/environments/{}/promote", env_id))
        .header("x-api-key", common::TEST_API_KEY)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::to_vec(&json!({"content_view_id": cv_id})).unwrap_or_default(),
        ))
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 400);
}

#[tokio::test]
async fn test_delete_published_cv() {
    let state = common::setup().await.unwrap();
    let app = common::test_app(state.clone());

    let cv_id = create_test_content_view(&state, "delete-published").await;

    let req = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/v1/content_views/{}/publish", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.clone().oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 200);

    let req = axum::http::Request::builder()
        .method("DELETE")
        .uri(format!("/api/v1/content_views/{}", cv_id))
        .header("x-api-key", common::TEST_API_KEY)
        .body(axum::body::Body::empty())
        .unwrap_or_default();
    let resp = app.oneshot(req).await.unwrap_or_default();
    assert_eq!(resp.status(), 204);
}
