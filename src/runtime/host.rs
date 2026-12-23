//! Host services the runtime may ask for. Kept minimal and deterministic for stage 3; the chart
//! host (stage 4) supplies bars and the real chart clock.

pub trait Host {
    /// Unix time in milliseconds (UTC).
    fn now_ms(&self) -> i64;
    /// Monotonic tick counter for GetTickCount/GetTickCount64/GetMicrosecondCount.
    fn tick_ms(&self) -> i64 {
        self.now_ms()
    }
    fn microsecond_count(&self) -> u64 {
        u64::try_from(self.tick_ms())
            .unwrap_or(0)
            .saturating_mul(1000)
    }
    /// Host cancellation (IsStopped / script cancellation).
    fn is_stopped(&self) -> bool {
        false
    }
}

/// Deterministic host for tests: a fixed UTC clock.
#[derive(Clone, Copy, Debug)]
pub struct FixedHost {
    pub now_ms: i64,
    pub stopped: bool,
}

impl FixedHost {
    pub const fn new(now_ms: i64) -> Self {
        Self {
            now_ms,
            stopped: false,
        }
    }
}

impl Default for FixedHost {
    fn default() -> Self {
        Self::new(1_798_000_000_000)
    }
}

impl Host for FixedHost {
    fn now_ms(&self) -> i64 {
        self.now_ms
    }

    fn is_stopped(&self) -> bool {
        self.stopped
    }
}
