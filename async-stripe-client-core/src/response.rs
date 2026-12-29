//! Normalize a single exchange without performing I/O or selecting a runtime.
use std::fmt;
use std::future::Future;

use bytes::Bytes;
use stripe_shared::ApiErrors;

use crate::PreparedRequest;
use crate::retry::{Event, is_success};

/// HTTP only: one exchange, including reading the response body. Do not retry here.
pub trait Transport {
    /// Native replayable request, built once per logical operation.
    type Request: Clone + Send;
    /// Unread native response body. The head must be returned before reading it.
    type Body: Send;
    /// Adapter-specific I/O error.
    type Error;
    /// Convert the immutable plan to native HTTP types.
    ///
    /// # Errors
    /// Invalid native URL or headers; these errors are not retried.
    fn prepare(&self, plan: &PreparedRequest<'_>) -> Result<Self::Request, Self::Error>;
    /// Send once and return as soon as the final status and headers are available.
    fn send(
        &self,
        request: Self::Request,
    ) -> impl Future<Output = Result<(ResponseHead, Self::Body), Self::Error>> + Send;
    /// Read the body without issuing another request. Shares the send's timeout budget.
    fn read_body(
        &self,
        body: Self::Body,
    ) -> impl Future<Output = Result<Bytes, Self::Error>> + Send;
}

/// Protocol observations that survive a body error or timeout. No raw headers are retained.
#[derive(Clone, Copy, Debug)]
pub struct ResponseHead {
    status: u16,
    hint: Option<bool>,
}

/// A complete response.
pub struct RawResponse {
    head: ResponseHead,
    body: Bytes,
}

impl fmt::Debug for RawResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RawResponse").field("status", &self.head.status).finish_non_exhaustive()
    }
}

/// The result of an unsuccessful exchange, before mapping to the caller's error type.
#[derive(Debug)]
pub enum Failure<E> {
    /// A decoded API error and the original status.
    Api(Box<ApiErrors>, u16),
    /// A malformed response.
    Decode(&'static str),
    /// An I/O failure while sending or reading a response.
    Transport(E),
    /// The runtime expired the per-attempt deadline.
    Timeout,
}

/// Input from the timed executor. A timeout is distinct from an incomplete HTTP response.
#[derive(Debug)]
pub enum Exchange<E> {
    /// A complete HTTP response.
    Response(RawResponse),
    /// Sending failed before a response head was available.
    Transport(E),
    /// The attempt timed out before a response head was available.
    Timeout,
    /// The response body could not be read to completion.
    BodyError(ResponseHead, E),
    /// The attempt timed out after receiving the response head.
    BodyTimeout(ResponseHead),
}

// Only names are folded. Values are exact byte strings, even for non-UTF8 input.
fn field_matches(bytes: &[u8], expected: &[u8], fold: bool) -> bool {
    if bytes.len() != expected.len() {
        return false;
    }
    let mut i = 0;
    while i < bytes.len() {
        let byte = if fold { bytes[i].to_ascii_lowercase() } else { bytes[i] };
        if byte != expected[i] {
            return false;
        }
        i += 1;
    }
    true
}

#[test]
fn raw_header_bytes_agree_with_standard_ascii_comparison() {
    let name = b"stripe-should-retry";
    let head = ResponseHead { status: 503, hint: None };
    for replacement in 0..=u8::MAX {
        for i in 0..name.len() {
            let mut altered = *name;
            altered[i] = replacement;
            let actual = head.observe(&altered, b"false");
            assert_eq!(actual.status, 503);
            assert_eq!(actual.hint, altered.eq_ignore_ascii_case(name).then_some(false));
        }
        for value in [&b"true"[..], b"false"] {
            for i in 0..value.len() {
                let mut altered = value.to_vec();
                altered[i] = replacement;
                let expected = (altered == value).then_some(value == b"true");
                assert_eq!(head.observe(name, &altered).hint, expected);
            }
        }
    }
    for unrelated in ["", "stripe-should-retr", "stripe-should-retry-", "ſtripe-should-retry"] {
        let fields = [(unrelated, &b"false"[..]), ("Stripe-Should-Retry", b"true")];
        assert_eq!(ResponseHead::new(400, fields).hint, Some(true));
    }
}

impl ResponseHead {
    fn observe(self, name: &[u8], value: &[u8]) -> Self {
        if matches!(self.hint, Some(false)) || !field_matches(name, b"stripe-should-retry", true) {
            return self;
        }
        let hint = if field_matches(value, b"false", false) {
            Some(false)
        } else if field_matches(value, b"true", false) {
            Some(true)
        } else {
            self.hint
        };
        Self { status: self.status, hint }
    }

    /// Supply all header fields, including repeated values. A veto always wins;
    /// malformed or absent guidance supplies no hint.
    pub fn new<'a>(status: u16, headers: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Self {
        let mut head = Self { status, hint: None };
        for (name, value) in headers {
            head = head.observe(name.as_bytes(), value);
        }
        head
    }

    /// Attach a fully read body without parsing headers again.
    pub fn complete(self, body: Bytes) -> RawResponse {
        RawResponse { head: self, body }
    }
}

impl RawResponse {
    /// Construct a complete response from already buffered bytes.
    pub fn new<'a>(
        status: u16,
        headers: impl IntoIterator<Item = (&'a str, &'a [u8])>,
        body: Bytes,
    ) -> Self {
        ResponseHead::new(status, headers).complete(body)
    }
}

// Losing the body must not erase a known success or an explicit veto. Otherwise
// preserve the transport-failure policy, including the caller's attempt budget.
fn interrupted<T, E>(head: ResponseHead, error: E) -> Event<T, E> {
    if is_success(head.status) || matches!(head.hint, Some(false)) {
        Event::Fatal(error)
    } else {
        Event::Transport(error)
    }
}

enum ResponseKind {
    Deliver,
    Reject(u16, Option<bool>),
    Malformed,
}

fn classify(status: u16, hint: Option<bool>, invalid_utf8: bool) -> ResponseKind {
    if is_success(status) {
        ResponseKind::Deliver
    } else if invalid_utf8 {
        // Retry guidance is independent of whether we can decode the error body.
        match hint {
            Some(true) => ResponseKind::Reject(status, hint),
            _ => ResponseKind::Malformed,
        }
    } else {
        ResponseKind::Reject(status, hint)
    }
}

fn completed<T, E>(head: ResponseHead, invalid_utf8: bool, body: T, error: E) -> Event<T, E> {
    match classify(head.status, head.hint, invalid_utf8) {
        ResponseKind::Deliver => Event::Success(body),
        ResponseKind::Malformed => Event::Fatal(error),
        ResponseKind::Reject(status, hint) => Event::Rejected(status, hint, error),
    }
}

impl<E> Exchange<E> {
    /// Classify before resource decoding. Never retry a malformed 2xx resource.
    pub fn into_event(self) -> Event<Bytes, Failure<E>> {
        let response = match self {
            Self::Response(response) => response,
            Self::Transport(error) => return Event::Transport(Failure::Transport(error)),
            Self::Timeout => return Event::Transport(Failure::Timeout),
            Self::BodyError(head, error) => return interrupted(head, Failure::Transport(error)),
            Self::BodyTimeout(head) => return interrupted(head, Failure::Timeout),
        };
        let RawResponse { head, body } = response;
        let text = if is_success(head.status) { None } else { std::str::from_utf8(&body).ok() };
        let invalid = text.is_none();
        let error = match text {
            None => Failure::Decode("Response was not valid UTF-8"),
            Some(s) => match miniserde::json::from_str::<stripe_shared::Error>(s) {
                Ok(e) => Failure::Api(e.error, head.status),
                Err(_) => Failure::Decode("error deserializing Stripe error"),
            },
        };
        completed(head, invalid, body, error)
    }
}
