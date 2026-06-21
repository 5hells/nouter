use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use thiserror::Error;

/// HTTP exception types.
#[derive(Debug, Error)]
pub enum HttpException {
    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Method not allowed: {0}")]
    MethodNotAllowed(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Internal server error: {0}")]
    InternalServerError(String),

    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),
}

impl HttpException {
    pub fn status_code(&self) -> StatusCode {
        match self {
            HttpException::BadRequest(_) => StatusCode::BAD_REQUEST,
            HttpException::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            HttpException::Forbidden(_) => StatusCode::FORBIDDEN,
            HttpException::NotFound(_) => StatusCode::NOT_FOUND,
            HttpException::MethodNotAllowed(_) => StatusCode::METHOD_NOT_ALLOWED,
            HttpException::Conflict(_) => StatusCode::CONFLICT,
            HttpException::InternalServerError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            HttpException::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            HttpException::BadRequest(msg) => msg,
            HttpException::Unauthorized(msg) => msg,
            HttpException::Forbidden(msg) => msg,
            HttpException::NotFound(msg) => msg,
            HttpException::MethodNotAllowed(msg) => msg,
            HttpException::Conflict(msg) => msg,
            HttpException::InternalServerError(msg) => msg,
            HttpException::ServiceUnavailable(msg) => msg,
        }
    }
}

impl IntoResponse for HttpException {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let message = self.message().to_string();
        let error_type = match &self {
            HttpException::BadRequest(_) => "BadRequest",
            HttpException::Unauthorized(_) => "Unauthorized",
            HttpException::Forbidden(_) => "Forbidden",
            HttpException::NotFound(_) => "NotFound",
            HttpException::MethodNotAllowed(_) => "MethodNotAllowed",
            HttpException::Conflict(_) => "Conflict",
            HttpException::InternalServerError(_) => "InternalServerError",
            HttpException::ServiceUnavailable(_) => "ServiceUnavailable",
        };

        (status, Json(serde_json::json!({
            "success": false,
            "error": error_type,
            "message": message,
        }))).into_response()
    }
}

impl HttpException {
    pub fn bad_request(msg: impl Into<String>) -> Self {
        HttpException::BadRequest(msg.into())
    }

    pub fn unauthorized(msg: impl Into<String>) -> Self {
        HttpException::Unauthorized(msg.into())
    }

    pub fn forbidden(msg: impl Into<String>) -> Self {
        HttpException::Forbidden(msg.into())
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        HttpException::NotFound(msg.into())
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        HttpException::Conflict(msg.into())
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        HttpException::InternalServerError(msg.into())
    }
}
