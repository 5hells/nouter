use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::extract::{FromRequest, Request};
use axum::response::Json;
use serde::de::DeserializeOwned;
use validator::Validate;

pub struct ValidatedBody<T>(pub T);

#[axum::async_trait]
impl<S, T> FromRequest<S> for ValidatedBody<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
{
    type Rejection = ValidationRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|e| ValidationRejection::JsonError(e.to_string()))?;

        value.validate().map_err(|e| ValidationRejection::ValidationError(e.to_string()))?;

        Ok(ValidatedBody(value))
    }
}

pub enum ValidationRejection {
    JsonError(String),
    ValidationError(String),
}

impl IntoResponse for ValidationRejection {
    fn into_response(self) -> Response {
        match self {
            ValidationRejection::JsonError(msg) => {
                (StatusCode::BAD_REQUEST, Json(serde_json::json!({
                    "success": false,
                    "error": "Invalid JSON",
                    "message": msg,
                }))).into_response()
            }
            ValidationRejection::ValidationError(msg) => {
                (StatusCode::BAD_REQUEST, Json(serde_json::json!({
                    "success": false,
                    "error": "Validation failed",
                    "message": msg,
                }))).into_response()
            }
        }
    }
}
