use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub app: AppConfig,
    pub database: Option<DatabaseConfig>,
    pub cache: Option<CacheConfig>,
    pub auth: Option<AuthConfig>,
    pub custom: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub version: String,
    pub env: String,
    pub port: u16,
    pub host: String,
    pub debug: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub pool_size: Option<u32>,
    pub timeout: Option<u64>,
    pub ssl: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub provider: String,
    pub ttl: Option<u64>,
    pub host: Option<String>,
    pub port: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration: Option<i64>,
    pub refresh_token_expiration: Option<i64>,
    pub oauth_providers: Option<HashMap<String, OAuthProvider>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthProvider {
    pub client_id: String,
    pub client_secret: String,
    pub scopes: Vec<String>,
}

impl Config {
    pub fn from_env() -> Self {
        let env_mode = std::env::var("NODE_ENV").unwrap_or_else(|_| "development".to_string());
        let port = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(3000);
        let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());

        Self {
            app: AppConfig {
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "Nouter App".to_string()),
                version: std::env::var("APP_VERSION").unwrap_or_else(|_| "1.0.0".to_string()),
                env: env_mode.clone(),
                port,
                host,
                debug: env_mode != "production",
            },
            database: Self::load_database_config(),
            cache: Self::load_cache_config(),
            auth: Self::load_auth_config(),
            custom: HashMap::new(),
        }
    }

    pub fn from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    fn load_database_config() -> Option<DatabaseConfig> {
        std::env::var("DATABASE_URL").ok().map(|url| DatabaseConfig {
            url,
            pool_size: std::env::var("DATABASE_POOL_SIZE")
                .ok()
                .and_then(|s| s.parse().ok()),
            timeout: std::env::var("DATABASE_TIMEOUT")
                .ok()
                .and_then(|s| s.parse().ok()),
            ssl: std::env::var("DATABASE_SSL")
                .ok()
                .map(|s| s == "true"),
        })
    }

    fn load_cache_config() -> Option<CacheConfig> {
        std::env::var("CACHE_PROVIDER").ok().map(|provider| CacheConfig {
            provider,
            ttl: std::env::var("CACHE_TTL")
                .ok()
                .and_then(|s| s.parse().ok()),
            host: std::env::var("CACHE_HOST").ok(),
            port: std::env::var("CACHE_PORT")
                .ok()
                .and_then(|s| s.parse().ok()),
        })
    }

    fn load_auth_config() -> Option<AuthConfig> {
        std::env::var("JWT_SECRET").ok().map(|jwt_secret| AuthConfig {
            jwt_secret,
            jwt_expiration: std::env::var("JWT_EXPIRATION")
                .ok()
                .and_then(|s| s.parse().ok()),
            refresh_token_expiration: std::env::var("REFRESH_TOKEN_EXPIRATION")
                .ok()
                .and_then(|s| s.parse().ok()),
            oauth_providers: None,
        })
    }

    pub fn is_production(&self) -> bool {
        self.app.env == "production"
    }

    pub fn is_development(&self) -> bool {
        self.app.env == "development"
    }
}

pub struct ConfigService(pub Arc<Config>);

impl ConfigService {
    pub fn new(config: Config) -> Self {
        Self(Arc::new(config))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_from_env() {
        let config = Config::from_env();
        assert!(!config.app.name.is_empty());
    }
}
