use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    Database(sea_orm::DbErr),
    Config(String),
    NotFound,
    BadRequest(String),
    Internal(String),
}

impl From<sea_orm::DbErr> for AppError {
    fn from(err: sea_orm::DbErr) -> Self {
        AppError::Database(err)
    }
}

impl From<Box<dyn std::error::Error>> for AppError {
    fn from(err: Box<dyn std::error::Error>) -> Self {
        AppError::Internal(err.to_string())
    }
}

impl From<String> for AppError {
    fn from(err: String) -> Self {
        AppError::Internal(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Database(e) => {
                tracing::error!(error = %e, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            AppError::Config(e) => {
                tracing::error!(error = %e, "configuration error");
                (StatusCode::INTERNAL_SERVER_ERROR, "configuration error")
            }
            AppError::NotFound => (StatusCode::NOT_FOUND, "not found"),
            AppError::BadRequest(e) => {
                tracing::warn!(error = %e, "bad request");
                (StatusCode::BAD_REQUEST, e.as_str())
            }
            AppError::Internal(e) => {
                tracing::error!(error = %e, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
        };

        let body = axum::Json(json!({ "error": { "code": status.as_u16(), "message": message } }));
        (status, body).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tower::ServiceExt;

    #[test]
    fn test_not_found_is_404() {
        let err = AppError::NotFound;
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_config_error_is_500() {
        let err = AppError::Config("bad config".to_string());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn test_internal_error_is_500() {
        let err = AppError::Internal("something broke".to_string());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn test_from_string() {
        let err: AppError = "oops".to_string().into();
        assert!(matches!(err, AppError::Internal(s) if s == "oops"));
    }

    #[test]
    fn test_from_boxed_error() {
        let err: AppError = Box::<dyn std::error::Error>::from("boxed").into();
        assert!(matches!(err, AppError::Internal(s) if s == "boxed"));
    }

    #[tokio::test]
    async fn test_not_found_response_body() -> Result<(), Box<dyn std::error::Error>> {
        let app = axum::Router::new().route("/test", axum::routing::get(|| async {
            Err::<(), AppError>(AppError::NotFound)
        }));

        let req = axum::http::Request::builder()
            .uri("/test")
            .body(axum::body::Body::empty())?;

        let resp = app.oneshot(req).await?;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(json["error"]["code"], 404);
        assert_eq!(json["error"]["message"], "not found");
        Ok(())
    }

    #[tokio::test]
    async fn test_config_error_response_body() -> Result<(), Box<dyn std::error::Error>> {
        let app = axum::Router::new().route("/test", axum::routing::get(|| async {
            Err::<(), AppError>(AppError::Config("missing field".to_string()))
        }));

        let req = axum::http::Request::builder()
            .uri("/test")
            .body(axum::body::Body::empty())?;

        let resp = app.oneshot(req).await?;
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(json["error"]["code"], 500);
        assert_eq!(json["error"]["message"], "configuration error");
        Ok(())
    }

    #[tokio::test]
    async fn test_internal_error_response_body() -> Result<(), Box<dyn std::error::Error>> {
        let app = axum::Router::new().route("/test", axum::routing::get(|| async {
            Err::<(), AppError>(AppError::Internal("kaboom".to_string()))
        }));

        let req = axum::http::Request::builder()
            .uri("/test")
            .body(axum::body::Body::empty())?;

        let resp = app.oneshot(req).await?;
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
        let json: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(json["error"]["code"], 500);
        assert_eq!(json["error"]["message"], "internal error");
        Ok(())
    }
}
