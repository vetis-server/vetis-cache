use crate::provider::oka::backend::l2::L2CacheBackendConfig::{self, Filesystem};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug)]

/// MokaCacheBackendConfigBuilder
pub struct FilesystemCacheBackendConfigBuilder {
    base_dir: PathBuf,
}

impl FilesystemCacheBackendConfigBuilder {
    /// Allow set max items this cache can hold
    pub fn base_dir(mut self, base_dir: impl Into<PathBuf>) -> Self {
        self.base_dir = base_dir.into();
        self
    }

    /// Build a new cache
    pub fn build(self) -> FilesystemCacheBackendConfig {
        FilesystemCacheBackendConfig {
            base_dir: self.base_dir,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// MokaCacheBackendConfig
pub struct FilesystemCacheBackendConfig {
    base_dir: PathBuf,
}

impl Default for FilesystemCacheBackendConfig {
    fn default() -> Self {
        FilesystemCacheBackendConfig {
            base_dir: "/tmp".into(),
        }
    }
}

impl From<FilesystemCacheBackendConfig> for L2CacheBackendConfig {
    fn from(config: FilesystemCacheBackendConfig) -> L2CacheBackendConfig {
        Filesystem(config)
    }
}

impl FilesystemCacheBackendConfig {
    /// Create a new cache backend config builder
    pub fn builder() -> FilesystemCacheBackendConfigBuilder {
        FilesystemCacheBackendConfigBuilder {
            base_dir: "/tmp".into(),
        }
    }

    /// Return max item this cache can hold
    pub fn base_dir(&self) -> &PathBuf {
        &self.base_dir
    }

    /// Return mutable reference to base directory for this cache
    pub fn base_dir_mut(&mut self) -> &mut PathBuf {
        &mut self.base_dir
    }
}

#[typetag::serde(name = "filesystem")]
impl vetis::cache::L2CacheBackendConfig for FilesystemCacheBackendConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::cache::L2CacheBackendConfig> {
        Box::new(self.clone())
    }
}
