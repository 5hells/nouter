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
pub struct MacroTestController;

impl Controller for MacroTestController {
    fn prefix() -> Option<&'static str> {
        Some("/macro")
    }
}

// Test the #[routes] macro with various decorator styles
#[routes]
impl MacroTestController {
    #[post("/hello")]
    pub async fn hello() -> String {
        "hello from macro".to_string()
    }

    #[get("/world")]
    pub async fn world() -> String {
        "world from macro".to_string()
    }

    #[put("/update")]
    pub async fn update() -> String {
        "updated".to_string()
    }

    #[delete("/remove")]
    pub async fn remove() -> String {
        "deleted".to_string()
    }
}

pub struct MacroTestModule;

impl Module for MacroTestModule {
    fn controllers() -> Vec<nouter::core::ControllerEntry> {
        vec![nouter::core::ControllerEntry::new::<MacroTestController>()]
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
async fn test_macro_post_route() {
    let router = build_router::<MacroTestModule>();
    let resp = make_request(router, Method::POST, "/macro/hello").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_macro_get_route() {
    let router = build_router::<MacroTestModule>();
    let resp = make_request(router, Method::GET, "/macro/world").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_macro_put_route() {
    let router = build_router::<MacroTestModule>();
    let resp = make_request(router, Method::PUT, "/macro/update").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_macro_delete_route() {
    let router = build_router::<MacroTestModule>();
    let resp = make_request(router, Method::DELETE, "/macro/remove").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_macro_wrong_method_returns_405() {
    let router = build_router::<MacroTestModule>();
    let resp = make_request(router, Method::GET, "/macro/hello").await;
    assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);
}
