//! Runtime effects and mapping into the public SDK error type. Protocol policy lives in core.
use std::future::Future;
use std::time::Duration;

use bytes::Bytes;
use stripe_client_core::response::{Exchange, Failure, ResponseHead, Transport};
use stripe_client_core::retry::{Action, Ready};
use stripe_client_core::{CustomizedStripeRequest, RequestConfig, RequestStrategy, StripeMethod};

use crate::StripeError;

pub(crate) fn invalid_config(name: &'static str) -> StripeError {
    StripeError::ConfigError(format!("invalid Stripe request configuration: {name}"))
}

impl From<Failure<StripeError>> for StripeError {
    fn from(error: Failure<StripeError>) -> Self {
        match error {
            Failure::Api(error, status) => Self::Stripe(error, status),
            Failure::Decode(message) => Self::JSONDeserialize(message.into()),
            Failure::Transport(error) => error,
            Failure::Timeout => Self::Timeout,
        }
    }
}

#[cfg(all(feature = "fetch", target_arch = "wasm32"))]
async fn browser_sleep(mut duration: Duration) {
    while !duration.is_zero() {
        let chunk = duration.min(Duration::from_millis(i32::MAX as u64));
        let millis = chunk.as_nanos().div_ceil(1_000_000) as u32;
        let (mut tx, rx) = tokio::sync::oneshot::channel();
        wasm_bindgen_futures::spawn_local(async move {
            tokio::select! {
                biased;
                _ = tx.closed() => (),
                _ = gloo_timers::future::TimeoutFuture::new(millis) => { let _ = tx.send(()); }
            }
        });
        let _ = rx.await;
        duration -= chunk;
    }
}

pub(crate) enum Runtime {
    #[cfg(all(feature = "fetch", target_arch = "wasm32"))]
    Browser(f64),
    #[cfg(feature = "__tokio")]
    Tokio(tokio::time::Instant),
    #[cfg(feature = "async-std-surf")]
    AsyncStd(std::time::Instant),
}

impl Runtime {
    #[cfg(feature = "__tokio")]
    pub(crate) fn tokio() -> Self {
        Self::Tokio(tokio::time::Instant::now())
    }
    #[cfg(feature = "async-std-surf")]
    pub(crate) fn async_std() -> Self {
        Self::AsyncStd(std::time::Instant::now())
    }

    fn now(&self) -> Duration {
        match self {
            #[cfg(feature = "__tokio")]
            Self::Tokio(origin) => origin.elapsed(),
            #[cfg(all(feature = "fetch", target_arch = "wasm32"))]
            Self::Browser(origin) => web_sys::window()
                .and_then(|w| w.performance())
                .map(|clock| Duration::from_secs_f64(((clock.now() - origin) / 1000.0).max(0.0)))
                .unwrap_or(Duration::MAX),
            #[cfg(feature = "async-std-surf")]
            Self::AsyncStd(origin) => origin.elapsed(),
        }
    }

    async fn wake_at(&self, deadline: Duration) {
        // Runtime timers can represent less than Duration. Recheck after every wakeup.
        let remaining = deadline.saturating_sub(self.now()).min(Duration::from_secs(86400));
        if remaining.is_zero() {
            return;
        }
        match self {
            #[cfg(feature = "__tokio")]
            Self::Tokio(_) => tokio::time::sleep(remaining).await,
            #[cfg(all(feature = "fetch", target_arch = "wasm32"))]
            Self::Browser(_) => browser_sleep(remaining).await,
            #[cfg(feature = "async-std-surf")]
            Self::AsyncStd(_) => async_std::task::sleep(remaining).await,
        }
    }

    async fn timed<B: Future<Output = Result<Bytes, StripeError>>>(
        &self,
        timeout: Option<Duration>,
        send: impl Future<Output = Result<(ResponseHead, B), StripeError>>,
    ) -> Exchange<StripeError> {
        // Keep the head outside the cancellable future. One timer covers both stages.
        let mut observed = None;
        let exchange = async {
            let (head, body) = send.await?;
            observed = Some(head);
            body.await.map(|bytes| head.complete(bytes))
        };
        let response = match timeout {
            None => Some(exchange.await),
            Some(limit) => match self {
                #[cfg(feature = "__tokio")]
                Self::Tokio(_) => tokio::time::timeout(limit, exchange).await.ok(),
                #[cfg(all(feature = "fetch", target_arch = "wasm32"))]
                Self::Browser(_) => tokio::select! {
                    biased;
                    _ = browser_sleep(limit) => None,
                    result = exchange => Some(result),
                },
                #[cfg(feature = "async-std-surf")]
                Self::AsyncStd(_) => async_std::future::timeout(limit, exchange).await.ok(),
            },
        };
        match (response, observed) {
            (Some(Ok(response)), _) => Exchange::Response(response),
            (Some(Err(error)), Some(head)) => Exchange::BodyError(head, error),
            (None, Some(head)) => Exchange::BodyTimeout(head),
            (Some(Err(error)), None) => Exchange::Transport(error),
            (None, None) => Exchange::Timeout,
        }
    }
}

pub(crate) async fn execute<C: Transport<Error = StripeError> + Sync>(
    client: &C,
    config: &RequestConfig,
    input: CustomizedStripeRequest,
    runtime: Runtime,
    invalid: &'static str,
) -> Result<Bytes, StripeError> {
    let plan = config.prepare(input).map_err(invalid_config)?;
    let native = client.prepare(&plan)?;
    let method = plan.method();
    let (_, strategy, timeout) = plan.into_parts();
    run(strategy, timeout, method, native, invalid, runtime, |req| async move {
        let (head, body) = client.send(req).await?;
        Ok((head, client.read_body(body)))
    })
    .await
}

// Drive the same affine core directly on the caller's thread. A native
// deadline avoids returning while a detached worker could still send a POST.
#[cfg(feature = "__tokio")]
pub(crate) fn execute_blocking<C: crate::transport::BlockingTransport>(
    client: &C,
    config: &RequestConfig,
    input: CustomizedStripeRequest,
) -> Result<Bytes, StripeError> {
    let start = std::time::Instant::now();
    let plan = config.prepare(input).map_err(invalid_config)?;
    let native = client.prepare(&plan)?;
    let method = plan.method();
    let (_, strategy, timeout) = plan.into_parts();
    let timeout = timeout.unwrap_or(Duration::from_secs(30));
    let ready = Ready::start(method, strategy, native)
        .ok_or_else(|| StripeError::ClientError("invalid strategy".into()))?;
    let mut action = Action::Send(ready);
    loop {
        action = match action {
            Action::Send(permit) => {
                let (flight, request) = permit.dispatch(start.elapsed())?;
                tracing::Span::current().record("retry_count", flight.number() - 1);
                let exchange = match client.send(request, timeout) {
                    Ok((head, body)) => match client.read_body(body) {
                        Ok(bytes) => Exchange::Response(head.complete(bytes)),
                        Err(StripeError::Timeout) => Exchange::BodyTimeout(head),
                        Err(error) => Exchange::BodyError(head, error),
                    },
                    Err(StripeError::Timeout) => Exchange::Timeout,
                    Err(error) => Exchange::Transport(error),
                };
                flight.finish(exchange.into_event(), start.elapsed())
            }
            Action::Wait(wait) => {
                let remaining = wait.deadline().saturating_sub(start.elapsed());
                std::thread::sleep(remaining.min(Duration::from_secs(86400)));
                wait.advance(start.elapsed())
            }
            Action::Done(result) => return result.map_err(Into::into),
        };
    }
}

pub(crate) async fn run<
    R: Clone,
    B: Future<Output = Result<Bytes, StripeError>>,
    F: Future<Output = Result<(ResponseHead, B), StripeError>>,
>(
    strategy: RequestStrategy,
    timeout: Option<Duration>,
    method: StripeMethod,
    request: R,
    invalid: &'static str,
    runtime: Runtime,
    send: impl Fn(R) -> F,
) -> Result<Bytes, StripeError> {
    let ready = Ready::start(method, strategy, request)
        .ok_or_else(|| StripeError::ClientError(invalid.into()))?;
    let mut action = Action::Send(ready);
    loop {
        action = match action {
            Action::Send(permit) => {
                let (flight, request) = permit.dispatch(runtime.now())?;
                tracing::Span::current().record("retry_count", flight.number() - 1);
                let response = runtime.timed(timeout, send(request)).await;
                flight.finish(response.into_event(), runtime.now())
            }
            Action::Wait(pending) => {
                runtime.wake_at(pending.deadline()).await;
                pending.advance(runtime.now())
            }
            Action::Done(result) => return result.map_err(Into::into),
        };
    }
}

#[cfg(all(test, feature = "__tokio"))]
mod tests;

#[cfg(all(test, feature = "__tokio"))]
#[tokio::test(start_paused = true)]
async fn timeout_budget_restarts_after_backoff() {
    let count = std::cell::Cell::new(0);
    let origin = tokio::time::Instant::now();
    let result = run(
        RequestStrategy::ExponentialBackoff(2),
        Some(Duration::from_millis(100)),
        StripeMethod::Post,
        (),
        "invalid",
        Runtime::tokio(),
        |()| async {
            count.set(count.get() + 1);
            if count.get() == 1 {
                std::future::pending::<()>().await;
            }
            assert_eq!(origin.elapsed(), Duration::from_millis(1100));
            tokio::time::sleep(Duration::from_millis(90)).await;
            Ok((ResponseHead::new(200, []), std::future::ready(Ok(Bytes::from_static(b"ok")))))
        },
    )
    .await;
    assert_eq!(result.unwrap().as_ref(), b"ok");
    assert_eq!(count.get(), 2);
}
