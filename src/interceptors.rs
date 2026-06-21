use axum::body::Body;
use axum::http::Request;
use axum::response::Response;
use std::sync::Arc;

use crate::core::ProviderRegistry;

pub trait Interceptor: Send + Sync + 'static {
    fn construct(registry: &ProviderRegistry) -> Arc<Self>;

    fn intercept(&self, request: Request<Body>, registry: &ProviderRegistry) -> Request<Body>;

    fn intercept_response(&self, response: Response, _registry: &ProviderRegistry) -> Response {
        response
    }
}

pub struct LoggingInterceptor;

impl Interceptor for LoggingInterceptor {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self)
    }

    fn intercept(&self, request: Request<Body>, _registry: &ProviderRegistry) -> Request<Body> {
        request
    }

    fn intercept_response(&self, response: Response, _registry: &ProviderRegistry) -> Response {
        response
    }
}

pub struct TimeoutInterceptor {
    pub timeout_secs: u64,
}

impl TimeoutInterceptor {
    pub fn new(timeout_secs: u64) -> Self {
        Self { timeout_secs }
    }
}

impl Interceptor for TimeoutInterceptor {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self { timeout_secs: 30 })
    }

    fn intercept(&self, request: Request<Body>, _registry: &ProviderRegistry) -> Request<Body> {
        let mut request = request;
        request.extensions_mut().insert(self.timeout_secs);
        request
    }
}

pub struct CacheInterceptor {
    pub ttl_secs: u64,
}

impl CacheInterceptor {
    pub fn new(ttl_secs: u64) -> Self {
        Self { ttl_secs }
    }
}

impl Interceptor for CacheInterceptor {
    fn construct(_registry: &ProviderRegistry) -> Arc<Self> {
        Arc::new(Self { ttl_secs: 60 })
    }

    fn intercept(&self, request: Request<Body>, _registry: &ProviderRegistry) -> Request<Body> {
        request
    }

    fn intercept_response(&self, response: Response, _registry: &ProviderRegistry) -> Response {
        let (mut parts, body) = response.into_parts();
        parts.headers.insert(
            axum::http::header::CACHE_CONTROL,
            format!("public, max-age={}", self.ttl_secs)
                .parse()
                .unwrap(),
        );
        Response::from_parts(parts, body)
    }
}
