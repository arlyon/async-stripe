//! Keep non-Send sockets and JS handles on their owning event loop. A dropped
//! receiver cancels its local task, including requests still waiting to start.
use std::future::Future;
use std::sync::Arc;

use bytes::Bytes;
use stripe_client_core::{CustomizedStripeRequest, StripeClient};
use tokio::sync::oneshot;

use super::{Builder, Client, ResponseHead, StripeMethod, WireRequest};
use crate::StripeError;
use crate::retry::{self, Runtime};

#[cfg(all(feature = "fetch", target_arch = "wasm32"))]
mod fetch;
#[cfg(all(feature = "fetch", target_arch = "wasm32"))]
pub use fetch::Fetch;

fn stopped() -> StripeError {
    StripeError::ClientError("HTTP event loop stopped".into())
}

async fn drive(
    mut tx: oneshot::Sender<Result<Bytes, StripeError>>,
    request: impl Future<Output = Result<Bytes, StripeError>>,
) {
    tokio::select! {
        biased;
        _ = tx.closed() => (),
        result = request => { let _ = tx.send(result); }
    }
}

#[cfg(feature = "awc")]
mod actix;
#[cfg(feature = "awc")]
pub use actix::Awc;
