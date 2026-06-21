use axum::Router;
use axum::http::{Method, Request, StatusCode};
use axum::body::Body;
use nouter::prelude::*;
use nouter::build_router;
use tower::ServiceExt;

async fn test_request(router: Router, method: Method, path: &str) -> StatusCode {
    let resp = router
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    resp.status()
}

#[derive(Default)]
struct AuthController;

impl Controller for AuthController {
    fn prefix() -> Option<&'static str> {
        Some("/auth")
    }
}

impl Routes for AuthController {
    fn register_routes(router: Router) -> Router {
        router.route("/register", axum::routing::post(|| async { "ok" }))
    }
}

struct AuthModule;

impl Module for AuthModule {
    fn controllers() -> Vec<nouter::core::ControllerEntry> {
        vec![nouter::core::ControllerEntry::new::<AuthController>()]
    }
    fn providers() -> Vec<nouter::core::ProviderEntry> { vec![] }
    fn imports() -> Vec<nouter::core::ModuleEntry> { vec![] }
    fn middleware() -> Vec<nouter::core::MiddlewareEntry> { vec![] }
}

#[derive(Default)]
struct PSController;

impl Controller for PSController {
    fn prefix() -> Option<&'static str> {
        Some("/ps")
    }
}

impl Routes for PSController {
    fn register_routes(router: Router) -> Router {
        router.route("/sync", axum::routing::post(|| async { "synced" }))
    }
}

struct PSModule;

impl Module for PSModule {
    fn controllers() -> Vec<nouter::core::ControllerEntry> {
        vec![nouter::core::ControllerEntry::new::<PSController>()]
    }
    fn providers() -> Vec<nouter::core::ProviderEntry> { vec![] }
    fn imports() -> Vec<nouter::core::ModuleEntry> { vec![] }
    fn middleware() -> Vec<nouter::core::MiddlewareEntry> { vec![] }
}

struct AppModule;

impl Module for AppModule {
    fn controllers() -> Vec<nouter::core::ControllerEntry> { vec![] }
    fn providers() -> Vec<nouter::core::ProviderEntry> { vec![] }
    fn imports() -> Vec<nouter::core::ModuleEntry> {
        vec![
            nouter::core::ModuleEntry::new::<AuthModule>(),
            nouter::core::ModuleEntry::new::<PSModule>(),
        ]
    }
    fn middleware() -> Vec<nouter::core::MiddlewareEntry> { vec![] }
}

#[tokio::test]
async fn test_auth_register_post() {
    let router = build_router::<AppModule>();
    let status = test_request(router, Method::POST, "/auth/register").await;
    assert_eq!(status, StatusCode::OK, "Got {}", status);
}

#[tokio::test]
async fn test_ps_sync_post() {
    let router = build_router::<AppModule>();
    let status = test_request(router, Method::POST, "/ps/sync").await;
    assert_eq!(status, StatusCode::OK, "Got {}", status);
}
