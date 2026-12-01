use crate::provider::oka::{
    backend::{l1::L1CacheBackendConfig, l2::L2CacheBackendConfig},
    response::CachedResponse,
};
use human_units::{Duration, Size};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};
use vetis::{
    Context, Request, Response, Str, ToCompactString as _, VetisCache, VetisFutureResult,
    VetisResult,
    cache::{Cache, CacheConfig, ToL1CacheBackend, ToL2CacheBackend as _},
    errors::VetisError,
    matcher::{Matcher, MatcherConfig},
};

pub(crate) mod backend;
pub(crate) mod response;

/// Builder for creating `CacheHookConfig` instances.
pub struct OkaCacheConfigBuilder {
    matcher: Option<Box<dyn MatcherConfig>>,
    ttl: Duration,
    max_body_size: Size,
    status_ttl: Option<HashMap<Str, Duration>>,
    l1_backend: Option<L1CacheBackendConfig>,
    l2_backend: Option<L2CacheBackendConfig>,
}

impl OkaCacheConfigBuilder {
    /// Allow set a matcher
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn matcher<M>(mut self, matcher: M) -> Self
    where
        M: MatcherConfig + 'static,
    {
        self.matcher = Some(Box::new(matcher));
        self
    }

    /// Allow set a global ttl
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn ttl(mut self, ttl: impl Into<Duration>) -> Self {
        self.ttl = ttl.into();
        self
    }

    /// Allow set a max max body size
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn max_body_size(mut self, max_size: impl Into<Size>) -> Self {
        self.max_body_size = max_size.into();
        self
    }

    /// Allow add per status ttl
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn add_status_tll(mut self, code: &str, duration: Duration) -> Self {
        match self.status_ttl {
            None => {
                let mut status_ttl_map = HashMap::new();
                status_ttl_map.insert(code.to_compact_string(), duration);
                self.status_ttl = Some(status_ttl_map);
            }
            Some(ref mut status_ttl_map) => {
                status_ttl_map.insert(code.to_compact_string(), duration);
            }
        }
        self
    }

    /// Allow set a l1 cache backend
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn add_l1_backend(mut self, config: impl Into<L1CacheBackendConfig>) -> Self {
        self.l1_backend = Some(config.into());
        self
    }

    /// Allow set a l2 cache backend
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn add_l2_backend(mut self, config: impl Into<L2CacheBackendConfig>) -> Self {
        self.l2_backend = Some(config.into());
        self
    }

    /// Build the `CacheHookConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<CacheHookConfig>` - The `CacheHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<OkaCacheConfig> {
        let Some(l1_backend) = self.l1_backend else {
            return Err(VetisError::cache("Missing L1 cache configuration"));
        };

        let Some(l2_backend) = self.l2_backend else {
            return Err(VetisError::cache("Missing L2 cache configuration"));
        };

        Ok(OkaCacheConfig {
            matcher: self.matcher,
            ttl: self.ttl,
            max_body_size: self.max_body_size,
            status_ttl: self.status_ttl,
            l1_backend,
            l2_backend,
        })
    }
}

/// Configuration for webserver cache.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct OkaCacheConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    ttl: Duration,
    max_body_size: Size,
    status_ttl: Option<HashMap<Str, Duration>>,
    l1_backend: L1CacheBackendConfig,
    l2_backend: L2CacheBackendConfig,
}

impl OkaCacheConfig {
    /// Return cache default ttl
    pub fn ttl(&self) -> Duration {
        self.ttl
    }

    /// Return mutable cache default ttl
    pub fn ttl_mut(&mut self) -> &mut Duration {
        &mut self.ttl
    }

    /// Return max body size
    pub fn max_body_size(&self) -> u64 {
        *self.max_body_size
    }

    /// Return mutable max body size
    pub fn max_body_size_mut(&mut self) -> &mut Size {
        &mut self.max_body_size
    }

    /// Return ttl overide by status
    pub fn status_ttl(&self) -> Option<&HashMap<Str, Duration>> {
        self.status_ttl
            .as_ref()
    }

    /// Return mutable ttl overide by status
    pub fn status_ttl_mut(&mut self) -> &mut Option<HashMap<Str, Duration>> {
        &mut self.status_ttl
    }

    /// Returns l1 cache backend configuration
    pub fn l1_backend(&self) -> &L1CacheBackendConfig {
        &self.l1_backend
    }

    /// Returns mutable l1 cache backend configuration
    pub fn l1_backend_mut(&mut self) -> &mut L1CacheBackendConfig {
        &mut self.l1_backend
    }

    /// Returns l2 cache backend configuration
    pub fn l2_backend(&self) -> &L2CacheBackendConfig {
        &self.l2_backend
    }

    /// Returns mutable l2 cache backend configuration
    pub fn l2_backend_mut(&mut self) -> &mut L2CacheBackendConfig {
        &mut self.l2_backend
    }

    /// Allow create a new `OkaCacheConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `OkaCacheConfigBuilder` - The builder.
    pub fn builder() -> OkaCacheConfigBuilder {
        OkaCacheConfigBuilder {
            matcher: None,
            ttl: Duration(std::time::Duration::from_secs(300)),
            max_body_size: "50m"
                .parse::<Size>()
                .expect("Invalid size"),
            status_ttl: None,
            l1_backend: None,
            l2_backend: None,
        }
    }
}

#[typetag::serde(name = "oka")]
impl CacheConfig for OkaCacheConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher
            .as_ref()
            .map(|m| m.as_ref())
    }

    fn boxed_clone(&self) -> Box<dyn CacheConfig> {
        Box::new(self.clone())
    }

    fn boxed_cache(&self) -> Box<dyn VetisCache> {
        Box::new(OkaCache::new(self.clone()))
    }
}

/// Cache provider using oka crate
pub struct OkaCache {
    matcher: Option<Box<dyn Matcher>>,
    config: OkaCacheConfig,
    inner: Option<oka::Cache<CachedResponse>>,
}

unsafe impl Send for OkaCache {}
unsafe impl Sync for OkaCache {}

impl OkaCache {
    /// Create a new cache with provided configuration
    ///
    /// # Arguments
    ///
    /// * `config` - The configuration for cache provider
    ///
    /// # Returns
    ///
    /// * `OkaCache` - The cache provider
    pub fn new(config: OkaCacheConfig) -> OkaCache {
        OkaCache { matcher: None, config, inner: None }
    }

    /// Return cache config
    ///
    /// # Returns
    ///
    /// * `&OkaCacheConfig` - The cache configuration
    pub fn config(&self) -> &OkaCacheConfig {
        &self.config
    }

    /// Return mutable cache config
    ///
    /// # Returns
    ///
    /// * `&mut OkaCacheConfig` - The mutable cache configuration
    pub fn config_mut(&mut self) -> &mut OkaCacheConfig {
        &mut self.config
    }

    fn hash_uri(&self, request: &Request) -> String {
        let digest = md5::compute(
            request
                .uri()
                .to_string(),
        );
        format!("{:x}", digest)
    }
}

impl Cache for OkaCache {
    fn init<'a>(&'a mut self) -> VetisFutureResult<'a, ()> {
        let future = async move {
            let matcher = self
                .config
                .matcher()
                .map(|matcher_config| matcher_config.boxed_matcher());
            self.matcher = matcher;

            let ttl = self.config.ttl();
            let l1_backend = self
                .config
                .l1_backend()
                .to_l1_backend()
                .await?;
            let l2_backend = self
                .config
                .l2_backend()
                .to_l2_backend()
                .await?;

            let cache = oka::Cache::new(Arc::new(l1_backend), Arc::new(l2_backend), *ttl);

            self.inner = Some(cache);

            Ok(())
        };

        Box::pin(future)
    }

    fn has_matches(&self, context: &Context) -> bool {
        if let Some(matcher) = &self.matcher { matcher.is_match(context) } else { true }
    }

    fn lookup<'a>(&'a self, request: &'a Request) -> VetisFutureResult<'a, Option<Response>> {
        let future = async move {
            if let Some(cache) = &self.inner
                && let Ok(Some(cached_response)) = cache
                    .get(&self.hash_uri(request))
                    .await
            {
                Ok(Some(cached_response.into()))
            } else {
                Ok(None)
            }
        };
        Box::pin(future)
    }

    fn store<'a>(
        &'a self,
        request: &'a Request,
        response: Response,
    ) -> VetisFutureResult<'a, Response> {
        let future = async move {
            let cached_response = CachedResponse::try_from(response)?;
            if let Some(cache) = &self.inner {
                cache
                    .set(&self.hash_uri(request), cached_response.clone())
                    .await
                    .map_err(|e| VetisError::cache(e.to_string()))?;
                Ok(cached_response.into())
            } else {
                Err(VetisError::cache("Cache not ready"))
            }
        };
        Box::pin(future)
    }
}
