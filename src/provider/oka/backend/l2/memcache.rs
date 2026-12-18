use crate::provider::oka::backend::l2::L2CacheBackendConfig::{self, Memcache};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
/// MemCacheBackendConfigBuilder
pub struct MemCacheBackendConfigBuilder {
    url: String,
}

impl MemCacheBackendConfigBuilder {
    /// Allow set connection url
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Build a new cache
    pub fn build(self) -> MemCacheBackendConfig {
        MemCacheBackendConfig { url: self.url }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// MemCacheBackendConfig
pub struct MemCacheBackendConfig {
    url: String,
}

impl Default for MemCacheBackendConfig {
    fn default() -> Self {
        MemCacheBackendConfig {
            url: "localhost:11211".into(),
        }
    }
}

impl From<MemCacheBackendConfig> for L2CacheBackendConfig {
    fn from(config: MemCacheBackendConfig) -> L2CacheBackendConfig {
        Memcache(config)
    }
}

impl MemCacheBackendConfig {
    /// Create a new cache backend config builder
    pub fn builder() -> MemCacheBackendConfigBuilder {
        MemCacheBackendConfigBuilder {
            url: "localhost:11211".into(),
        }
    }

    /// Return max item this cache can hold
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Return mutable reference to base directory for this cache
    pub fn url_mut(&mut self) -> &mut str {
        &mut self.url
    }
}

#[typetag::serde(name = "memcache")]
impl vetis::cache::L2CacheBackendConfig for MemCacheBackendConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::cache::L2CacheBackendConfig> {
        Box::new(self.clone())
    }
}
