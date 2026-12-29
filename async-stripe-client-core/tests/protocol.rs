use std::time::Duration;

use stripe_client_core::retry::{Action, Event, Ready, is_success};
use stripe_client_core::{IdempotencyKey, RequestStrategy, StripeMethod};

#[test]
fn success_is_exactly_2xx() {
    for status in 0..=u16::MAX {
        assert_eq!(is_success(status), status / 100 == 2);
    }
}

#[test]
fn exhaustive_protocol_traces() {
    // Independent oracle: a script ends at its first terminal digit or its budget.
    // Unique response indices distinguish the latest error from a stale one.
    for limit in 0..=5 {
        for (strategy, budget, backoff) in [
            (RequestStrategy::Once, 1, false),
            (RequestStrategy::Idempotent(IdempotencyKey::new("fixed").unwrap()), 1, false),
            (RequestStrategy::Retry(limit), limit, false),
            (RequestStrategy::ExponentialBackoff(limit), limit, true),
        ] {
            for script in 0..6u32.pow(5) {
                let request = ("fixed-key", script.to_be_bytes());
                let Some(mut ready) =
                    Ready::<_, u32>::start(StripeMethod::Post, strategy.clone(), request)
                else {
                    assert_eq!(budget, 0);
                    continue;
                };
                let mut digits = script;
                for i in 1..=5 {
                    assert!(i <= budget);
                    let now = Duration::from_millis(u64::from(i) * 10_001);
                    let (flight, sent) = ready.dispatch(now).unwrap();
                    assert_eq!(flight.number(), i);
                    assert_eq!(sent, request);
                    let digit = digits % 6;
                    digits /= 6;
                    let event = match digit {
                        0 => Event::Transport(i),
                        1 => Event::Rejected(503, Some(true), i),
                        2 => Event::Success(i),
                        3 => Event::Fatal(i),
                        4 => Event::Rejected(429, Some(false), i),
                        _ => Event::Rejected(400, Some(true), i),
                    };
                    let terminal = (2..=4).contains(&digit) || i == budget;
                    ready = match flight.finish(event, now) {
                        Action::Send(next) => {
                            assert!(!terminal && !backoff, "script {script}, attempt {i}");
                            next
                        }
                        Action::Wait(pending) => {
                            assert!(!terminal && backoff);
                            let deadline = now + Duration::from_secs(1 << (i - 1));
                            assert_eq!(pending.deadline(), deadline);
                            let Action::Wait(early) =
                                pending.advance::<()>(deadline - Duration::from_nanos(1))
                            else {
                                panic!("early release")
                            };
                            assert_eq!(early.deadline(), deadline);
                            let Action::Send(next) = early.advance::<()>(deadline) else {
                                panic!("missed deadline")
                            };
                            next
                        }
                        Action::Done(result) => {
                            assert!(terminal, "script {script}, attempt {i}");
                            assert_eq!(result, if digit == 2 { Ok(i) } else { Err(i) });
                            break;
                        }
                    };
                }
            }
        }
    }
}

#[test]
fn cancellation_and_expiry_never_clone_or_expose_a_request() {
    use std::cell::Cell;

    struct Request<'a>(&'a Cell<u32>);
    impl Clone for Request<'_> {
        fn clone(&self) -> Self {
            self.0.set(self.0.get() + 1);
            Self(self.0)
        }
    }

    let clones = Cell::new(0);
    let start = || {
        Ready::<_, &str>::start(
            StripeMethod::Post,
            RequestStrategy::ExponentialBackoff(3),
            Request(&clones),
        )
        .unwrap()
    };
    start().cancel();
    drop(start());
    assert_eq!(clones.get(), 0);

    let wait = || {
        let (flight, _) = start().dispatch(Duration::ZERO).unwrap();
        let Action::Wait(wait) =
            flight.finish(Event::<(), _>::Transport("private"), Duration::ZERO)
        else {
            panic!()
        };
        assert!(!format!("{wait:?}").contains("private"));
        wait
    };
    wait().cancel();
    assert_eq!(clones.get(), 1);
    let Action::Send(ready) = wait().advance::<()>(Duration::from_secs(1)) else { panic!() };
    assert!(!format!("{ready:?}").contains("private"));
    let (flight, _) = ready.dispatch(Duration::from_secs(1)).unwrap();
    let Action::Wait(wait) =
        flight.finish(Event::<(), _>::Transport("latest"), Duration::from_secs(1))
    else {
        panic!()
    };
    let Action::Send(ready) = wait.advance::<()>(Duration::from_secs(3)) else { panic!() };
    assert!(matches!(ready.dispatch(Duration::from_secs(86_400)), Err("latest")));
    assert_eq!(clones.get(), 3);
}

#[test]
fn maximum_budget_stops_at_duration_boundary() {
    let mut ready = Ready::<_, u32>::start(
        StripeMethod::Get,
        RequestStrategy::ExponentialBackoff(u32::MAX),
        (),
    )
    .unwrap();
    let mut now = Duration::ZERO;
    for number in 1..=65 {
        let (flight, ()) = ready.dispatch(now).unwrap();
        assert_eq!(flight.number(), number);
        let action = flight.finish(Event::<(), _>::Transport(number), now);
        if number == 65 {
            assert!(matches!(action, Action::Done(Err(65))));
            return;
        }
        let Action::Wait(wait) = action else { panic!("stopped at {number}") };
        now += Duration::from_secs(1 << (number - 1));
        assert_eq!(wait.deadline(), now);
        let Action::Send(next) = wait.advance::<()>(now) else { panic!() };
        ready = next;
    }
}

#[test]
fn regression_and_overflow_never_authorize_early_sends() {
    let start = || {
        Ready::<_, &str>::start(
            StripeMethod::Get,
            RequestStrategy::ExponentialBackoff(2),
            "same key",
        )
        .unwrap()
        .dispatch(Duration::ZERO)
        .unwrap()
        .0
    };
    let event = || Event::<(), _>::Transport("last error");
    let Action::Wait(wait) = start().finish(event(), Duration::from_millis(1234)) else { panic!() };
    let Action::Wait(wait) = wait.advance::<()>(Duration::ZERO) else { panic!() };
    let Action::Wait(wait) = wait.advance::<()>(Duration::from_millis(2233)) else { panic!() };
    assert_eq!(wait.deadline(), Duration::from_millis(2234));
    let now = Duration::from_secs(3);
    let Action::Send(ready) = wait.advance::<()>(now) else { panic!() };
    assert_eq!(ready.dispatch(now).unwrap().1, "same key");
    assert!(matches!(start().finish(event(), Duration::MAX), Action::Done(Err("last error"))));
}
