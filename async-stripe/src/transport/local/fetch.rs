use js_sys::Uint8Array;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AbortController, RequestCache, RequestCredentials, RequestInit, RequestRedirect, Response,
};

use super::*;

/// Browser Fetch using a publishable key only. Requires a Window, not a worker.
/// Cross-origin endpoints must allow the request headers and expose Stripe-Should-Retry.
#[derive(Debug)]
pub struct Fetch;

impl Builder<()> {
    /// Use Fetch with a publishable key (`pk_test_` or `pk_live_`). Never ship a
    /// secret or restricted key in a browser bundle. Only public endpoints apply.
    /// # Errors
    /// Rejects server-side credentials, insecure origins other than loopback,
    /// invalid configuration, or a missing browser clock.
    pub fn fetch(self) -> Result<Client<Fetch>, StripeError> {
        let key = &self.inner.secret;
        if !["pk_test_", "pk_live_"]
            .iter()
            .any(|prefix| key.strip_prefix(prefix).is_some_and(|s| !s.is_empty()))
        {
            return Err(retry::invalid_config("publishable key required"));
        }
        let (config, ()) = self.into_config()?;
        let url = web_sys::Url::new(config.base()).map_err(|_| retry::invalid_config("url"))?;
        if url.protocol() != "https:"
            && !matches!(url.hostname().as_str(), "127.0.0.1" | "localhost" | "[::1]")
        {
            return Err(retry::invalid_config("HTTPS required"));
        }
        clock()?;
        Ok(Client { config: Arc::new(config), transport: Arc::new(Fetch) })
    }
}

fn clock() -> Result<f64, StripeError> {
    web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).ok_or_else(stopped)
}

impl StripeClient for Client<Fetch> {
    type Err = StripeError;
    async fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, StripeError> {
        let start = clock()?;
        let plan = self.config.prepare(input).map_err(retry::invalid_config)?;
        let req = WireRequest::new(&plan);
        let (_, strategy, timeout) = plan.into_parts();
        let (tx, rx) = oneshot::channel();
        spawn_local(drive(
            tx,
            retry::run(
                strategy,
                timeout,
                req.method,
                req,
                "invalid strategy",
                Runtime::Browser(start),
                send,
            ),
        ));
        rx.await.map_err(|_| stopped())?
    }
}

struct Abort(AbortController);
impl Drop for Abort {
    fn drop(&mut self) {
        self.0.abort();
    }
}

fn error(_: JsValue) -> StripeError {
    StripeError::ClientError("Fetch exchange failed".into())
}

async fn send(
    req: WireRequest,
) -> Result<(ResponseHead, impl Future<Output = Result<Bytes, StripeError>>), StripeError> {
    let abort = Abort(AbortController::new().map_err(error)?);
    let init = RequestInit::new();
    init.set_signal(Some(&abort.0.signal()));
    init.set_redirect(RequestRedirect::Manual);
    init.set_credentials(RequestCredentials::Omit);
    init.set_cache(RequestCache::NoStore);
    init.set_method(match req.method {
        StripeMethod::Get => "GET",
        StripeMethod::Post => "POST",
        StripeMethod::Delete => "DELETE",
    });
    init.set_body_opt_str(req.body.as_deref());
    let headers = web_sys::Headers::new().map_err(error)?;
    for (key, value) in req.fields {
        if key != "user-agent" {
            headers.set(key, &value).map_err(error)?;
        }
    }
    init.set_headers_headers(&headers);
    let window = web_sys::window().ok_or_else(stopped)?;
    let response: Response = JsFuture::from(window.fetch_with_str_and_init(&req.url, &init))
        .await
        .map_err(error)?
        .dyn_into()
        .map_err(error)?;
    // Fetch combines repeated values. Manual cross-origin redirects are opaque
    // (status zero) and must never be followed with the Authorization header.
    let hint = response.headers().get("stripe-should-retry").map_err(error)?;
    let fields = hint
        .iter()
        .flat_map(|v| v.split(','))
        .map(|v| ("stripe-should-retry", v.trim().as_bytes()));
    let head = ResponseHead::new(response.status(), fields);
    Ok((head, async move {
        let _guard = abort;
        let data = JsFuture::from(response.array_buffer().map_err(error)?).await.map_err(error)?;
        Ok(Bytes::from(Uint8Array::new(&data).to_vec()))
    }))
}
