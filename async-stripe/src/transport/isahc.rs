use bytes::Bytes;
use isahc::config::{Configurable, RedirectPolicy, VersionNegotiation};
use isahc::http::{HeaderValue, Method};
use isahc::{AsyncBody, AsyncReadResponseExt, HttpClient, Request, Response};

use super::{PreparedRequest, ResponseHead, StripeMethod, Transport};
use crate::{StripeError, retry};

/// Single-exchange libcurl backend. Use with `ClientBuilder::transport` and
/// `build()` or, with the `isahc-blocking` feature, `build_sync()`.
#[derive(Clone, Debug)]
pub struct Isahc(HttpClient);

impl Isahc {
    /// Create an Isahc client without redirects, environment proxies or connection reuse.
    ///
    /// # Errors
    /// Returns a configuration error if libcurl initialization fails.
    pub fn new() -> Result<Self, StripeError> {
        HttpClient::builder()
            .redirect_policy(RedirectPolicy::None)
            .version_negotiation(VersionNegotiation::http11())
            .proxy(None)
            .connection_cache_size(0)
            .build()
            .map(Self)
            .map_err(|_| retry::invalid_config("isahc client"))
    }
}

impl Transport for Isahc {
    type Request = Request<Option<String>>;
    type Body = Response<AsyncBody>;
    type Error = StripeError;

    fn prepare(&self, plan: &PreparedRequest<'_>) -> Result<Self::Request, StripeError> {
        let method = match plan.method() {
            StripeMethod::Get => Method::GET,
            StripeMethod::Post => Method::POST,
            StripeMethod::Delete => Method::DELETE,
        };
        tracing::Span::current().record("method", method.as_str());
        let mut builder = Request::builder().method(method).uri(plan.url());
        for (name, value) in plan.headers() {
            let mut header =
                HeaderValue::from_str(value).map_err(|_| retry::invalid_config(name))?;
            header.set_sensitive(matches!(name, "authorization" | "idempotency-key"));
            builder = builder.header(name, header);
        }
        builder.body(plan.body().map(str::to_owned)).map_err(|_| retry::invalid_config("url"))
    }

    async fn send(
        &self,
        request: Self::Request,
    ) -> Result<(ResponseHead, Self::Body), StripeError> {
        let response = self
            .0
            .send_async(request)
            .await
            .map_err(|error| StripeError::ClientError(error.kind().to_string()))?;
        let headers = response.headers().iter().map(|(k, v)| (k.as_str(), v.as_bytes()));
        Ok((ResponseHead::new(response.status().as_u16(), headers), response))
    }

    async fn read_body(&self, mut response: Self::Body) -> Result<Bytes, StripeError> {
        response
            .bytes()
            .await
            .map(Bytes::from)
            .map_err(|error| StripeError::ClientError(error.kind().to_string()))
    }
}
