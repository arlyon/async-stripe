//! Plug a single-exchange transport into the Tokio interpreter with
//! `ClientBuilder::transport`. Do not follow redirects or retry internally.
//! Enable `transport` for a custom backend without Hyper, or `transport-blocking`
//! for the synchronous driver. Implementations must return immediately after
//! receiving the response head, leaving body collection to `read_body`.
//!
//! ```
//! use stripe::{ClientBuilder, StripeError, transport::{Client, Transport}};
//!
//! fn client<T: Transport<Error = StripeError> + Send + Sync>(
//!     secret: String, backend: T,
//! ) -> Result<Client<T>, StripeError> {
//!     ClientBuilder::new(secret).transport(backend).build()
//! }
//! ```
use std::sync::Arc;

use bytes::Bytes;
pub use stripe_client_core::response::{ResponseHead, Transport};
use stripe_client_core::{CustomizedStripeRequest, RequestConfig, StripeClient};
pub use stripe_client_core::{PreparedRequest, StripeMethod};

pub use crate::builder::Builder;
use crate::{StripeError, retry};

#[cfg(feature = "attohttpc")]
mod atto;
#[cfg(feature = "attohttpc")]
pub use atto::Attohttpc;
#[cfg(any(feature = "awc", all(feature = "fetch", target_arch = "wasm32")))]
mod local;
#[cfg(feature = "awc")]
pub use local::Awc;
#[cfg(all(feature = "fetch", target_arch = "wasm32"))]
pub use local::Fetch;

/// Replayable wire data for backends whose native request is not cloneable.
#[cfg(any(feature = "attohttpc", feature = "awc", all(feature = "fetch", target_arch = "wasm32")))]
#[derive(Clone)]
pub struct WireRequest {
    method: StripeMethod,
    url: String,
    fields: Vec<(&'static str, String)>,
    body: Option<String>,
}

#[cfg(any(feature = "attohttpc", feature = "awc", all(feature = "fetch", target_arch = "wasm32")))]
impl std::fmt::Debug for WireRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WireRequest").field("method", &self.method).finish_non_exhaustive()
    }
}

#[cfg(any(feature = "attohttpc", feature = "awc", all(feature = "fetch", target_arch = "wasm32")))]
impl WireRequest {
    fn new(plan: &PreparedRequest<'_>) -> Self {
        Self {
            method: plan.method(),
            url: plan.url().to_owned(),
            fields: plan.headers().map(|(k, v)| (k, v.to_owned())).collect(),
            body: plan.body().map(str::to_owned),
        }
    }
}

#[cfg(feature = "isahc")]
mod isahc;
#[cfg(feature = "isahc")]
pub use isahc::Isahc;

#[cfg(feature = "reqwest")]
mod reqwest;
#[cfg(feature = "reqwest")]
pub use reqwest::Reqwest;

#[cfg(feature = "ureq")]
mod ureq;
#[cfg(feature = "ureq")]
pub use ureq::Ureq;

/// An HTTP backend that executes on the calling thread. No worker thread
/// may outlive the exchange. The timeout is one budget for both stages.
pub trait BlockingTransport {
    /// A replayable native request.
    type Request: Clone;
    /// An unread response tied to the same native timeout as `send`.
    type Body;

    /// Convert a logical request once, before dispatch.
    /// # Errors
    /// Invalid native requests fail without retry.
    fn prepare(&self, plan: &PreparedRequest<'_>) -> Result<Self::Request, StripeError>;
    /// Send exactly once without following redirects or reading the body.
    /// # Errors
    /// Return `StripeError::Timeout` for a deadline, otherwise a transport error.
    fn send(
        &self,
        request: Self::Request,
        timeout: std::time::Duration,
    ) -> Result<(ResponseHead, Self::Body), StripeError>;
    /// Read the body without starting another timer.
    /// # Errors
    /// Return the original read error or `StripeError::Timeout`.
    fn read_body(&self, body: Self::Body) -> Result<Bytes, StripeError>;
}

/// A native synchronous transport, distinct from a Tokio blocking wrapper.
#[derive(Clone)]
pub struct Native<T>(T);

impl<T> std::fmt::Debug for Native<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Native").finish_non_exhaustive()
    }
}

impl Builder<()> {
    /// Select a native blocking transport. No Tokio runtime is created.
    pub fn blocking_transport<T: BlockingTransport>(self, transport: T) -> Builder<Native<T>> {
        Builder { inner: self.inner, backend: Native(transport) }
    }
}

impl<T: BlockingTransport> Builder<Native<T>> {
    /// Build a synchronous client with a default 30-second per-attempt timeout.
    /// # Errors
    /// Returns an error for invalid Stripe configuration.
    pub fn build_sync(self) -> Result<Client<T>, StripeError> {
        let (config, Native(transport)) = self.into_config()?;
        Ok(Client { transport: Arc::new(transport), config: Arc::new(config) })
    }
}

impl<T: BlockingTransport> stripe_client_core::StripeBlockingClient for Client<T> {
    type Err = StripeError;

    #[tracing::instrument(skip_all, fields(method, retry_count))]
    fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        retry::execute_blocking(self.transport.as_ref(), &self.config, input)
    }
}

/// A transport selected on a client builder.
#[derive(Clone)]
pub struct Selected<T>(pub(crate) T);

impl<T> std::fmt::Debug for Selected<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Selected").finish_non_exhaustive()
    }
}

/// A transport with immutable Stripe configuration and shared retry handling.
pub struct Client<T> {
    transport: Arc<T>,
    config: Arc<RequestConfig>,
}

impl<T> Clone for Client<T> {
    fn clone(&self) -> Self {
        Self { transport: self.transport.clone(), config: self.config.clone() }
    }
}

impl<T> std::fmt::Debug for Client<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransportClient").finish_non_exhaustive()
    }
}

impl<T: Transport<Error = StripeError> + Send + Sync> Builder<Selected<T>> {
    /// Build an asynchronous client. The transport validates native URLs during preparation.
    ///
    /// # Errors
    /// Returns an error for invalid Stripe configuration.
    pub fn build(self) -> Result<Client<T>, StripeError> {
        let (config, Selected(transport)) = self.into_config()?;
        Ok(Client { transport: Arc::new(transport), config: Arc::new(config) })
    }

    /// Drive the same transport synchronously outside an async runtime.
    /// Uses a 30-second per-attempt timeout unless explicitly configured.
    ///
    /// # Errors
    /// Returns configuration and runtime initialization errors.
    #[cfg(feature = "__blocking")]
    pub fn build_sync(mut self) -> Result<crate::blocking::BlockingClient<Client<T>>, StripeError> {
        crate::blocking::apply_defaults(&mut self.inner);
        crate::blocking::BlockingClient::from_async(self.build()?)
    }
}

impl<T: Transport<Error = StripeError> + Send + Sync> StripeClient for Client<T> {
    type Err = StripeError;

    #[tracing::instrument(skip_all, fields(method, retry_count))]
    async fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        retry::execute(
            self.transport.as_ref(),
            &self.config,
            input,
            retry::Runtime::tokio(),
            "invalid strategy",
        )
        .await
    }
}
