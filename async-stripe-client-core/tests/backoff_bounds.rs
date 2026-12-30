use std::time::Duration;

use stripe_client_core::{Outcome, RequestStrategy};

#[test]
fn backoff_stops_before_seconds_overflow() {
    let strategy = RequestStrategy::ExponentialBackoff(66);
    assert_eq!(
        strategy.test(None, None, 64),
        Outcome::Continue(Some(Duration::from_secs(1 << 63)))
    );
    assert_eq!(strategy.test(Some(503), Some(true), 65), Outcome::Stop);
    assert_eq!(strategy.test(None, None, 66), Outcome::Stop);
    assert_eq!(
        RequestStrategy::ExponentialBackoff(u32::MAX).test(None, None, u32::MAX - 1),
        Outcome::Stop
    );
}
