//! A statement-level profiler for MQL5 indicators.

mod clock;
mod recorder;
mod regions;
mod report;
mod session;

#[cfg(test)]
mod tests;

pub use clock::{Clock, ClockSource, MonotonicClock, monotonic};
pub use recorder::ProfileRuntime;
pub use regions::{Position, Region, RegionKind, RegionTable};
pub use report::{
    CallSiteStats, Completeness, Interruption, LineStats, ProfileReport, RegionStats, Summary,
};
pub use session::{ProfileConfig, ProfileOutcome, ProfileSession, StartError};
