use crate::provider::oka::backend::l1::L1CacheBackendConfig::{self, Moka};
use human_units::Duration;
use serde::{Deserialize, Serialize};

/// MokaCacheBackendConfigBuilder
pub struct MokaCacheBackendConfigBuilder {
    max_items: u64,
    ttl: Duration,
}

impl MokaCacheBackendConfigBuilder {
    /// Allow set max items this cache can hold
    pub fn max_items(mut self, max_items: u64) -> Self {
        self.max_items = max_items;
        self
    }

    /// Allow set default ttl for this cache
    pub fn ttl(mut self, duration: impl Into<Duration>) -> Self {
        self.ttl = duration.into();
        self
    }

    /// Build a new cache
    pub fn build(self) -> MokaCacheBackendConfig {
        MokaCacheBackendConfig {
            max_items: self.max_items,
            ttl: self.ttl,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// MokaCacheBackendConfig
pub struct MokaCacheBackendConfig {
    max_items: u64,
    ttl: Duration,
}

impl Default for MokaCacheBackendConfig {
    fn default() -> Self {
        MokaCacheBackendConfig {
            max_items: 10000,
            ttl: Duration(std::time::Duration::from_secs(300)),
        }
    }
}

impl From<MokaCacheBackendConfig> for L1CacheBackendConfig {
    fn from(config: MokaCacheBackendConfig) -> L1CacheBackendConfig {
        Moka(config)
    }
}

impl MokaCacheBackendConfig {
    /// Create a new cache backend config builder
    pub fn builder() -> MokaCacheBackendConfigBuilder {
        MokaCacheBackendConfigBuilder {
            max_items: 10000,
            ttl: Duration(std::time::Duration::from_secs(300)),
        }
    }

    /// Return max item this cache can hold
    pub fn max_items(&self) -> u64 {
        self.max_items
    }

    /// Return mutable reference to max item this cache can hold
    pub fn max_items_mut(&mut self) -> &mut u64 {
        &mut self.max_items
    }

    /// Return default ttl for this cache
    pub fn ttl(&self) -> Duration {
        self.ttl
    }

    /// Return mutable reference to default ttl for this cache
    pub fn ttl_mut(&mut self) -> &mut Duration {
        &mut self.ttl
    }
}
