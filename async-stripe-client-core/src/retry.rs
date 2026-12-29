//! Transport-independent execution of one logical request.
//!
//! Prepare once, then call [`Ready::start`] with the prepared request's method.
//! Supply monotonic offsets from one fixed origin. Only [`Ready::dispatch`] releases
//! a request. Report the exchange with [`InFlight::finish`], and use [`Waiting::advance`]
//! after each wakeup. Dropping any state abandons the operation without another send;
//! it cannot undo a request already dispatched.

use std::fmt;
use std::time::Duration;

use crate::{Outcome, RequestStrategy, StripeMethod};

/// The result of one send, before applying the retry policy.
#[derive(Debug)]
pub enum Event<T, E> {
    /// A successful response, before resource decoding.
    Success(T),
    /// Non-success HTTP status, optional Stripe-Should-Retry value and caller-visible error.
    Rejected(u16, Option<bool>, E),
    /// Transport failure, incomplete body or per-attempt timeout.
    Transport(E),
    /// Local error that cannot be retried.
    Fatal(E),
}

/// The only effects requested of the caller.
#[derive(Debug)]
#[must_use = "dropping the action abandons this operation"]
pub enum Action<R, T, E> {
    /// Dispatch with a fresh clock reading immediately before sending.
    Send(Ready<R, E>),
    /// Wait until the deadline and report the actual wakeup time.
    Wait(Waiting<R, E>),
    /// Return this result without another send.
    Done(Result<T, E>),
}

/// A single-use dispatch permit. No request is accessible before dispatch.
///
/// ```compile_fail,E0382
/// use stripe_client_core::retry::Ready;
/// fn twice(permit: Ready<(), ()>) {
///     let _ = permit.dispatch(std::time::Duration::ZERO);
///     let _ = permit.dispatch(std::time::Duration::ZERO);
/// }
/// ```
/// ```compile_fail,E0599
/// use stripe_client_core::retry::{Event, Ready};
/// fn skip_dispatch(permit: Ready<(), ()>) {
///     let _ = permit.finish(Event::<(), ()>::Success(()), std::time::Duration::ZERO);
/// }
/// ```
#[must_use = "dispatch or abandon this request"]
pub struct Ready<R, E> {
    method: StripeMethod,
    attempt: Attempt<R>,
    last_error: Option<E>,
}

/// A dispatched attempt. Only this state can accept a completion.
///
/// ```compile_fail,E0382
/// use stripe_client_core::retry::{Event, InFlight};
/// fn twice(flight: InFlight<()>) {
///     let _ = flight.finish(Event::<(), ()>::Success(()), std::time::Duration::ZERO);
///     let _ = flight.finish(Event::<(), ()>::Success(()), std::time::Duration::ZERO);
/// }
/// ```
#[must_use = "finish the exchange or abandon the operation"]
pub struct InFlight<R> {
    method: StripeMethod,
    attempt: Attempt<R>,
}

/// A delayed retry, without permission to dispatch.
///
/// ```compile_fail,E0599
/// use stripe_client_core::retry::Waiting;
/// fn skip_wait(wait: Waiting<(), ()>) {
///     let _ = wait.dispatch(std::time::Duration::ZERO);
/// }
/// ```
#[must_use = "report the wakeup time or abandon this retry"]
pub struct Waiting<R, E> {
    method: StripeMethod,
    delay: Delay<R>,
    error: E,
}

// Prepared requests and previous errors can contain sensitive data.
impl<R, E> fmt::Debug for Ready<R, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ready").field("number", &self.attempt.number).finish_non_exhaustive()
    }
}

impl<R> fmt::Debug for InFlight<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InFlight").field("number", &self.attempt.number).finish_non_exhaustive()
    }
}

impl<R, E> fmt::Debug for Waiting<R, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Waiting").field("deadline", &self.delay.deadline).finish_non_exhaustive()
    }
}

impl<R, E> Ready<R, E> {
    /// Start a logical request, or return `None` for a zero attempt budget.
    pub fn start(method: StripeMethod, strategy: RequestStrategy, request: R) -> Option<Self> {
        Attempt::start(strategy, request).map(|attempt| Self { method, attempt, last_error: None })
    }

    /// Release one native request and the token needed to complete its exchange.
    /// The clone must preserve the prepared body, headers and request identity.
    ///
    /// # Errors
    /// Returns the latest error without cloning the request if a POST retry has expired.
    pub fn dispatch(self, now: Duration) -> Result<(InFlight<R>, R), E>
    where
        R: Clone,
    {
        if let Some(error) = self.last_error
            && !within_window(self.method, now)
        {
            return Err(error);
        }
        let request = self.attempt.request.clone();
        Ok((InFlight { method: self.method, attempt: self.attempt }, request))
    }

    /// Abandon the request. Equivalent to dropping this permit.
    pub fn cancel(self) {}
}

impl<R> InFlight<R> {
    /// One-based number of this exchange within the logical request.
    pub fn number(&self) -> u32 {
        self.attempt.number
    }

    /// Complete the exchange and apply the retry policy, including the replay window.
    pub fn finish<T, E>(self, event: Event<T, E>, now: Duration) -> Action<R, T, E> {
        Action::checked(self.attempt.finish(event, now), self.method, now)
    }
}

impl<R, E> Waiting<R, E> {
    /// Earliest permitted send time, relative to the caller's monotonic origin.
    pub fn deadline(&self) -> Duration {
        self.delay.deadline
    }

    /// An early wakeup stays pending. An expired retry returns the last error.
    pub fn advance<T>(self, now: Duration) -> Action<R, T, E> {
        let next = match self.delay.resume(now) {
            Ok(attempt) => Next::Send(attempt, self.error),
            Err(delay) => Next::Wait(delay, self.error),
        };
        Action::checked(next, self.method, now)
    }

    /// Abandon the retry. Equivalent to dropping this state.
    pub fn cancel(self) {}
}

impl<R, T, E> Action<R, T, E> {
    fn checked(next: Next<R, T, E>, method: StripeMethod, now: Duration) -> Self {
        match next.check(method, now) {
            Next::Send(attempt, error) => {
                Self::Send(Ready { method, attempt, last_error: Some(error) })
            }
            Next::Wait(delay, error) => Self::Wait(Waiting { method, delay, error }),
            Next::Done(result) => Self::Done(result),
        }
    }
}

// Intermediate policy decisions are private: no caller can skip the window check.
struct Attempt<R> {
    strategy: RequestStrategy,
    request: R,
    number: u32,
    delay: Option<Duration>,
}

enum Next<R, T, E> {
    Send(Attempt<R>, E),
    Wait(Delay<R>, E),
    Done(Result<T, E>),
}

/// Stripe v1 POST idempotency retention is not guaranteed beyond 24 hours.
/// Elapsed time is measured from the start of this logical request.
pub fn within_window(method: StripeMethod, elapsed: Duration) -> bool {
    match method {
        StripeMethod::Post => elapsed.as_nanos() < 86_400_000_000_000,
        StripeMethod::Get | StripeMethod::Delete => true,
    }
}

impl<R, T, E> Next<R, T, E> {
    fn check(self, method: StripeMethod, elapsed: Duration) -> Self {
        match self {
            Self::Send(attempt, error) => {
                if within_window(method, elapsed) {
                    Self::Send(attempt, error)
                } else {
                    Self::Done(Err(error))
                }
            }
            Self::Wait(wait, error) => {
                if within_window(method, elapsed) && within_window(method, wait.deadline) {
                    Self::Wait(wait, error)
                } else {
                    Self::Done(Err(error))
                }
            }
            Self::Done(result) => Self::Done(result),
        }
    }
}

struct Delay<R> {
    deadline: Duration,
    attempt: Attempt<R>,
}

impl<R> Delay<R> {
    fn resume(self, now: Duration) -> Result<Attempt<R>, Self> {
        if now.as_nanos() < self.deadline.as_nanos() { Err(self) } else { Ok(self.attempt) }
    }
}

/// Whether an HTTP response should be delivered for resource decoding.
pub fn is_success(status: u16) -> bool {
    if status < 200 {
        return false;
    }
    status < 300
}

impl<R> Attempt<R> {
    fn start(strategy: RequestStrategy, request: R) -> Option<Self> {
        Self::schedule(strategy, request, 0, None, None)
    }

    fn schedule(
        strategy: RequestStrategy,
        request: R,
        completed: u32,
        status: Option<u16>,
        header: Option<bool>,
    ) -> Option<Self> {
        match strategy.test(status, header, completed) {
            Outcome::Stop => None,
            // Continue implies completed is strictly below the strategy's u32 budget.
            Outcome::Continue(delay) => {
                Some(Self { strategy, request, number: completed + 1, delay })
            }
        }
    }

    fn finish<T, E>(self, event: Event<T, E>, now: Duration) -> Next<R, T, E> {
        let (status, header, error) = match event {
            Event::Success(value) => return Next::Done(Ok(value)),
            Event::Fatal(error) => return Next::Done(Err(error)),
            Event::Transport(error) => (None, None, error),
            Event::Rejected(status, header, error) => (Some(status), header, error),
        };
        match Self::schedule(self.strategy, self.request, self.number, status, header) {
            Some(attempt) => match attempt.delay {
                None => Next::Send(attempt, error),
                Some(delay) => match now.checked_add(delay) {
                    Some(deadline) => Next::Wait(Delay { deadline, attempt }, error),
                    None => Next::Done(Err(error)),
                },
            },
            None => Next::Done(Err(error)),
        }
    }
}
