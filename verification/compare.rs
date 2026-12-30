//! Compare the executable Lean oracle with production RequestStrategy::test.
use std::io::{self, BufRead};
use std::time::Duration;

use stripe_client_core::{IdempotencyKey, Outcome, RequestStrategy};

// Independent oracle: representable delays are individual bits, not powers computed by multiplication.
fn check(strategy: &RequestStrategy, status: Option<u16>, header: Option<bool>, done: u32) {
    use RequestStrategy::*;
    let allowed = status.is_none_or(|s| s / 100 != 2)
        && header.unwrap_or_else(|| {
            status.is_none_or(|s| [409, 424, 429, 500, 501, 502, 503, 504].contains(&s))
        });
    let limit = match strategy {
        Once | Idempotent(_) => 1,
        Retry(n) => *n,
        ExponentialBackoff(n) => (*n).min(65),
    };
    let expected = if !allowed || done >= limit {
        Outcome::Stop
    } else if matches!(strategy, ExponentialBackoff(_)) && done > 0 {
        Outcome::Continue(Some(Duration::from_secs(1u64 << (done - 1))))
    } else {
        Outcome::Continue(None)
    };
    assert_eq!(
        strategy.test(status, header, done),
        expected,
        "{strategy:?} {status:?} {header:?} {done}"
    );
}

fn sweep(patched: bool) {
    use RequestStrategy::*;
    let headers = [None, Some(false), Some(true)];
    let strategies =
        [Once, Idempotent(IdempotencyKey::new("fixed").unwrap()), Retry(2), ExponentialBackoff(2)];
    for s in (0..=u16::MAX).map(Some).chain([None]) {
        for h in headers {
            for strategy in &strategies {
                for k in 0..=2 {
                    check(strategy, s, h, k);
                }
            }
        }
    }
    // All length-six scripts: transport failure, transient rejection, success,
    // affirmative retry override, and explicit veto.
    let events = [
        (None, None),
        (Some(503), None),
        (Some(200), None),
        (Some(400), Some(true)),
        (Some(429), Some(false)),
    ];
    for script in 0..5usize.pow(6) {
        let digits = [1, 5, 25, 125, 625, 3125].map(|place| script / place % 5);
        let prefix = digits.iter().position(|&d| d == 2 || d == 4).map_or(6, |i| i + 1);
        for limit in 0..=6 {
            let mut previous = (None, None);
            let mut waits = Vec::new();
            for digit in digits {
                match ExponentialBackoff(limit).test(previous.0, previous.1, waits.len() as u32) {
                    Outcome::Stop => break,
                    Outcome::Continue(wait) => waits.push(wait.unwrap_or_default().as_secs()),
                }
                previous = events[digit];
            }
            assert_eq!(
                waits,
                &[0, 1, 2, 4, 8, 16][..prefix.min(limit as usize)],
                "script {script}, limit {limit}"
            );
        }
    }
    println!("15,625 mixed scripts × 7 budgets matched");
    let mut seed = 0x943_424_429_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    for i in 0..1_000_000 {
        let n = [next(), next() % 69, u32::MAX, u32::MAX - 1][i % 4];
        let k = match next() % 6 {
            0 => n,
            1 => n.saturating_sub(1),
            2 => n.saturating_add(1),
            3 => next() % 69,
            4 => 0,
            _ => next(),
        };
        let s = [None, Some(next() as u16), Some(409), Some(504)][(next() % 4) as usize];
        let h = headers[(next() % 3) as usize];
        check(&Retry(n), s, h, k);
        check(&ExponentialBackoff(if patched { n } else { n.min(65) }), s, h, k);
    }
    println!(
        "65,537 statuses × 3 headers × 4 strategies × 3 counts; 1,000,000 seeded pairs matched"
    );
}

fn main() {
    let patched = std::env::args().nth(1).as_deref() == Some("checked");
    let mut limits: Vec<u32> = (0..66).collect();
    if patched {
        limits.extend([66, 67, u32::MAX]);
    }
    let mut rows = io::stdin().lock().lines();
    let mut count = 0;
    for n in limits {
        for k in 0..68 {
            for (status, header) in [
                (None, None),
                (Some(429), None),
                (Some(503), Some(true)),
                (Some(500), Some(false)),
                (Some(400), Some(true)),
                (Some(200), None),
            ] {
                let expected = rows.next().expect("missing Lean decision").unwrap();
                let actual = match RequestStrategy::ExponentialBackoff(n).test(status, header, k) {
                    Outcome::Stop => "stop".to_string(),
                    Outcome::Continue(None) => "0".to_string(),
                    Outcome::Continue(Some(d)) => {
                        assert!(!d.is_zero());
                        assert_eq!(d.subsec_nanos(), 0);
                        d.as_secs().to_string()
                    }
                };
                let status = status.map_or_else(|| "-".to_owned(), |s| s.to_string());
                let header = header.map_or_else(|| "-".to_owned(), |h| h.to_string());
                assert_eq!(format!("{n} {k} {status} {header} {actual}"), expected);
                count += 1;
            }
        }
    }
    assert!(rows.next().is_none(), "unexpected extra Lean decision");
    println!("{count} Lean decisions matched");
    sweep(patched);
}
