//! A clean-room MQL5 indicator engine for [DegenView](https://github.com/degenview/degenview).
//!
//! The engine is pure: no drawing, no file system, no network, no clock of its own and no words for
//! a person. The application supplies bars, symbol and timeframe data through a host trait and
//! receives neutral outputs (plots, chart objects, alerts, print lines).
//!
//! The stages and the exact supported subset are in [`docs/design.md`](../docs/design.md).
//!
//! Nothing here panics on script input. Non-test code denies `unwrap`, `expect`, panics, indexing
//! and ignored results; every result that matters is `#[must_use]`.

#![cfg_attr(
    not(test),
    deny(
        unused_must_use,
        clippy::let_underscore_must_use,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]
