use http::{HeaderMap, StatusCode};
use oka::SharedValue;
use serde::{Deserialize, Serialize};
use vetis::{Response, errors::VetisError};

#[derive(Serialize, Deserialize)]
pub struct CachedResponse {
    #[serde(with = "http_serde_ext::status_code")]
    status: StatusCode,
    #[serde(with = "http_serde_ext::header_map")]
    headers: HeaderMap,
    body: Vec<u8>,
}

impl SharedValue for CachedResponse {}

impl Clone for CachedResponse {
    fn clone(&self) -> Self {
        Self {
            status: self.status,
            headers: self.headers.clone(),
            body: self.body.clone(),
        }
    }
}

impl TryFrom<Response> for CachedResponse {
    type Error = VetisError;
    fn try_from(value: Response) -> Result<Self, Self::Error> {
        let inner = value.into_inner();
        let (parts, body) = inner.into_parts();
        Ok(Self {
            status: parts.status,
            headers: parts.headers,
            body: body
                .try_into()
                .map_err(|e: std::io::Error| VetisError::cache(e.to_string()))?,
        })
    }
}

impl From<CachedResponse> for Response {
    fn from(value: CachedResponse) -> Self {
        Response::builder()
            .status(value.status)
            .body(value.body.into())
    }
}
