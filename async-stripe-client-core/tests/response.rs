use std::time::Duration;

use bytes::Bytes;
use stripe_client_core::response::{Exchange, Failure, RawResponse, ResponseHead};
use stripe_client_core::retry::{Action, Event, Ready, within_window};
use stripe_client_core::{RequestStrategy, StripeMethod};

fn response(status: u16, hints: &[&[u8]], body: &'static [u8]) -> Event<Bytes, Failure<()>> {
    let headers = hints.iter().map(|&h| ("StRiPe-ShOuLd-ReTrY", h));
    Exchange::Response(RawResponse::new(status, headers, Bytes::from_static(body))).into_event()
}

#[test]
fn status_header_and_decode_precedence() {
    for status in 200..300 {
        assert!(matches!(response(status, &[b"true"], b"\xff"), Event::Success(_)));
    }
    for (hints, expected) in [
        (vec![&b"true"[..]], Some(true)),
        (vec![b"false"], Some(false)),
        (vec![b"false", b"true"], Some(false)),
        (vec![b"true", b"false"], Some(false)),
        (vec![b"no", b"\xff"], None),
        (vec![], None),
    ] {
        let event = response(400, &hints, b"{");
        assert!(
            matches!(event, Event::Rejected(400, hint, Failure::Decode(_)) if hint == expected)
        );
        let (first, ()) =
            Ready::<_, Failure<()>>::start(StripeMethod::Post, RequestStrategy::Retry(2), ())
                .unwrap()
                .dispatch(Duration::ZERO)
                .unwrap();
        assert_eq!(
            matches!(first.finish(event, Duration::ZERO), Action::Send(_)),
            expected == Some(true)
        );
    }
    assert!(matches!(response(503, &[], b"\xff"), Event::Fatal(Failure::Decode(_))));
    assert!(matches!(
        response(400, &[b"true"], b"\xff"),
        Event::Rejected(400, Some(true), Failure::Decode(_))
    ));
    assert!(matches!(
        response(409, &[], br#"{"error":{"type":"invalid_request_error","message":"busy"}}"#),
        Event::Rejected(409, None, Failure::Api(_, 409))
    ));
    assert!(matches!(Exchange::<()>::Timeout.into_event(), Event::Transport(Failure::Timeout)));
    assert!(matches!(
        Exchange::Transport(42).into_event(),
        Event::Transport(Failure::Transport(42))
    ));
}

#[test]
fn interrupted_responses_preserve_the_head_and_original_error() {
    for status in 0..=u16::MAX {
        for value in [None, Some(&b"true"[..]), Some(&b"false"[..])] {
            let head = ResponseHead::new(status, value.map(|v| ("Stripe-Should-Retry", v)));
            let terminal = status / 100 == 2 || value == Some(&b"false"[..]);
            let read = Exchange::BodyError(head, 42).into_event();
            let timeout = Exchange::<i32>::BodyTimeout(head).into_event();
            if terminal {
                assert!(matches!(read, Event::Fatal(Failure::Transport(42))));
                assert!(matches!(timeout, Event::Fatal(Failure::Timeout)));
            } else {
                assert!(matches!(read, Event::Transport(Failure::Transport(42))));
                assert!(matches!(timeout, Event::Transport(Failure::Timeout)));
            }
        }
    }
}

#[test]
fn post_window_excludes_boundary_and_preserves_latest_error() {
    use StripeMethod::*;
    let end = Duration::from_secs(24 * 60 * 60);
    let tick = Duration::from_nanos(1);
    let first = |method, s| {
        Ready::<_, i32>::start(method, s, "same").unwrap().dispatch(Duration::ZERO).unwrap().0
    };
    let failure = || Event::<(), _>::Transport(42);
    for now in [Duration::ZERO, end - tick, end, end + tick, Duration::MAX] {
        for method in [Post, Get, Delete] {
            let valid = !matches!(method, Post) || now < end;
            assert_eq!(within_window(method, now), valid);
            let next = first(method, RequestStrategy::Retry(2)).finish(failure(), now);
            assert_eq!(matches!(next, Action::Send(_)), valid);
            assert_eq!(matches!(next, Action::Done(Err(42))), !valid);
            let Action::Send(ready) =
                first(method, RequestStrategy::Retry(2)).finish(failure(), Duration::ZERO)
            else {
                panic!()
            };
            let sent = ready.dispatch(now);
            assert_eq!(matches!(sent, Ok((_, "same"))), valid);
            assert_eq!(matches!(sent, Err(42)), !valid);
        }
    }
    let backoff = |m, t| first(m, RequestStrategy::ExponentialBackoff(2)).finish(failure(), t);
    let exact = end - Duration::from_secs(1);
    assert!(matches!(backoff(Post, exact), Action::Done(Err(42))));
    assert!(matches!(backoff(Get, exact), Action::Wait(_)));
    let wait = || {
        let Action::Wait(w) = backoff(Post, exact - tick) else { panic!() };
        w
    };
    assert!(matches!(wait().advance::<()>(end), Action::Done(Err(42))));
    let Action::Send(ready) = wait().advance::<()>(end - tick) else { panic!() };
    assert!(matches!(ready.dispatch(end), Err(42)));
    let done = first(Post, RequestStrategy::Retry(2)).finish(Event::<_, ()>::Success(7), end);
    assert!(matches!(done, Action::Done(Ok(7))));
}
