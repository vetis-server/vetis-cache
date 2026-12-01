use crate::provider::{
    FilesytemCacheBackendConfig, MokaCacheBackendConfig, OkaCache, OkaCacheConfig,
};
use bytes::Bytes;
use http::StatusCode;
use hyper_body_utils::HttpBody;
use std::time::Duration;
use tokio::time::sleep;
use vetis::{Response, VetisTestResult, cache::Cache as _};

#[tokio::test]
async fn test_can_store_cache() -> VetisTestResult<()> {
    let config = OkaCacheConfig::builder()
        .add_l1_backend(MokaCacheBackendConfig::default())
        .add_l2_backend(FilesytemCacheBackendConfig::default())
        .ttl(Duration::from_mins(7))
        .build()?;
    let mut cache = OkaCache::new(config);
    cache.init().await?;

    let http_request = http::request::Request::builder()
        .uri("https://www.google.com")
        .body(hyper_body_utils::HttpBody::empty())?;

    let vetis_request = vetis::request::Request::new(http_request);
    let vetis_response = Response::builder().text("text");

    cache
        .store(&vetis_request, vetis_response)
        .await?;

    Ok(())
}

#[tokio::test]
async fn test_can_lookup_cache() -> VetisTestResult<()> {
    let config = OkaCacheConfig::builder()
        .add_l1_backend(MokaCacheBackendConfig::default())
        .add_l2_backend(FilesytemCacheBackendConfig::default())
        .ttl(Duration::from_secs(7))
        .build()?;
    let mut cache = OkaCache::new(config);
    cache.init().await?;

    let http_request = http::request::Request::builder()
        .uri("https://www.google.com?q=brazil")
        .body(hyper_body_utils::HttpBody::empty())?;

    let vetis_request = vetis::request::Request::new(http_request);
    let vetis_response = Response::builder()
        .status(StatusCode::OK)
        .text("text");

    cache
        .store(&vetis_request, vetis_response)
        .await?;

    let response = cache
        .lookup(&vetis_request)
        .await?;

    assert!(response.is_some());
    let response = response
        .unwrap()
        .into_inner();
    assert_eq!(response.status(), StatusCode::OK);
    if let HttpBody::Standard(content) = response.body() {
        assert_eq!(
            content
                .clone()
                .into_inner(),
            Some(Bytes::from_static(b"text"))
        );
    }

    Ok(())
}

#[tokio::test]
async fn test_can_lookup_cache_l1_expired() -> VetisTestResult<()> {
    let config = OkaCacheConfig::builder()
        .add_l1_backend(
            MokaCacheBackendConfig::builder()
                .max_items(2)
                .ttl(Duration::from_secs(2))
                .build(),
        )
        .add_l2_backend(FilesytemCacheBackendConfig::default())
        .ttl(Duration::from_secs(10))
        .build()?;
    let mut cache = OkaCache::new(config);
    cache.init().await?;

    let http_request = http::request::Request::builder()
        .uri("https://www.google.com?q=italy")
        .body(hyper_body_utils::HttpBody::empty())?;

    let vetis_request = vetis::request::Request::new(http_request);
    let vetis_response = Response::builder()
        .status(StatusCode::OK)
        .text("text");

    cache
        .store(&vetis_request, vetis_response)
        .await?;

    sleep(Duration::from_secs(3)).await;

    let response = cache
        .lookup(&vetis_request)
        .await?;

    assert!(response.is_some());
    let response = response
        .unwrap()
        .into_inner();
    assert_eq!(response.status(), StatusCode::OK);
    if let HttpBody::Standard(content) = response.body() {
        assert_eq!(
            content
                .clone()
                .into_inner(),
            Some(Bytes::from_static(b"text"))
        );
    }

    Ok(())
}

#[tokio::test]
async fn test_can_lookup_cache_all_expired() -> VetisTestResult<()> {
    let config = OkaCacheConfig::builder()
        .add_l1_backend(
            MokaCacheBackendConfig::builder()
                .max_items(2)
                .ttl(Duration::from_secs(2))
                .build(),
        )
        .add_l2_backend(FilesytemCacheBackendConfig::default())
        .ttl(Duration::from_secs(5))
        .build()?;
    let mut cache = OkaCache::new(config);
    cache.init().await?;

    let http_request = http::request::Request::builder()
        .uri("https://www.google.com?q=japan")
        .body(HttpBody::empty())?;

    let vetis_request = vetis::request::Request::new(http_request);
    let vetis_response = Response::builder()
        .status(StatusCode::OK)
        .text("text");

    cache
        .store(&vetis_request, vetis_response)
        .await?;

    sleep(Duration::from_secs(7)).await;

    let response = cache
        .lookup(&vetis_request)
        .await?;

    assert!(response.is_none());

    Ok(())
}
