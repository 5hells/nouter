use async_trait::async_trait;
use std::sync::Arc;

#[async_trait]
pub trait Service: Send + Sync {
    async fn on_init(&self) -> Result<(), String>;
    async fn on_destroy(&self) -> Result<(), String>;
}

#[async_trait]
pub trait Logger: Send + Sync {
    fn log(&self, message: &str);
    fn error(&self, message: &str);
    fn warn(&self, message: &str);
    fn debug(&self, message: &str);
}

#[derive(Clone)]
pub struct DefaultLogger;

#[async_trait]
impl Logger for DefaultLogger {
    fn log(&self, _message: &str) {
    }

    fn error(&self, _message: &str) {
    }

    fn warn(&self, _message: &str) {
    }

    fn debug(&self, _message: &str) {
    }
}

#[async_trait]
pub trait CacheService: Send + Sync {
    async fn get(&self, key: &str) -> Option<String>;
    async fn set(&self, key: &str, value: String, ttl: Option<u64>) -> Result<(), String>;
    async fn delete(&self, key: &str) -> Result<(), String>;
    async fn clear(&self) -> Result<(), String>;
}

pub struct InMemoryCache {
    store: std::sync::Arc<
        tokio::sync::RwLock<std::collections::HashMap<String, (String, Option<i64>)>>,
    >,
}

impl InMemoryCache {
    pub fn new() -> Self {
        Self {
            store: std::sync::Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        }
    }
}

#[async_trait]
impl CacheService for InMemoryCache {
    async fn get(&self, key: &str) -> Option<String> {
        let store = self.store.read().await;
        store.get(key).map(|(v, _)| v.clone())
    }

    async fn set(&self, key: &str, value: String, ttl: Option<u64>) -> Result<(), String> {
        let mut store = self.store.write().await;
        let expiry = ttl.map(|t| chrono::Utc::now().timestamp() + t as i64);
        store.insert(key.to_string(), (value, expiry));
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<(), String> {
        let mut store = self.store.write().await;
        store.remove(key);
        Ok(())
    }

    async fn clear(&self) -> Result<(), String> {
        let mut store = self.store.write().await;
        store.clear();
        Ok(())
    }
}

impl Default for InMemoryCache {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub struct EventEmitter {
    listeners: Arc<
        tokio::sync::RwLock<
            std::collections::HashMap<String, Vec<Arc<dyn Fn(serde_json::Value) + Send + Sync>>>,
        >,
    >,
}

impl EventEmitter {
    pub fn new() -> Self {
        Self {
            listeners: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        }
    }

    pub async fn on<F>(&self, event: &str, handler: F)
    where
        F: Fn(serde_json::Value) + Send + Sync + 'static,
    {
        let mut listeners = self.listeners.write().await;
        listeners
            .entry(event.to_string())
            .or_insert_with(Vec::new)
            .push(Arc::new(handler));
    }

    pub async fn emit(&self, event: &str, data: serde_json::Value) {
        if let Some(handlers) = self.listeners.read().await.get(event) {
            for handler in handlers.iter() {
                handler(data.clone());
            }
        }
    }
}

impl Default for EventEmitter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
pub trait HealthCheck: Send + Sync {
    async fn check(&self) -> HealthStatus;
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct HealthStatus {
    pub status: String,
    pub timestamp: i64,
    pub uptime: u64,
    pub checks: std::collections::HashMap<String, HealthCheckResult>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct HealthCheckResult {
    pub status: String,
    pub details: Option<String>,
}

#[derive(Clone)]
pub struct DefaultHealthCheck;

#[async_trait]
impl HealthCheck for DefaultHealthCheck {
    async fn check(&self) -> HealthStatus {
        HealthStatus {
            status: "ok".to_string(),
            timestamp: chrono::Utc::now().timestamp(),
            uptime: 0,
            checks: std::collections::HashMap::new(),
        }
    }
}
