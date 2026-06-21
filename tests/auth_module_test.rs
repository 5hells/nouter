use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use nouter::prelude::*;
use nouter::{Controller, Routes, build_router};
use tower::ServiceExt;

async fn make_request(router: Router, method: Method, uri: &str) -> axum::response::Response {
    router
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

#[derive(Default)]
pub struct TestAuthController;

impl Controller for TestAuthController {
    fn prefix() -> Option<&'static str> {
        Some("/auth")
    }
}

impl Routes for TestAuthController {
    fn register_routes(router: Router) -> Router {
        router
            .route("/register", axum::routing::post(|| async { "registered" }))
            .route("/login", axum::routing::post(|| async { "login" }))
    }
}

pub struct TestAuthModule;

impl Module for TestAuthModule {
    fn controllers() -> Vec<nouter::core::ControllerEntry> {
        vec![nouter::core::ControllerEntry::new::<TestAuthController>()]
    }

    fn providers() -> Vec<nouter::core::ProviderEntry> {
        vec![]
    }

    fn imports() -> Vec<nouter::core::ModuleEntry> {
        vec![]
    }

    fn middleware() -> Vec<nouter::core::MiddlewareEntry> {
        vec![]
    }
}

#[tokio::test]
async fn test_auth_module_post_register() {
    let router = build_router::<TestAuthModule>();
    let resp = make_request(router, Method::POST, "/auth/register").await;
    assert_eq!(resp.status(), StatusCode::OK, "Expected 200, got {}", resp.status());
}

#[tokio::test]
async fn test_auth_module_post_login() {
    let router = build_router::<TestAuthModule>();
    let resp = make_request(router, Method::POST, "/auth/login").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_auth_module_get_register_fails() {
    let router = build_router::<TestAuthModule>();
    let resp = make_request(router, Method::GET, "/auth/register").await;
    assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);
}
