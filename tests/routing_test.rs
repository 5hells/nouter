use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use nouter::prelude::Module;
use nouter::{Controller, ControllerEntry, ModuleEntry, Routes, build_router};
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

fn response_body(resp: &mut axum::response::Response) -> Vec<u8> {
    let bytes = futures::executor::block_on(async {
        use axum::body::HttpBody;
        let body = std::mem::take(resp.body_mut());
        axum::body::to_bytes(body, usize::MAX).await.unwrap()
    });
    bytes.to_vec()
}

pub struct TestApiController;

impl Controller for TestApiController {
    fn prefix() -> Option<&'static str> {
        Some("/api/test")
    }
}

impl Routes for TestApiController {
    fn register_routes(router: Router) -> Router {
        use axum::routing::get;
        router
            .route("/hello", get(|| async { "hello from api" }))
            .route("/world", get(|| async { "world from api" }))
    }
}

pub struct RootController;

impl Controller for RootController {
    fn prefix() -> Option<&'static str> {
        None
    }
}

impl Routes for RootController {
    fn register_routes(router: Router) -> Router {
        use axum::routing::{get, post};
        router
            .route("/health", get(|| async { "ok" }))
            .route("/data", post(|| async { "created" }))
    }
}

pub struct NestedController;

impl Controller for NestedController {
    fn prefix() -> Option<&'static str> {
        Some("/api/v2")
    }
}

impl Routes for NestedController {
    fn register_routes(router: Router) -> Router {
        use axum::routing::{delete, get, put};
        router
            .route("/items", get(|| async { "list items" }))
            .route("/items/:id", get(|| async { "get item" }))
            .route("/items/:id", put(|| async { "update item" }))
            .route("/items/:id", delete(|| async { "delete item" }))
    }
}

pub struct EmptyPrefixController;

impl Controller for EmptyPrefixController {
    fn prefix() -> Option<&'static str> {
        Some("")
    }
}

impl Routes for EmptyPrefixController {
    fn register_routes(router: Router) -> Router {
        use axum::routing::get;
        router.route("/echo", get(|| async { "echo" }))
    }
}

pub struct TestModule;

impl Module for TestModule {
    fn controllers() -> Vec<ControllerEntry> {
        vec![
            ControllerEntry::new::<TestApiController>(),
            ControllerEntry::new::<RootController>(),
            ControllerEntry::new::<NestedController>(),
            ControllerEntry::new::<EmptyPrefixController>(),
        ]
    }

    fn providers() -> Vec<nouter::core::ProviderEntry> {
        vec![]
    }

    fn imports() -> Vec<ModuleEntry> {
        vec![]
    }

    fn middleware() -> Vec<nouter::core::MiddlewareEntry> {
        vec![]
    }
}

#[tokio::test]
async fn test_prefixed_route_works() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::GET, "/api/test/hello").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_prefixed_route_returns_correct_body() {
    let router = build_router::<TestModule>();
    let mut resp = make_request(router, Method::GET, "/api/test/hello").await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = String::from_utf8(response_body(&mut resp)).unwrap();
    assert_eq!(body, "hello from api");
}

#[tokio::test]
async fn test_root_route_works() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::GET, "/health").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_root_route_body() {
    let router = build_router::<TestModule>();
    let mut resp = make_request(router, Method::GET, "/health").await;
    let body = String::from_utf8(response_body(&mut resp)).unwrap();
    assert_eq!(body, "ok");
}

#[tokio::test]
async fn test_nested_route_with_params() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::GET, "/api/v2/items/123").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_empty_prefix_routes_at_root() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::GET, "/echo").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_unknown_route_returns_404() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::GET, "/nonexistent").await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_post_to_get_route_returns_405() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::POST, "/api/test/hello").await;
    assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn test_get_to_post_route_returns_405() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::GET, "/data").await;
    assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn test_put_route_works() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::PUT, "/api/v2/items/1").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_delete_route_works() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::DELETE, "/api/v2/items/1").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_multiple_prefixes_isolated() {
    let router = build_router::<TestModule>();

    let r1 = make_request(router.clone(), Method::GET, "/api/test/hello").await;
    assert_eq!(r1.status(), StatusCode::OK);

    let r2 = make_request(router.clone(), Method::GET, "/api/v2/items").await;
    assert_eq!(r2.status(), StatusCode::OK);

    let r3 = make_request(router.clone(), Method::GET, "/health").await;
    assert_eq!(r3.status(), StatusCode::OK);

    let r4 = make_request(router.clone(), Method::GET, "/api/test/items").await;
    assert_eq!(r4.status(), StatusCode::NOT_FOUND);
    let r5 = make_request(router.clone(), Method::GET, "/api/v2/hello").await;
    assert_eq!(r5.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_post_route_works() {
    let router = build_router::<TestModule>();
    let resp = make_request(router, Method::POST, "/data").await;
    assert_eq!(resp.status(), StatusCode::OK);
}
