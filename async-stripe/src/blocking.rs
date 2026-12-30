//! Blocking access to Tokio clients. Use only outside async runtimes.
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use stripe_client_core::{
    CustomizedStripeRequest, SharedConfigBuilder, StripeBlockingClient, StripeClient,
};

use crate::StripeError;

pub(crate) fn apply_defaults(config: &mut SharedConfigBuilder) {
    config.timeout.get_or_insert(Duration::from_secs(30));
}

/// A synchronous driver for an asynchronous Stripe client.
#[derive(Clone, Debug)]
pub struct BlockingClient<C> {
    inner: C,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl<C> BlockingClient<C> {
    pub(crate) fn from_async(inner: C) -> Result<Self, StripeError> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .map_err(|e| StripeError::ClientError(e.to_string()))?;
        Ok(Self { inner, runtime: Arc::new(runtime) })
    }
}

/// A blocking Hyper client.
#[cfg(feature = "blocking")]
pub type Client = BlockingClient<crate::Client>;

#[cfg(feature = "blocking")]
impl BlockingClient<crate::Client> {
    /// Create a blocking client with the default endpoint and a 30-second timeout.
    ///
    /// # Panics
    /// Panics if configuration or runtime initialization fails.
    pub fn new(secret_key: impl Into<String>) -> Self {
        crate::ClientBuilder::new(secret_key).build_sync().expect("invalid blocking client")
    }
}

impl<C: StripeClient<Err = StripeError>> StripeBlockingClient for BlockingClient<C> {
    type Err = StripeError;

    fn execute(&self, req: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        self.runtime.block_on(self.inner.execute(req))
    }
}
