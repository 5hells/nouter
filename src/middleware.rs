use std::sync::Arc;
use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use axum::middleware::Next;

use crate::core::{ProviderRegistry, NestMiddleware};

pub struct AuthMiddleware;

impl AuthMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl NestMiddleware for AuthMiddleware {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self)
    }

    async fn handle(&self, request: Request, next: Next) -> Response {
        use axum::http::StatusCode;
        use axum::response::IntoResponse;
        use axum::Json;

        let headers = request.headers();
        let auth_header = headers.get(axum::http::header::AUTHORIZATION);

        let token = match auth_header.and_then(|h| h.to_str().ok()) {
            Some(h) => h.strip_prefix("Bearer ").map(String::from),
            None => None,
        };

        let Some(token) = token else {
            return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
                "success": false,
                "error": "Unauthorized",
            }))).into_response();
        };

        let mut request = request;
        request.extensions_mut().insert(token);

        next.run(request).await
    }

    fn apply_middleware(self: Arc<Self>, router: Router) -> Router {
        router.layer(axum::middleware::from_fn(
            move |request: Request, next: Next| {
                let middleware = self.clone();
                async move {
                    middleware.handle(request, next).await
                }
            },
        ))
    }
}

pub struct LoggingMiddleware;

impl NestMiddleware for LoggingMiddleware {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self)
    }

    async fn handle(&self, request: Request, next: Next) -> Response {
        next.run(request).await
    }

    fn apply_middleware(self: Arc<Self>, router: Router) -> Router {
        router.layer(axum::middleware::from_fn(
            move |request: Request, next: Next| {
                let middleware = self.clone();
                async move {
                    middleware.handle(request, next).await
                }
            },
        ))
    }
}

pub struct CorsMiddleware {
    pub allow_origins: Vec<String>,
    pub allow_methods: Vec<String>,
    pub allow_headers: Vec<String>,
    pub allow_credentials: bool,
}

impl CorsMiddleware {
    pub fn builder() -> CorsMiddlewareBuilder {
        CorsMiddlewareBuilder::default()
    }
}

#[derive(Default)]
pub struct CorsMiddlewareBuilder {
    allow_origins: Vec<String>,
    allow_methods: Vec<String>,
    allow_headers: Vec<String>,
    allow_credentials: bool,
}

impl CorsMiddlewareBuilder {
    pub fn allow_origins(mut self, origins: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allow_origins.extend(origins.into_iter().map(|s| s.into()));
        self
    }

    pub fn allow_methods(mut self, methods: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allow_methods.extend(methods.into_iter().map(|s| s.into()));
        self
    }

    pub fn allow_headers(mut self, headers: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allow_headers.extend(headers.into_iter().map(|s| s.into()));
        self
    }

    pub fn allow_credentials(mut self, allow: bool) -> Self {
        self.allow_credentials = allow;
        self
    }

    pub fn build(self) -> CorsMiddleware {
        CorsMiddleware {
            allow_origins: self.allow_origins,
            allow_methods: self.allow_methods,
            allow_headers: self.allow_headers,
            allow_credentials: self.allow_credentials,
        }
    }
}

impl NestMiddleware for CorsMiddleware {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self {
            allow_origins: vec!["*".to_string()],
            allow_methods: vec!["GET".to_string(), "POST".to_string(), "PUT".to_string(), "DELETE".to_string(), "OPTIONS".to_string()],
            allow_headers: vec!["content-type".to_string(), "authorization".to_string()],
            allow_credentials: false,
        })
    }

    async fn handle(&self, request: Request, next: Next) -> Response {
        let mut response = next.run(request).await;

        let headers = response.headers_mut();

        if self.allow_origins.contains(&"*".to_string()) {
            headers.insert(axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN, "*".parse().unwrap());
        }

        headers.insert(
            axum::http::header::ACCESS_CONTROL_ALLOW_METHODS,
            self.allow_methods.join(", ").parse().unwrap(),
        );

        headers.insert(
            axum::http::header::ACCESS_CONTROL_ALLOW_HEADERS,
            self.allow_headers.join(", ").parse().unwrap(),
        );

        if self.allow_credentials {
            headers.insert(axum::http::header::ACCESS_CONTROL_ALLOW_CREDENTIALS, "true".parse().unwrap());
        }

        response
    }

    fn apply_middleware(self: Arc<Self>, router: Router) -> Router {
        router.layer(axum::middleware::from_fn(
            move |request: Request, next: Next| {
                let middleware = self.clone();
                async move {
                    middleware.handle(request, next).await
                }
            },
        ))
    }
}
