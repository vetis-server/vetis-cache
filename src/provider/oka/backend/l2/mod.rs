use crate::provider::oka::backend::l2::fs::FilesytemCacheBackendConfig;
use oka::{CacheBackend, CacheFutureResult, backend::FileSystemBackend};
use serde::{Deserialize, Serialize};
use std::{fmt::Debug, time::Duration};
use vetis::{ToCompactString, VetisFutureResult, cache::ToL2CacheBackend, errors::VetisError};

pub(crate) mod fs;

#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "engine", rename_all = "snake_case")]
pub enum L2CacheBackendConfig {
    Filesystem(FilesytemCacheBackendConfig),
}

impl Debug for L2CacheBackendConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Filesystem(config) => config.fmt(f),
        }
    }
}

#[typetag::serde]
impl vetis::cache::L2CacheBackendConfig for L2CacheBackendConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::cache::L2CacheBackendConfig> {
        Box::new(self.clone())
    }
}

impl ToL2CacheBackend for L2CacheBackendConfig {
    type L2CacheBackend = ExternalL2CacheBackend;

    fn to_l2_backend<'a>(&'a self) -> VetisFutureResult<'a, Self::L2CacheBackend> {
        let future = async move {
            let external_backend = match self {
                L2CacheBackendConfig::Filesystem(config) => {
                    let backend = FileSystemBackend::new(config.base_dir())
                        .await
                        .map_err(|e| VetisError::cache(e.to_compact_string()))?;
                    ExternalL2CacheBackend::Filesystem(backend)
                }
            };
            Ok::<Self::L2CacheBackend, VetisError>(external_backend)
        };
        Box::pin(future)
    }
}

pub enum ExternalL2CacheBackend {
    Filesystem(FileSystemBackend),
}

unsafe impl Send for ExternalL2CacheBackend {}
unsafe impl Sync for ExternalL2CacheBackend {}

impl oka::L2CacheBackend for ExternalL2CacheBackend {}

impl CacheBackend for ExternalL2CacheBackend {
    fn get<'a>(&'a self, key: &'a str) -> CacheFutureResult<'a, Option<Vec<u8>>> {
        let future = async move {
            match self {
                Self::Filesystem(backend) => {
                    backend
                        .get(key)
                        .await
                }
            }
        };

        Box::pin(future)
    }

    fn set<'a>(
        &'a self,
        key: &'a str,
        value: &'a [u8],
        _ttl: Duration,
    ) -> CacheFutureResult<'a, ()> {
        let future = async move {
            match self {
                Self::Filesystem(backend) => {
                    backend
                        .set(key, value, _ttl)
                        .await
                }
            }
        };

        Box::pin(future)
    }

    fn delete<'a>(&'a self, key: &'a str) -> CacheFutureResult<'a, ()> {
        let future = async move {
            match self {
                Self::Filesystem(backend) => {
                    backend
                        .delete(key)
                        .await
                }
            }
        };

        Box::pin(future)
    }
}
