use crate::provider::oka::backend::l1::moka::MokaCacheBackendConfig;
use oka::{CacheBackend, CacheFutureResult, backend::MokaBackend};
use serde::{Deserialize, Serialize};
use std::{fmt::Debug, time::Duration};
use vetis::{VetisFutureResult, cache::ToL1CacheBackend, errors::VetisError};

pub(crate) mod moka;

#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "engine", rename_all = "snake_case")]
pub enum L1CacheBackendConfig {
    Moka(MokaCacheBackendConfig),
}

impl Debug for L1CacheBackendConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Moka(config) => config.fmt(f),
        }
    }
}

#[typetag::serde]
impl vetis::cache::L1CacheBackendConfig for L1CacheBackendConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::cache::L1CacheBackendConfig> {
        Box::new(self.clone())
    }
}

impl ToL1CacheBackend for L1CacheBackendConfig {
    type L1CacheBackend = ExternalL1CacheBackend;

    fn to_l1_backend<'a>(&'a self) -> VetisFutureResult<'a, Self::L1CacheBackend> {
        let future = async move {
            let external_backend = match self {
                L1CacheBackendConfig::Moka(config) => {
                    let backend = MokaBackend::new(config.max_items(), *config.ttl());
                    ExternalL1CacheBackend::Moka(backend)
                }
            };
            Ok::<Self::L1CacheBackend, VetisError>(external_backend)
        };

        Box::pin(future)
    }
}

pub enum ExternalL1CacheBackend {
    Moka(MokaBackend),
}

unsafe impl Send for ExternalL1CacheBackend {}
unsafe impl Sync for ExternalL1CacheBackend {}

impl oka::L1CacheBackend for ExternalL1CacheBackend {}

impl CacheBackend for ExternalL1CacheBackend {
    fn get<'a>(&'a self, key: &'a str) -> CacheFutureResult<'a, Option<Vec<u8>>> {
        let future = async move {
            match self {
                Self::Moka(backend) => {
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
        ttl: Duration,
    ) -> CacheFutureResult<'a, ()> {
        let future = async move {
            match self {
                Self::Moka(backend) => {
                    backend
                        .set(key, value, ttl)
                        .await
                }
            }
        };

        Box::pin(future)
    }

    fn delete<'a>(&'a self, key: &'a str) -> CacheFutureResult<'a, ()> {
        let future = async move {
            match self {
                Self::Moka(backend) => {
                    backend
                        .delete(key)
                        .await
                }
            }
        };

        Box::pin(future)
    }
}
