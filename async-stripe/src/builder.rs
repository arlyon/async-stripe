use std::time::Duration;

use stripe_client_core::{RequestStrategy, SharedConfigBuilder};
use stripe_shared::{AccountId, ApplicationId};

#[cfg(feature = "__hyper")]
use crate::{Client, StripeError};

/// Configuration for a Stripe client.
///
/// This builder allows customizing request behavior, headers sent to Stripe, and endpoint
/// targeted. Some defaults can be overridden on a per-request basis.
#[derive(Clone)]
pub struct Builder<T> {
    pub(crate) inner: SharedConfigBuilder,
    pub(crate) backend: T,
}

impl<T> std::fmt::Debug for Builder<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientBuilder").finish_non_exhaustive()
    }
}

impl<T: Default> Builder<T> {
    /// Create a new `ClientBuilder` with the given secret key.
    pub fn new(secret: impl Into<String>) -> Self {
        Self { inner: SharedConfigBuilder::new(secret), backend: T::default() }
    }
}

impl<T> Builder<T> {
    pub(crate) fn into_config(
        self,
    ) -> Result<(stripe_client_core::RequestConfig, T), crate::StripeError> {
        let config = stripe_client_core::RequestConfig::new(self.inner)
            .map_err(crate::retry::invalid_config)?;
        Ok((config, self.backend))
    }

    /// Set the Stripe client id for the client. This will be sent to stripe
    /// with the "client-id" header.
    pub fn client_id(mut self, client_id: ApplicationId) -> Self {
        self.inner = self.inner.client_id(client_id);
        self
    }

    /// Set the default Stripe account id used for the client. This will be sent to stripe
    /// with the "stripe-account" header, unless it is overridden when customizing
    /// a request.
    pub fn account_id(mut self, account_id: AccountId) -> Self {
        self.inner = self.inner.account_id(account_id);
        self
    }

    /// Set the default `RequestStrategy` used when making requests.
    pub fn request_strategy(mut self, strategy: RequestStrategy) -> Self {
        self.inner = self.inner.request_strategy(strategy);
        self
    }

    /// Create a new client pointed at a specific URL. This is useful for testing.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.inner = self.inner.url(url);
        self
    }

    /// Set the default per-attempt timeout used when making requests.
    ///
    /// The timeout applies to each individual HTTP attempt (including
    /// response body collection). When the request strategy retries, each
    /// attempt gets its own fresh budget; backoff sleeps between attempts
    /// are not counted. A timed-out attempt is treated like any other
    /// network error — if the strategy permits, it will be retried;
    /// otherwise [`crate::StripeError::Timeout`] is returned.
    ///
    /// Per-request timeouts set via
    /// [`CustomizableStripeRequest::timeout`] take precedence.
    ///
    /// By default the async client has no timeout. The blocking client built
    /// via `ClientBuilder::build_sync` defaults to 30 seconds per attempt
    /// when no timeout has been set.
    ///
    /// [`CustomizableStripeRequest::timeout`]: stripe_client_core::CustomizableStripeRequest::timeout
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.inner = self.inner.timeout(timeout);
        self
    }

    /// Set the application info for the client.
    ///
    /// It is recommended that applications set this so that
    /// Stripe is able to understand usage patterns from your
    /// user agent.
    pub fn app_info(
        mut self,
        name: impl Into<String>,
        version: Option<String>,
        url: Option<String>,
    ) -> Self {
        self.inner = self.inner.app_info(name, version, url);
        self
    }
}

/// Configuration for the default client or a custom Tokio transport.
#[cfg(feature = "__tokio")]
pub type ClientBuilder = Builder<()>;

#[cfg(feature = "__tokio")]
impl Builder<()> {
    /// Use a one-exchange transport, preserving all options already configured.
    pub fn transport<T: crate::transport::Transport<Error = crate::StripeError> + Send + Sync>(
        self,
        transport: T,
    ) -> Builder<crate::transport::Selected<T>> {
        Builder { inner: self.inner, backend: crate::transport::Selected(transport) }
    }
}

#[cfg(feature = "__hyper")]
impl Builder<()> {
    /// Builds a Stripe `client`.
    ///
    /// # Errors
    /// This method errors if any of the specified configuration is invalid.
    pub fn build(self) -> Result<Client, StripeError> {
        let (config, ()) = self.into_config()?;
        hyper::http::Uri::try_from(config.base())
            .map_err(|_| crate::retry::invalid_config("api_base"))?;
        Ok(Client::from_config(config))
    }

    /// Builds a Stripe `client` for making blocking API calls.
    ///
    /// If no timeout has been configured via [`Self::timeout`], a default of
    /// 30 seconds per attempt is applied so blocking calls are never
    /// unbounded.
    ///
    /// # Errors
    /// This method errors if any of the specified configuration is invalid.
    ///
    /// # Panics
    /// This method panics if called from within an async runtime.
    #[cfg(feature = "blocking")]
    pub fn build_sync(mut self) -> Result<crate::blocking::Client, StripeError> {
        crate::blocking::apply_defaults(&mut self.inner);
        crate::blocking::BlockingClient::from_async(self.build()?)
    }
}
