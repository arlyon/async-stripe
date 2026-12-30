use std::sync::Arc;

use bytes::Bytes;
use reqwest::{Client, Method, Request, Response, header::HeaderValue};

use super::{PreparedRequest, ResponseHead, StripeMethod, Transport};
use crate::{StripeError, retry};

/// Reqwest with native TLS, no redirects, no implicit retries and no system proxy.
/// Enable `reqwest-blocking` for `build_sync()` outside an async runtime.
///
/// ```
/// # fn example(secret: String) -> Result<(), stripe::StripeError> {
/// let client = stripe::ClientBuilder::new(secret)
///     .transport(stripe::transport::Reqwest::new()?)
///     .request_strategy(stripe::RequestStrategy::Retry(2))
///     .build()?;
/// # Ok(()) }
/// ```
#[derive(Clone, Debug)]
pub struct Reqwest(Client);

impl Reqwest {
    /// Build a dedicated single-exchange client. Prebuilt clients can hide
    /// redirects, retries or additional deadlines, so are not accepted.
    ///
    /// # Errors
    /// Returns a configuration error if the HTTP client cannot be initialized.
    pub fn new() -> Result<Self, StripeError> {
        Client::builder()
            .tls_backend_native()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            // Avoid lower-level stale pooled connection retries.
            .http1_only()
            .pool_max_idle_per_host(0)
            .build()
            .map(Self)
            .map_err(|_| retry::invalid_config("reqwest client"))
    }
}

fn transport_error(error: reqwest::Error) -> StripeError {
    StripeError::ClientError(error.without_url().to_string())
}

impl Transport for Reqwest {
    type Request = Arc<Request>;
    type Body = Response;
    type Error = StripeError;

    fn prepare(&self, plan: &PreparedRequest<'_>) -> Result<Self::Request, StripeError> {
        let method = match plan.method() {
            StripeMethod::Get => Method::GET,
            StripeMethod::Post => Method::POST,
            StripeMethod::Delete => Method::DELETE,
        };
        tracing::Span::current().record("method", method.as_str());
        let mut request = self.0.request(method, plan.url());
        for (name, value) in plan.headers() {
            let mut header =
                HeaderValue::from_str(value).map_err(|_| retry::invalid_config(name))?;
            header.set_sensitive(matches!(name, "authorization" | "idempotency-key"));
            request = request.header(name, header);
        }
        if let Some(body) = plan.body() {
            request = request.body(body.to_owned());
        }
        request.build().map(Arc::new).map_err(|_| retry::invalid_config("url"))
    }

    async fn send(&self, req: Self::Request) -> Result<(ResponseHead, Response), StripeError> {
        let request = req.try_clone().ok_or_else(|| retry::invalid_config("streaming body"))?;
        let response = self.0.execute(request).await.map_err(transport_error)?;
        let fields = response.headers().iter().map(|(k, v)| (k.as_str(), v.as_bytes()));
        Ok((ResponseHead::new(response.status().as_u16(), fields), response))
    }

    async fn read_body(&self, body: Response) -> Result<Bytes, StripeError> {
        body.bytes().await.map_err(transport_error)
    }
}
