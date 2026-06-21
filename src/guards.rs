use axum::Json;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use std::sync::Arc;

use crate::core::ProviderRegistry;

pub trait Guard: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>
    where
        Self: Sized;

    fn can_activate(&self, request: &Request<Body>, registry: &ProviderRegistry) -> bool;
}

pub struct RolesGuard {
    pub allowed_roles: Vec<String>,
}

impl RolesGuard {
    pub fn new(roles: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            allowed_roles: roles.into_iter().map(|r| r.into()).collect(),
        }
    }
}

impl Guard for RolesGuard {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self {
            allowed_roles: vec!["admin".to_string()],
        })
    }

    fn can_activate(&self, request: &Request<Body>, _registry: &ProviderRegistry) -> bool {
        if let Some(user_info) = request.extensions().get::<serde_json::Value>() {
            if let Some(role) = user_info.get("role").and_then(|r| r.as_str()) {
                return self.allowed_roles.iter().any(|r| r == role);
            }
        }
        false
    }
}

pub struct AuthGuard;

impl Guard for AuthGuard {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self)
    }

    fn can_activate(&self, request: &Request<Body>, _registry: &ProviderRegistry) -> bool {
        request.extensions().get::<String>().is_some()
    }
}

pub struct ThrottleGuard {
    pub max_requests: u32,
    pub window_secs: u64,
}

impl ThrottleGuard {
    pub fn new(max_requests: u32, window_secs: u64) -> Self {
        Self {
            max_requests,
            window_secs,
        }
    }
}

impl Guard for ThrottleGuard {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self {
            max_requests: 100,
            window_secs: 60,
        })
    }

    fn can_activate(&self, _request: &Request<Body>, _registry: &ProviderRegistry) -> bool {
        true
    }
}

pub fn guard_middleware<G: Guard + 'static>(
    guards: Vec<Arc<G>>,
) -> impl Fn(
    axum::extract::Request,
    axum::middleware::Next,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send>>
+ Clone {
    move |request: axum::extract::Request, next: axum::middleware::Next| {
        let guards = guards.clone();
        Box::pin(async move {
            for guard in &guards {
                if !guard.can_activate(&request, &ProviderRegistry::new()) {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(serde_json::json!({
                            "success": false,
                            "error": "Forbidden",
                        })),
                    )
                        .into_response();
                }
            }
            next.run(request).await
        })
    }
}
