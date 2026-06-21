use std::net::SocketAddr;
use std::path::Path;

use axum::Router;
use tower_http::services::{ServeDir, ServeFile};
use tokio::signal;

use crate::core::{Module, build_router};
use crate::cors::CorsOptions;

fn spa_fallback(dist_path: &str) -> Router {
    let dist_dir = Path::new(dist_path).to_path_buf();
    let index_path = dist_dir.join("index.html");
    
    if !index_path.exists() {
        return Router::new();
    }

    let serve_dir = ServeDir::new(&dist_dir)
        .not_found_service(ServeFile::new(index_path));
    
    Router::new().fallback_service(serve_dir)
}

pub struct NestApplication {
    router: Router,
    cors: Option<CorsOptions>,
    static_path: Option<String>,
    bind_all: bool,
    session_memory: bool,
}

impl NestApplication {
    pub fn create<M: Module>() -> Self {
        let router = build_router::<M>();

        Self {
            router,
            cors: None,
            static_path: None,
            bind_all: false,
            session_memory: false,
        }
    }

    pub fn bind_all_interfaces(mut self) -> Self {
        self.bind_all = true;
        self
    }

    pub fn use_session_memory(mut self) -> Self {
        self.session_memory = true;
        self
    }

    pub fn enable_cors(mut self, options: CorsOptions) -> Self {
        self.cors = Some(options);
        self
    }

    pub fn serve_static(mut self, prefix: &str, path: &str) -> Self {
        let _ = prefix;
        self.static_path = Some(path.to_string());
        self
    }

    pub async fn listen_graceful(self, port: u16) {
        let addr = if self.bind_all {
            SocketAddr::from(([0, 0, 0, 0], port))
        } else {
            SocketAddr::from(([127, 0, 0, 1], port))
        };

        let mut router = self.router;

        if let Some(cors_opts) = self.cors {
            router = router.layer(cors_opts.into_layer());
        }

        if let Some(ref path) = self.static_path {
            if Path::new(path).exists() {
                router = router.fallback_service(spa_fallback(path));
            }
        }

        let listener = match tokio::net::TcpListener::bind(addr).await {
            Ok(l) => l,
            Err(_e) => {
                return;
            }
        };

        let shutdown_signal = async {
            let ctrl_c = async {
                signal::ctrl_c()
                    .await
                    .expect("failed to install Ctrl+C handler");
            };

            #[cfg(unix)]
            let terminate = async {
                signal::unix::signal(signal::unix::SignalKind::terminate())
                    .expect("failed to install signal handler")
                    .recv()
                    .await;
            };

            #[cfg(not(unix))]
            let terminate = std::future::pending::<()>();

            tokio::select! {
                _ = ctrl_c => {},
                _ = terminate => {},
            }
        };

        axum::serve(listener, router.into_make_service())
            .with_graceful_shutdown(shutdown_signal)
            .await
            .unwrap();
    }

    pub fn into_router(self) -> Router {
        let mut router = self.router;

        if let Some(cors_opts) = self.cors {
            router = router.layer(cors_opts.into_layer());
        }

        if let Some(ref path) = self.static_path {
            if Path::new(path).exists() {
                router = router.fallback_service(spa_fallback(path));
            }
        }

        router
    }
}
