//! A monotonic clock that keeps counting while the computer sleeps.
// std::time::Instant uses CLOCK_UPTIME_RAW on macOS and CLOCK_MONOTONIC on
// Linux, and both stop during sleep, so a closed laptop froze the timer.
// The wall clock does count sleep, but the user or NTP can move it.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub fn now() -> Duration {
    // A clock that fails once keeps failing, so we stay on Instant from
    // then on and never mix two clocks inside one phase.
    static UNAVAILABLE: AtomicBool = AtomicBool::new(false);
    if !UNAVAILABLE.load(Ordering::Relaxed) {
        if let Some(now) = sleep_aware_now() {
            return now;
        }
        UNAVAILABLE.store(true, Ordering::Relaxed);
    }
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "android"))]
fn sleep_aware_now() -> Option<Duration> {
    // macOS documents CLOCK_MONOTONIC as including sleep. On Linux that is
    // CLOCK_BOOTTIME, which old kernels and some sandboxes reject.
    #[cfg(target_os = "macos")]
    const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;
    #[cfg(not(target_os = "macos"))]
    const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;

    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` is a valid, writable timespec for the whole call.
    if unsafe { libc::clock_gettime(CLOCK, &raw mut time) } != 0 {
        return None;
    }
    Some(Duration::new(
        u64::try_from(time.tv_sec).ok()?,
        u32::try_from(time.tv_nsec).ok()?,
    ))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "android")))]
fn sleep_aware_now() -> Option<Duration> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_goes_backward() {
        let first = now();
        let second = now();
        assert!(second >= first);
    }
}
