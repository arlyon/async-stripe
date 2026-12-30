use http_types::Url;

use crate::StripeError;
use crate::async_std::Client;
use crate::builder::Builder;

/// Selects Surf as the HTTP backend.
#[derive(Clone, Debug, Default)]
pub struct Surf;

/// Configuration for a Surf client using async-std.
pub type ClientBuilder = Builder<Surf>;

impl Builder<Surf> {
    /// Build the Surf client.
    ///
    /// # Errors
    /// Returns an error for invalid configuration or HTTP client initialization.
    pub fn build(self) -> Result<Client, StripeError> {
        let (config, Surf) = self.into_config()?;
        Url::parse(config.base()).map_err(|_| crate::retry::invalid_config("api_base"))?;
        Client::from_config(config)
    }
}
