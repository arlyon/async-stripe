#![no_main]
use std::time::Duration;

use libfuzzer_sys::fuzz_target;
use stripe_client_core::response::{Exchange, Failure, ResponseHead};
use stripe_client_core::retry::{Action, Ready};
use stripe_client_core::{RequestStrategy, StripeMethod};

fuzz_target!(|input: &[u8]| {
    let [code, hint, done, elapsed, tail @ ..] = input else { return };
    let status = [200, 201, 299, 300, 400, 409, 424, 429, 500, 504, 505][*code as usize % 11];
    let value: &[u8] = match hint % 4 {
        0 => b"true",
        1 => b"false",
        2 => b"",
        _ => tail,
    };
    let head = ResponseHead::new(status, [("Stripe-Should-Retry", value)]);
    let interrupted = *done & 0x80 != 0;
    let event = if !interrupted {
        Exchange::Response(head.complete(tail.to_vec().into()))
    } else if *done & 0x40 == 0 {
        Exchange::BodyError(head, ())
    } else {
        Exchange::BodyTimeout(head)
    }
    .into_event();
    let limit = 1 + u32::from(*done % 3);
    let (flight, _) = Ready::<_, Failure<()>>::start(
        StripeMethod::Post,
        RequestStrategy::ExponentialBackoff(limit),
        123,
    )
    .unwrap()
    .dispatch(Duration::ZERO)
    .unwrap();
    let now = Duration::from_secs(86390 + u64::from(*elapsed % 20));
    let retry = match value {
        b"false" => false,
        b"true" => true,
        _ => {
            interrupted
                || (matches!(status, 409 | 424 | 429 | 500..=504)
                    && std::str::from_utf8(tail).is_ok())
        }
    };
    let success = (200..300).contains(&status);
    let wait = !success && retry && limit > 1 && now.as_secs() < 86399;
    match flight.finish(event, now) {
        Action::Done(Ok(body)) => {
            assert!(success && !interrupted);
            assert_eq!(&body[..], tail);
        }
        Action::Done(Err(error)) => {
            assert!((!success || interrupted) && !wait);
            if interrupted {
                assert!(if *done & 0x40 == 0 {
                    matches!(error, Failure::Transport(()))
                } else {
                    matches!(error, Failure::Timeout)
                });
            }
        }
        Action::Send(_) => panic!("immediate exponential retry"),
        Action::Wait(w) => {
            assert!(wait);
            let at = w.deadline();
            assert_eq!(at, now + Duration::from_secs(1));
            let Action::Wait(w) = w.advance::<()>(now) else { panic!("early release") };
            let Action::Send(ready) = w.advance::<()>(at) else { panic!("missed deadline") };
            let dispatch = at + Duration::from_secs(u64::from(*code % 12));
            let result = ready.dispatch(dispatch);
            if dispatch.as_secs() >= 86400 {
                assert!(result.is_err());
            } else {
                let (flight, request) = result.unwrap();
                assert_eq!(flight.number(), 2);
                assert_eq!(request, 123);
            }
        }
    }
});
