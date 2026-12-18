use crate::provider::oka::backend::l2::L2CacheBackendConfig::{self, Redis};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
/// RedisCacheBackendConfigBuilder
pub struct RedisCacheBackendConfigBuilder {
    url: String,
}

impl RedisCacheBackendConfigBuilder {
    /// Allow set connection url
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Build a new cache
    pub fn build(self) -> RedisCacheBackendConfig {
        RedisCacheBackendConfig { url: self.url }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// RedisCacheBackendConfig
pub struct RedisCacheBackendConfig {
    url: String,
}

impl Default for RedisCacheBackendConfig {
    fn default() -> Self {
        RedisCacheBackendConfig {
            url: "localhost:6379".into(),
        }
    }
}

impl From<RedisCacheBackendConfig> for L2CacheBackendConfig {
    fn from(config: RedisCacheBackendConfig) -> L2CacheBackendConfig {
        Redis(config)
    }
}

impl RedisCacheBackendConfig {
    /// Create a new cache backend config builder
    pub fn builder() -> RedisCacheBackendConfigBuilder {
        RedisCacheBackendConfigBuilder {
            url: "localhost:6379".into(),
        }
    }

    /// Return connection url
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Return mutable reference to connection url for this cache
    pub fn url_mut(&mut self) -> &mut str {
        &mut self.url
    }
}

#[typetag::serde(name = "filesystem")]
impl vetis::cache::L2CacheBackendConfig for RedisCacheBackendConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::cache::L2CacheBackendConfig> {
        Box::new(self.clone())
    }
}
