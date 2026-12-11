use crate::provider::oka::backend::l2::L2CacheBackendConfig::{self, Filesystem};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug)]

/// MokaCacheBackendConfigBuilder
pub struct FilesytemCacheBackendConfigBuilder {
    base_dir: PathBuf,
}

impl FilesytemCacheBackendConfigBuilder {
    /// Allow set max items this cache can hold
    pub fn base_dir(mut self, base_dir: impl Into<PathBuf>) -> Self {
        self.base_dir = base_dir.into();
        self
    }

    /// Build a new cache
    pub fn build(self) -> FilesytemCacheBackendConfig {
        FilesytemCacheBackendConfig {
            base_dir: self.base_dir,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// MokaCacheBackendConfig
pub struct FilesytemCacheBackendConfig {
    base_dir: PathBuf,
}

impl Default for FilesytemCacheBackendConfig {
    fn default() -> Self {
        FilesytemCacheBackendConfig {
            base_dir: "/tmp".into(),
        }
    }
}

impl From<FilesytemCacheBackendConfig> for L2CacheBackendConfig {
    fn from(config: FilesytemCacheBackendConfig) -> L2CacheBackendConfig {
        Filesystem(config)
    }
}

impl FilesytemCacheBackendConfig {
    /// Create a new cache backend config builder
    pub fn builder() -> FilesytemCacheBackendConfigBuilder {
        FilesytemCacheBackendConfigBuilder {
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
impl vetis::cache::L2CacheBackendConfig for FilesytemCacheBackendConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::cache::L2CacheBackendConfig> {
        Box::new(self.clone())
    }
}
