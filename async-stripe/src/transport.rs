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

#[cfg(feature = "isahc")]
mod isahc;
#[cfg(feature = "isahc")]
pub use isahc::Isahc;

#[cfg(feature = "reqwest")]
mod reqwest;
#[cfg(feature = "reqwest")]
pub use reqwest::Reqwest;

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
