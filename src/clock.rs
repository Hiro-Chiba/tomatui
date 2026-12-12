//! A monotonic clock that keeps counting while the computer sleeps.
// std::time::Instant uses CLOCK_UPTIME_RAW on macOS and CLOCK_MONOTONIC on
// Linux, and both stop during sleep, so a closed laptop froze the timer.
// The wall clock does count sleep, but the user or NTP can move it.

use std::time::Duration;

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "android"))]
pub fn now() -> Duration {
    // macOS documents CLOCK_MONOTONIC as including sleep. On Linux that is
    // CLOCK_BOOTTIME instead.
    #[cfg(target_os = "macos")]
    const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;
    #[cfg(not(target_os = "macos"))]
    const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;

    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` is a valid, writable timespec for the whole call.
    let status = unsafe { libc::clock_gettime(CLOCK, &raw mut time) };
    assert_eq!(
        status, 0,
        "clock_gettime failed for a clock this OS provides"
    );
    Duration::new(
        u64::try_from(time.tv_sec).unwrap_or_default(),
        u32::try_from(time.tv_nsec).unwrap_or_default(),
    )
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "android")))]
pub fn now() -> Duration {
    use std::sync::OnceLock;
    use std::time::Instant;

    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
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
