use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::sync::Arc;

use crate::core::ProviderRegistry;

pub trait ExceptionFilter: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;

    fn catch(&self, error: &dyn std::error::Error, registry: &ProviderRegistry) -> Response;
}

pub struct HttpExceptionFilter;

impl ExceptionFilter for HttpExceptionFilter {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self)
    }

    fn catch(&self, error: &dyn std::error::Error, _registry: &ProviderRegistry) -> Response {
        let error_msg = error.to_string();

        let status = if error_msg.contains("400") {
            StatusCode::BAD_REQUEST
        } else if error_msg.contains("401") {
            StatusCode::UNAUTHORIZED
        } else if error_msg.contains("403") {
            StatusCode::FORBIDDEN
        } else if error_msg.contains("404") {
            StatusCode::NOT_FOUND
        } else if error_msg.contains("500") {
            StatusCode::INTERNAL_SERVER_ERROR
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        };

        (
            status,
            Json(serde_json::json!({
                "success": false,
                "error": "Internal Server Error",
                "message": error_msg,
            })),
        )
            .into_response()
    }
}

pub struct ValidationExceptionFilter;

impl ExceptionFilter for ValidationExceptionFilter {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self)
    }

    fn catch(&self, error: &dyn std::error::Error, _registry: &ProviderRegistry) -> Response {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": "Validation Error",
                "message": error.to_string(),
            })),
        )
            .into_response()
    }
}

pub struct AllExceptionsFilter;

impl ExceptionFilter for AllExceptionsFilter {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self)
    }

    fn catch(&self, error: &dyn std::error::Error, _registry: &ProviderRegistry) -> Response {
        let _error_msg = error.to_string();

        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": "Internal Server Error",
                "message": "An unexpected error occurred",
            })),
        )
            .into_response()
    }
}
