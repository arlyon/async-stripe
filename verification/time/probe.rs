#![no_std]
use core::time::Duration;

pub fn make(s: u64) -> Duration {
    Duration::from_secs(s)
}

pub fn ticks(d: Duration) -> u128 {
    d.as_nanos()
}

pub fn add(x: Duration, y: Duration) -> Option<Duration> {
    x.checked_add(y)
}
