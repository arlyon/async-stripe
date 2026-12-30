use std::sync::Arc;

use http_body_util::{BodyExt, Full};
use hyper::Request;
use hyper::body::Bytes;
use hyper::http::HeaderValue;
use hyper_util::client::legacy::Client as HyperClient;
use hyper_util::rt::TokioExecutor;
use stripe_client_core::response::{ResponseHead, Transport};
use stripe_client_core::{CustomizedStripeRequest, PreparedRequest, RequestConfig, StripeMethod};

use crate::retry::{self, Runtime};
use crate::{ClientBuilder, StripeError};

/// A client for making Stripe API requests.
#[derive(Clone, Debug)]
pub struct Client {
    client: HyperClient<crate::hyper::connector::Connector, Full<Bytes>>,
    config: Arc<RequestConfig>,
}

impl Client {
    pub(crate) fn from_config(config: RequestConfig) -> Self {
        Self {
            client: HyperClient::builder(TokioExecutor::new())
                .retry_canceled_requests(false)
                .pool_max_idle_per_host(0)
                .build(crate::hyper::connector::create()),
            config: Arc::new(config),
        }
    }

    /// Construct a client with the given secret key.
    ///
    /// # Panics
    /// Panics if the secret is invalid as a header value.
    pub fn new(secret_key: impl Into<String>) -> Self {
        ClientBuilder::new(secret_key).build().expect("invalid secret provided")
    }
}

impl stripe_client_core::StripeClient for Client {
    type Err = StripeError;

    #[tracing::instrument(skip_all, fields(method, retry_count))]
    async fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        retry::execute(self, &self.config, input, Runtime::tokio(), "invalid strategy").await
    }
}

impl Transport for Client {
    type Request = Request<Full<Bytes>>;
    type Body = hyper::body::Incoming;
    type Error = StripeError;

    fn prepare(&self, plan: &PreparedRequest<'_>) -> Result<Self::Request, StripeError> {
        let method = match plan.method() {
            StripeMethod::Get => hyper::Method::GET,
            StripeMethod::Post => hyper::Method::POST,
            StripeMethod::Delete => hyper::Method::DELETE,
        };
        tracing::Span::current().record("method", method.as_str());
        let mut builder = Request::builder().method(method).uri(plan.url());
        for (name, value) in plan.headers() {
            let mut header =
                HeaderValue::from_str(value).map_err(|_| retry::invalid_config(name))?;
            header.set_sensitive(matches!(name, "authorization" | "idempotency-key"));
            builder = builder.header(name, header);
        }
        Ok(builder
            .body(Full::new(Bytes::copy_from_slice(plan.body().unwrap_or_default().as_bytes())))?)
    }

    async fn send(&self, req: Self::Request) -> Result<(ResponseHead, Self::Body), StripeError> {
        let (parts, body) = self.client.request(req).await?.into_parts();
        let headers = parts.headers.iter().map(|(k, v)| (k.as_str(), v.as_bytes()));
        Ok((ResponseHead::new(parts.status.as_u16(), headers), body))
    }

    async fn read_body(&self, body: Self::Body) -> Result<Bytes, StripeError> {
        Ok(body.collect().await?.to_bytes())
    }
}
