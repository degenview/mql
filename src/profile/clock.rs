//! The source of time for a profile.

use std::sync::Arc;
use std::time::Instant;

/// A monotonic clock in nanoseconds since an origin of its own.
pub trait Clock: Send {
    fn now_ns(&mut self) -> u64;
}

/// Makes the clocks of one session.
pub type ClockSource = Arc<dyn Fn() -> Box<dyn Clock> + Send + Sync>;

pub fn monotonic() -> ClockSource {
    Arc::new(|| Box::new(MonotonicClock::new()))
}

/// `std::time::Instant`: monotonic, unaffected by changes to the wall clock.
pub struct MonotonicClock {
    origin: Instant,
}

impl MonotonicClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for MonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for MonotonicClock {
    #[inline]
    fn now_ns(&mut self) -> u64 {
        self.origin.elapsed().as_nanos() as u64
    }
}

/// The smallest step the clock reports.
pub fn resolution_ns(clock: &mut dyn Clock) -> u64 {
    let mut smallest = u64::MAX;
    for _ in 0..1024 {
        let first = clock.now_ns();
        let mut second = clock.now_ns();
        let mut spins = 0;
        while second == first && spins < 10_000 {
            second = clock.now_ns();
            spins += 1;
        }
        if second > first {
            smallest = smallest.min(second - first);
        }
    }
    if smallest == u64::MAX { 1 } else { smallest }
}

/// Estimated real cost of timing one statement or function call on this machine.
pub(crate) fn measure_costs() -> (u64, u64) {
    const READS: u32 = 2_000;
    let mut clock = MonotonicClock::new();
    let start = clock.now_ns();
    for index in 0..READS {
        let first = clock.now_ns();
        std::hint::black_box(first.wrapping_add(u64::from(index)));
        let second = clock.now_ns();
        std::hint::black_box(second);
    }
    let elapsed = clock.now_ns().saturating_sub(start);
    // Two reads per repetition; the pair is the cost of timing one region.
    let pair = elapsed / u64::from(READS);
    let pair = pair.max(1);
    // A call also records its call site and function region.
    (pair, pair.saturating_mul(2))
}
