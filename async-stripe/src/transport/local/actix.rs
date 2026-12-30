use actix_rt::{Arbiter, ArbiterHandle};
use awc::http::{Method, Version};

use super::*;

/// Actix Web client. Build with `ClientBuilder::awc()` on a running Actix arbiter.
#[derive(Clone)]
pub struct Awc(ArbiterHandle);

impl std::fmt::Debug for Awc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Awc").finish_non_exhaustive()
    }
}

impl Builder<()> {
    /// Bind to this Actix event loop. The returned client can be used by Send futures.
    /// # Errors
    /// Returns an error outside Actix or for invalid configuration.
    pub fn awc(self) -> Result<Client<Awc>, StripeError> {
        let arbiter =
            Arbiter::try_current().ok_or_else(|| retry::invalid_config("Actix arbiter"))?;
        let (config, ()) = self.into_config()?;
        Ok(Client { config: Arc::new(config), transport: Arc::new(Awc(arbiter)) })
    }
}

impl StripeClient for Client<Awc> {
    type Err = StripeError;

    async fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, StripeError> {
        let runtime = Runtime::tokio();
        let plan = self.config.prepare(input).map_err(retry::invalid_config)?;
        let req = WireRequest::new(&plan);
        req.url.parse::<awc::http::Uri>().map_err(|_| retry::invalid_config("url"))?;
        let (_, strategy, timeout) = plan.into_parts();
        let (tx, rx) = oneshot::channel();
        if !self.transport.0.spawn_fn(move || {
            actix_rt::spawn(drive(
                tx,
                retry::run(strategy, timeout, req.method, req, "invalid strategy", runtime, send),
            ));
        }) {
            return Err(stopped());
        }
        rx.await.map_err(|_| stopped())?
    }
}

async fn send(
    req: WireRequest,
) -> Result<(ResponseHead, impl Future<Output = Result<Bytes, StripeError>>), StripeError> {
    let client = awc::Client::builder()
        .disable_redirects()
        .disable_timeout()
        .max_http_version(Version::HTTP_11)
        .finish();
    let method = match req.method {
        StripeMethod::Get => Method::GET,
        StripeMethod::Post => Method::POST,
        StripeMethod::Delete => Method::DELETE,
    };
    let mut request = client.request(method, req.url).force_close();
    for (name, value) in req.fields {
        request = request.insert_header((name, value));
    }
    let mut response = match req.body {
        Some(data) => request.send_body(data),
        None => request.send(),
    }
    .await
    .map_err(|_| StripeError::ClientError("AWC exchange failed".into()))?;
    let fields = response.headers().iter().map(|(k, v)| (k.as_str(), v.as_bytes()));
    let head = ResponseHead::new(response.status().as_u16(), fields);
    // AWC can finish successfully at EOF before the declared length.
    let expected = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok()?.parse::<usize>().ok());
    Ok((head, async move {
        let bytes = response
            .body()
            .limit(usize::MAX)
            .await
            .map_err(|_| StripeError::ClientError("AWC body read failed".into()))?;
        if expected.is_some_and(|n| n != bytes.len()) {
            return Err(StripeError::ClientError("incomplete HTTP body".into()));
        }
        Ok(bytes)
    }))
}
