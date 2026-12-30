//! Host services the runtime may ask for: clock/cancellation plus the chart series, symbol
//! properties and indicator data supplied by the embedding application (stage 4).

/// Wall-clock offsets from UTC at the host's current instant.
///
/// MQL5 `datetime` values store calendar fields as seconds since the Unix epoch, and
/// conversion functions (`TimeToStruct`, `TimeToString`, `StructToTime`, `StringToTime`) read
/// them as if they were UTC. `TimeLocal` and the trade-server functions add their wall-clock
/// offsets to the host's UTC clock instead of changing those calendar conversions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimeZoneOffsets {
    /// Seconds east of UTC for local time, including daylight saving.
    pub local_offset_secs: i64,
    /// The daylight-saving part of `local_offset_secs`, in seconds east of standard time
    /// (0 outside DST, normally 3600). `TimeDaylightSavings()` reports its negation.
    pub daylight_savings_secs: i64,
    /// Seconds east of UTC for the trade server's wall clock, including daylight saving.
    pub server_offset_secs: i64,
}

/// Host-supplied geometry and state for `ChartGet*`/`ChartSet*` properties that depend on the
/// chart window, visible bars or price range. Hosts without window geometry keep deterministic
/// defaults (one window, zero metrics); the measured MetaTrader 5 defaults are documented in
/// `docs/known-differences.md`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartMetrics {
    pub windows_total: i32,
    pub visible_bars: i64,
    pub first_visible_bar: i64,
    pub width_in_bars: i64,
    pub width_in_pixels: i64,
    pub height_in_pixels: i64,
    pub window_y_distance: i64,
    pub window_handle: i64,
    pub price_min: f64,
    pub price_max: f64,
    pub shift_size: f64,
    pub program_name: String,
}

impl Default for ChartMetrics {
    fn default() -> Self {
        Self {
            windows_total: 1,
            visible_bars: 0,
            first_visible_bar: 0,
            width_in_bars: 0,
            width_in_pixels: 0,
            height_in_pixels: 0,
            window_y_distance: 0,
            window_handle: 0,
            price_min: 0.0,
            price_max: 0.0,
            shift_size: 0.0,
            program_name: String::new(),
        }
    }
}

/// One chart bar (OHLCV) supplied by the host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub tick_volume: i64,
    pub real_volume: i64,
    pub spread: i32,
}

pub trait Host {
    /// Unix time in milliseconds (UTC).
    fn now_ms(&self) -> i64;
    /// Local and trade-server wall-clock offsets from UTC at the current instant. Defaults to
    /// UTC (zeros) so hosts that do not configure zones remain deterministic.
    fn time_zone(&self) -> TimeZoneOffsets {
        TimeZoneOffsets::default()
    }
    /// Trade-server wall-clock time (Unix-epoch seconds) of the latest known server tick, used
    /// by `TimeCurrent()`. Defaults to the current trade-server time derived from `now_ms()`
    /// and `time_zone().server_offset_secs`; a host with a stale last tick can override it.
    fn last_server_time_secs(&self) -> i64 {
        self.now_ms()
            .div_euclid(1_000)
            .saturating_add(self.time_zone().server_offset_secs)
    }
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

    /// Current chart identifier (`ChartID`).
    fn chart_id(&self) -> i64 {
        0
    }

    /// Current chart symbol name (`_Symbol` / `Symbol()`).
    fn symbol(&self) -> &str {
        ""
    }

    /// Current chart timeframe constant (`_Period` / `Period()`, e.g. `PERIOD_H1 = 16385`).
    fn period(&self) -> i32 {
        0
    }

    /// Current symbol price digits (`_Digits` / `Digits()`).
    fn digits(&self) -> i32 {
        0
    }

    /// Current symbol point size (`_Point` / `Point()`).
    fn point(&self) -> f64 {
        0.0
    }

    /// Convert a chart time/price pair to chart pixel coordinates. The embedding host owns the
    /// chart geometry; returning `None` makes `ChartTimePriceToXY` report failure.
    fn chart_time_price_to_xy(
        &self,
        _chart_id: i64,
        _sub_window: i32,
        _time: i64,
        _price: f64,
    ) -> Option<(i32, i32)> {
        None
    }

    /// Convert chart pixel coordinates to `(sub_window, time, price)`. Returning `None` makes
    /// `ChartXYToTimePrice` report failure.
    fn chart_xy_to_time_price(&self, _chart_id: i64, _x: i32, _y: i32) -> Option<(i32, i64, f64)> {
        None
    }

    /// Whether the chart has a subwindow with this index (0 is the main price window).
    fn chart_has_window(&self, _chart_id: i64, window: i32) -> bool {
        window == 0
    }

    /// Chart window geometry/state exposed through `ChartGet*` properties. Defaults to one
    /// window and neutral zero metrics so hosts without chart rendering remain deterministic.
    fn chart_metrics(&self) -> ChartMetrics {
        ChartMetrics::default()
    }

    /// Apply `ChartSetSymbolPeriod`. MT5 accepts a valid chart request synchronously and reports
    /// errors asynchronously; the default accepts every valid chart id.
    fn chart_set_symbol_period(&self, _chart_id: i64, _symbol: &str, _period: i32) -> Option<bool> {
        Some(true)
    }

    /// Measure a string using the current `TextSetFont` state. Returning `None` makes
    /// `TextGetSize` report failure.
    fn text_size(
        &self,
        _text: &str,
        _font: &str,
        _size: i32,
        _flags: u32,
        _angle: i32,
    ) -> Option<(u32, u32)> {
        None
    }

    /// Bars for the current or requested symbol/timeframe, oldest first. The host owns the
    /// storage; the runtime reads them without mutating the slice.
    fn bars(&self, _symbol: &str, _period: i32) -> Option<&[Bar]> {
        None
    }

    /// Revision of the closed history of a series (all bars before the forming last bar).
    /// A changed revision tells the runtime to recalculate from bar 0. Return `None` (default)
    /// to let the runtime fingerprint the closed bars itself.
    fn history_revision(&self, _symbol: &str, _period: i32) -> Option<u64> {
        None
    }

    /// `SymbolInfoDouble` lookup.
    fn symbol_info_double(&self, _symbol: &str, _property: i32) -> Option<f64> {
        None
    }

    /// `SymbolInfoInteger` lookup.
    fn symbol_info_integer(&self, _symbol: &str, _property: i32) -> Option<i64> {
        None
    }

    /// `SymbolInfoString` lookup.
    fn symbol_info_string(&self, _symbol: &str, _property: i32) -> Option<String> {
        None
    }

    /// MQL source text for a custom indicator named by `iCustom` (the application supplies
    /// sources it is willing to run; the library never reads the filesystem).
    fn custom_indicator_source(&self, _name: &str) -> Option<&str> {
        None
    }

    /// Source text of a file named by `#include` inside an MQL source supplied for `iCustom`.
    fn custom_indicator_file(&self, _path: &str) -> Option<String> {
        None
    }
}

/// Deterministic host for tests: a fixed clock with optional zone offsets.
#[derive(Clone, Copy, Debug)]
pub struct FixedHost {
    pub now_ms: i64,
    pub stopped: bool,
    pub time_zone: TimeZoneOffsets,
    pub last_server_time_secs: Option<i64>,
}

impl FixedHost {
    pub const fn new(now_ms: i64) -> Self {
        Self {
            now_ms,
            stopped: false,
            time_zone: TimeZoneOffsets {
                local_offset_secs: 0,
                daylight_savings_secs: 0,
                server_offset_secs: 0,
            },
            last_server_time_secs: None,
        }
    }

    pub const fn with_time_zone(mut self, time_zone: TimeZoneOffsets) -> Self {
        self.time_zone = time_zone;
        self
    }

    pub const fn with_last_server_time_secs(mut self, seconds: i64) -> Self {
        self.last_server_time_secs = Some(seconds);
        self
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

    fn time_zone(&self) -> TimeZoneOffsets {
        self.time_zone
    }

    fn last_server_time_secs(&self) -> i64 {
        self.last_server_time_secs.unwrap_or_else(|| {
            self.now_ms
                .div_euclid(1_000)
                .saturating_add(self.time_zone.server_offset_secs)
        })
    }

    fn is_stopped(&self) -> bool {
        self.stopped
    }
}
