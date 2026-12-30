//! Finite refinement check for verification/Retry.lean. Limits count sends, not retries.
use std::time::Duration;

use stripe_client_core::{IdempotencyKey, Outcome, RequestStrategy};

#[test]
fn retry_contract() {
    // Generate the schedule by doubling, independently of the implementation's exponent.
    let mut schedule = vec![None];
    let mut seconds = 1_u64;
    loop {
        schedule.push(Some(Duration::from_secs(seconds)));
        let Some(next) = seconds.checked_mul(2) else { break };
        seconds = next;
    }
    assert_eq!(schedule.len(), 65);
    for limit in 0..=65 {
        for done in 0..=66 {
            let expected = if done >= limit {
                Outcome::Stop
            } else {
                Outcome::Continue(schedule[done as usize])
            };
            assert_eq!(
                RequestStrategy::ExponentialBackoff(limit).test(None, None, done),
                expected,
                "limit={limit} done={done}"
            );
        }
    }
    // Check every status and header combination at each decision boundary.
    let strategies = [
        RequestStrategy::Once,
        RequestStrategy::Idempotent(IdempotencyKey::new("synthetic").unwrap()),
        RequestStrategy::Retry(3),
        RequestStrategy::ExponentialBackoff(3),
    ];
    for status in (0..=u16::MAX).map(Some).chain([None]) {
        for header in [None, Some(false), Some(true)] {
            let permitted = match header {
                Some(true) => status.is_none_or(|s| s / 100 != 2),
                Some(false) => false,
                None => {
                    status.is_none_or(|s| [409, 424, 429, 500, 501, 502, 503, 504].contains(&s))
                }
            };
            for strategy in &strategies {
                let limit = match strategy {
                    RequestStrategy::Once | RequestStrategy::Idempotent(_) => 1,
                    _ => 3,
                };
                for done in 0..=3 {
                    let expected = if !permitted || done >= limit {
                        Outcome::Stop
                    } else if matches!(strategy, RequestStrategy::ExponentialBackoff(_)) {
                        Outcome::Continue(schedule[done as usize])
                    } else {
                        Outcome::Continue(None)
                    };
                    assert_eq!(
                        strategy.test(status, header, done),
                        expected,
                        "{strategy:?} status={status:?} header={header:?} done={done}"
                    );
                }
            }
        }
    }
}
