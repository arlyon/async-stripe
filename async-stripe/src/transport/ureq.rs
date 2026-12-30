use std::time::Duration;

use bytes::Bytes;
use ureq::http::{HeaderValue, Method, Request};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use super::{BlockingTransport, PreparedRequest, ResponseHead, StripeMethod};
use crate::{StripeError, retry};

/// Direct blocking HTTP on the caller's thread, with native TLS and platform roots.
///
/// ```
/// # fn example(secret: String) -> Result<(), stripe::StripeError> {
/// let client = stripe::ClientBuilder::new(secret)
///     .blocking_transport(stripe::transport::Ureq::new())
///     .build_sync()?;
/// # Ok(()) }
/// ```
#[derive(Clone, Debug)]
pub struct Ureq(Agent);

impl Ureq {
    /// Disable environment proxies, connection reuse, redirects and HTTP status errors.
    pub fn new() -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            .proxy(None)
            .max_idle_connections(0)
            .http_status_as_error(false)
            .max_redirects(0)
            .build();
        Self(config.into())
    }
}

impl Default for Ureq {
    fn default() -> Self {
        Self::new()
    }
}

fn error(e: ureq::Error) -> StripeError {
    match e {
        ureq::Error::Timeout(_) => StripeError::Timeout,
        ureq::Error::Io(err) if err.kind() == std::io::ErrorKind::TimedOut => StripeError::Timeout,
        _ => StripeError::ClientError("ureq exchange failed".into()),
    }
}

impl BlockingTransport for Ureq {
    type Request = Request<Option<String>>;
    type Body = Body;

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

    fn send(
        &self,
        request: Self::Request,
        timeout: Duration,
    ) -> Result<(ResponseHead, Body), StripeError> {
        fn run(
            agent: &Agent,
            request: Request<impl ureq::AsSendBody>,
            timeout: Duration,
        ) -> Result<ureq::http::Response<Body>, StripeError> {
            let request = agent.configure_request(request).timeout_global(Some(timeout)).build();
            agent.run(request).map_err(error)
        }
        let (parts, body) = request.into_parts();
        let response = match body {
            Some(data) => run(&self.0, Request::from_parts(parts, data), timeout),
            None => run(&self.0, Request::from_parts(parts, ()), timeout),
        }?;
        let headers = response.headers().iter().map(|(k, v)| (k.as_str(), v.as_bytes()));
        Ok((ResponseHead::new(response.status().as_u16(), headers), response.into_body()))
    }

    fn read_body(&self, mut body: Body) -> Result<Bytes, StripeError> {
        body.with_config().read_to_vec().map(Bytes::from).map_err(error)
    }
}
