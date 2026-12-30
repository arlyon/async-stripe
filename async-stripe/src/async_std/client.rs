use std::sync::Arc;

use http_types::{Method, Request, Url};
use stripe_client_core::response::{ResponseHead, Transport};
use stripe_client_core::{CustomizedStripeRequest, PreparedRequest, RequestConfig, StripeMethod};

use crate::StripeError;
use crate::async_std::ClientBuilder;
use crate::retry::{self, Runtime};

/// A client for making Stripe API requests.
#[derive(Clone, Debug)]
pub struct Client {
    client: surf::Client,
    config: Arc<RequestConfig>,
}

impl Client {
    /// Construct a client with the given secret key.
    ///
    /// # Panics
    /// Panics if the secret is invalid as a header value.
    pub fn new(secret_key: impl Into<String>) -> Self {
        ClientBuilder::new(secret_key).build().expect("invalid secret provided")
    }

    pub(crate) fn from_config(config: RequestConfig) -> Result<Self, StripeError> {
        let client = surf::Client::try_from(
            surf::Config::new().set_timeout(None).set_http_keep_alive(false),
        )
        .map_err(|_| retry::invalid_config("surf client"))?;
        Ok(Self { client, config: Arc::new(config) })
    }
}

impl stripe_client_core::StripeClient for Client {
    type Err = StripeError;

    #[tracing::instrument(skip_all, fields(method, retry_count))]
    async fn execute(&self, input: CustomizedStripeRequest) -> Result<bytes::Bytes, Self::Err> {
        retry::execute(self, &self.config, input, Runtime::async_std(), "Invalid strategy").await
    }
}

impl Transport for Client {
    // Surf does not retain the body on Request::clone.
    type Request = (Request, Option<Vec<u8>>);
    type Body = surf::Response;
    type Error = StripeError;

    fn prepare(&self, plan: &PreparedRequest<'_>) -> Result<Self::Request, StripeError> {
        let method = match plan.method() {
            StripeMethod::Get => Method::Get,
            StripeMethod::Post => Method::Post,
            StripeMethod::Delete => Method::Delete,
        };
        tracing::Span::current().record("method", tracing::field::display(method));
        let url = Url::parse(plan.url()).map_err(|_| retry::invalid_config("url"))?;
        let mut request = Request::new(method, url);
        for (name, value) in plan.headers() {
            request.insert_header(name, value);
        }
        Ok((request, plan.body().map(|s| s.as_bytes().to_vec())))
    }

    async fn send(
        &self,
        (mut request, body): Self::Request,
    ) -> Result<(ResponseHead, Self::Body), StripeError> {
        if let Some(body) = body {
            request.set_body(body);
        }
        let response = self.client.send(request).await?;
        let headers = response.iter().flat_map(|(k, values)| {
            values.iter().map(move |v| (k.as_str(), v.as_str().as_bytes()))
        });
        Ok((ResponseHead::new(response.status().into(), headers), response))
    }

    async fn read_body(&self, mut body: Self::Body) -> Result<bytes::Bytes, StripeError> {
        Ok(body.body_bytes().await?.into())
    }
}
