use axum::http::{HeaderValue, Method};
use tower_http::cors::{CorsLayer, AllowOrigin, AllowMethods, AllowHeaders, ExposeHeaders};

fn origin_matches_pattern(origin: &str, pattern: &str) -> bool {
    if pattern.starts_with("https://*.") {
        let suffix = &pattern[9..];
        origin.starts_with("https://") && origin[8..].ends_with(suffix)
    } else if pattern.starts_with("http://*.") {
        let suffix = &pattern[8..];
        origin.starts_with("http://") && origin[7..].ends_with(suffix)
    } else {
        origin == pattern
    }
}

fn is_allowed_origin(origin: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|p| origin_matches_pattern(origin, p))
}

#[derive(Debug, Clone)]
pub struct CorsOptions {
    pub allow_origins: Vec<String>,
    pub allow_methods: Vec<Method>,
    pub allow_headers: Vec<String>,
    pub expose_headers: Vec<String>,
    pub allow_credentials: bool,
    pub max_age_secs: u32,
}

impl CorsOptions {
    pub fn builder() -> CorsOptionsBuilder {
        CorsOptionsBuilder::default()
    }

    pub fn into_layer(self) -> CorsLayer {
        let mut layer = CorsLayer::new();

        if !self.allow_origins.is_empty() {
            let has_wildcards = self.allow_origins.iter().any(|o| o.contains('*'));
            if has_wildcards {
                let patterns = self.allow_origins.clone();
                layer = layer.allow_origin(AllowOrigin::predicate(move |origin: &HeaderValue, _| {
                    if let Ok(origin_str) = origin.to_str() {
                        is_allowed_origin(origin_str, &patterns)
                    } else {
                        false
                    }
                }));
            } else {
                let origins: Vec<_> = self.allow_origins.iter()
                    .filter_map(|o| o.parse().ok())
                    .collect();
                layer = layer.allow_origin(AllowOrigin::list(origins));
            }
        } else {
            layer = layer.allow_origin(AllowOrigin::mirror_request());
        }

        if !self.allow_methods.is_empty() {
            layer = layer.allow_methods(AllowMethods::list(self.allow_methods));
        }

        if !self.allow_headers.is_empty() {
            let headers: Vec<_> = self.allow_headers.iter()
                .filter_map(|h| h.parse().ok())
                .collect();
            layer = layer.allow_headers(AllowHeaders::list(headers));
        }

        if self.allow_credentials {
            layer = layer.allow_credentials(true);
        }

        if !self.expose_headers.is_empty() {
            let headers: Vec<_> = self.expose_headers.iter()
                .filter_map(|h| h.parse().ok())
                .collect();
            layer = layer.expose_headers(ExposeHeaders::list(headers));
        }

        if self.max_age_secs > 0 {
            layer = layer.max_age(std::time::Duration::from_secs(self.max_age_secs as u64));
        }

        layer
    }
}

#[derive(Default)]
pub struct CorsOptionsBuilder {
    allow_origins: Vec<String>,
    allow_methods: Vec<Method>,
    allow_headers: Vec<String>,
    expose_headers: Vec<String>,
    allow_credentials: bool,
    max_age_secs: u32,
}

impl CorsOptionsBuilder {
    pub fn allow_origins(mut self, origins: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allow_origins.extend(origins.into_iter().map(|s| s.into()));
        self
    }

    pub fn allow_methods(mut self, methods: impl IntoIterator<Item = impl Into<CorsMethod>>) -> Self {
        self.allow_methods.extend(methods.into_iter().filter_map(|m| m.into().0));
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

    pub fn max_age_secs(mut self, secs: u32) -> Self {
        self.max_age_secs = secs;
        self
    }

    pub fn expose_headers(mut self, headers: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expose_headers.extend(headers.into_iter().map(|s| s.into()));
        self
    }

    pub fn build(self) -> CorsOptions {
        CorsOptions {
            allow_origins: self.allow_origins,
            allow_methods: self.allow_methods,
            allow_headers: self.allow_headers,
            expose_headers: self.expose_headers,
            allow_credentials: self.allow_credentials,
            max_age_secs: self.max_age_secs,
        }
    }
}

pub struct CorsMethod(pub Option<Method>);

impl From<&str> for CorsMethod {
    fn from(s: &str) -> Self {
        let method = match s.to_uppercase().as_str() {
            "GET" => Some(Method::GET),
            "POST" => Some(Method::POST),
            "PUT" => Some(Method::PUT),
            "DELETE" => Some(Method::DELETE),
            "PATCH" => Some(Method::PATCH),
            "HEAD" => Some(Method::HEAD),
            "OPTIONS" => Some(Method::OPTIONS),
            _ => None,
        };
        CorsMethod(method)
    }
}

impl From<Method> for CorsMethod {
    fn from(m: Method) -> Self {
        CorsMethod(Some(m))
    }
}
