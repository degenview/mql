//! Chart-object interpolation follows MetaTrader 5's chart-bar grid, line ids and error codes.
//! Expectations are pinned from the original MetaTrader 5 build 6416 probes under oracle/.

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

const B0: i64 = 1_798_084_800; // 2026-12-24 04:00 UTC
const B1: i64 = 1_798_120_800; // 2026-12-24 14:00 UTC
const P0: f64 = 1.0700;
const P1: f64 = 1.0710;

struct InterpHost {
    bars: Vec<Bar>,
    period: i32,
}

impl InterpHost {
    fn hourly(from: i64, to: i64) -> Self {
        let mut bars = Vec::new();
        let mut time = from;
        while time <= to {
            bars.push(bar(time));
            time += 3_600;
        }
        Self {
            bars,
            period: 16385,
        }
    }

    fn with_gap() -> Self {
        let mut bars = Vec::new();
        for hour in 0..=4 {
            bars.push(bar(1_797_620_400 + hour * 3_600));
        }
        for hour in 0..=5 {
            bars.push(bar(1_797_811_200 + hour * 3_600));
        }
        Self {
            bars,
            period: 16385,
        }
    }
}

fn bar(time: i64) -> Bar {
    Bar {
        time,
        open: 0.0,
        high: 0.0,
        low: 0.0,
        close: 0.0,
        tick_volume: 0,
        real_volume: 0,
        spread: 0,
    }
}

impl Host for InterpHost {
    fn now_ms(&self) -> i64 {
        1_798_400_000_000
    }
    fn chart_id(&self) -> i64 {
        123
    }
    fn symbol(&self) -> &str {
        "EURUSD"
    }
    fn period(&self) -> i32 {
        self.period
    }
    fn digits(&self) -> i32 {
        5
    }
    fn point(&self) -> f64 {
        0.00001
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        if symbol == "EURUSD" && (period == self.period || period == 0) {
            Some(&self.bars)
        } else {
            None
        }
    }
}

fn run(source: &str, function: &str, host: &InterpHost) -> String {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interpreter = Interpreter::new(lowered, host, Limits::default());
    let value = interpreter
        .run(function, Vec::new())
        .unwrap_or_else(|error| panic!("{}: {}", error.code.id(), error.message));
    match value {
        Value::String(text) => text,
        other => panic!("expected string result, got {other:?}"),
    }
}

const HELPERS: &str = r#"
string V(string name, datetime time, int line)
{
    ResetLastError();
    double value = ObjectGetValueByTime(0, name, time, line);
    return DoubleToString(value, 12) + ":" + IntegerToString(GetLastError());
}
string T(string name, double price, int line)
{
    ResetLastError();
    datetime time = ObjectGetTimeByValue(0, name, price, line);
    return IntegerToString((long)time) + ":" + IntegerToString(GetLastError());
}
"#;

#[test]
fn trend_uses_bar_positions_rays_and_errors() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime B0 = {B0};
    datetime B1 = {B1};
    double P0 = {P0};
    double P1 = {P1};
    double D = P1 - P0;
    ObjectCreate(0, "T", OBJ_TREND, 0, B0, P0, B1, P1);
    string out = V("T", B0, 0) + "|" + V("T", B0 + 900, 0) + "|"
        + V("T", B0 + 1800, 0) + "|" + V("T", B0 + 3599, 0) + "|"
        + V("T", B0 + 3600, 0) + "|" + V("T", B0 + 18000, 0) + "|"
        + V("T", B1, 0) + "|" + V("T", B0 - 1, 0) + "|" + V("T", B1 + 1, 0);
    out += "|" + T("T", P0, 0) + "|" + T("T", P0 + D * 0.14, 0) + "|"
        + T("T", P0 + D * 0.50, 0) + "|" + T("T", P0 + D * 0.90, 0) + "|"
        + T("T", P1, 0) + "|" + T("T", P0 - D * 0.1, 0) + "|"
        + T("T", P1 + D * 0.1, 0);
    out += "|" + T("T", P0 + D * 0.5, 1) + "|" + V("T", B0 + 18000, 1);
    ObjectSetInteger(0, "T", OBJPROP_RAY_LEFT, true);
    out += "|" + V("T", B0 - 3600, 0) + "|" + V("T", B1 + 3600, 0)
        + "|" + T("T", P0 - D * 0.2, 0) + "|" + T("T", P1 + D * 0.2, 0);
    ObjectSetInteger(0, "T", OBJPROP_RAY_LEFT, false);
    ObjectSetInteger(0, "T", OBJPROP_RAY_RIGHT, true);
    out += "|" + V("T", B0 - 3600, 0) + "|" + V("T", B1 + 3600, 0)
        + "|" + T("T", P0 - D * 0.2, 0) + "|" + T("T", P1 + D * 0.2, 0);
    ResetLastError();
    datetime wrong = ObjectGetTimeByValue(999, "T", P0 + D * 0.5, 0);
    out += "|" + IntegerToString((long)wrong) + ":" + IntegerToString(GetLastError());
    ResetLastError();
    double wrongv = ObjectGetValueByTime(999, "T", B0 + 18000, 0);
    out += "|" + DoubleToString(wrongv, 12) + ":" + IntegerToString(GetLastError());
    out += "|" + T("Missing", P0, 0) + "|" + V("Missing", B0, 0);
    return out;
}}
"#
    );
    let host = InterpHost::hourly(B0 - 5 * 3_600, B1 + 5 * 3_600);
    assert_eq!(
        run(&source, "Run", &host),
        concat!(
            "1.070000000000:0|1.070000000000:0|1.070000000000:0|1.070000000000:0|",
            "1.070100000000:0|1.070500000000:0|1.071000000000:0|0.000000000000:4205|",
            "0.000000000000:4205|1798084800:0|1798088400:0|1798102800:0|1798117200:0|",
            "1798120800:0|0:4204|0:4204|0:4204|0.000000000000:4205|",
            "1.069900000000:0|0.000000000000:4205|1798077600:0|0:4204|",
            "0.000000000000:4205|1.071100000000:0|0:4204|1798128000:0|",
            "0:4101|0.000000000000:4101|0:4204|0.000000000000:4205"
        )
    );
}

#[test]
fn unaligned_anchors_snap_to_bars_but_endpoint_prices_keep_anchor_times() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime B0 = {B0};
    datetime B1 = {B1};
    double P0 = {P0};
    double P1 = {P1};
    double D = P1 - P0;
    ObjectCreate(0, "U", OBJ_TREND, 0, B0 + 1000, P0, B0 + 38500, P1);
    string out = V("U", B0 - 1, 0) + "|" + V("U", B0 + 1000, 0) + "|"
        + V("U", B0 + 1001, 0) + "|" + V("U", B0, 0) + "|"
        + V("U", B0 + 3600, 0) + "|" + V("U", B0 + 7200, 0) + "|"
        + V("U", B0 + 18000, 0) + "|" + V("U", B1, 0) + "|"
        + V("U", B0 + 38500 - 1, 0) + "|" + V("U", B0 + 38500, 0) + "|"
        + V("U", B0 + 38500 + 1, 0);
    out += "|" + T("U", P0, 0) + "|" + T("U", P0 + D * 0.01, 0) + "|"
        + T("U", P0 + D * 0.05, 0) + "|" + T("U", P0 + D * 0.10, 0) + "|"
        + T("U", P0 + D * 0.50, 0) + "|" + T("U", P0 + D * 0.90, 0) + "|"
        + T("U", P1, 0);
    return out;
}}
"#
    );
    let host = InterpHost::hourly(B0 - 5 * 3_600, B1 + 5 * 3_600);
    assert_eq!(
        run(&source, "Run", &host),
        concat!(
            "0.000000000000:4205|1.070000000000:0|1.070000000000:0|",
            "0.000000000000:4205|1.070100000000:0|1.070200000000:0|",
            "1.070500000000:0|1.071000000000:0|1.071000000000:0|",
            "1.071000000000:0|0.000000000000:4205|1798085800:0|0:4204|0:4204|",
            "1798088400:0|1798102800:0|1798117200:0|1798123300:0"
        )
    );
}

#[test]
fn channel_lines_and_unsupported_objects_match_measured_contract() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime B0 = {B0};
    datetime B1 = {B1};
    datetime B2 = B0 + (B1 - B0) / 2;
    double P0 = {P0};
    double P1 = {P1};
    double D = P1 - P0;
    ObjectCreate(0, "C", OBJ_CHANNEL, 0, B0, P0, B1, P1, B2, P0 - 0.0020);
    string out = V("C", B0, 0) + "|" + V("C", B2, 0) + "|" + V("C", B1, 0)
        + "|" + V("C", B0, 1) + "|" + V("C", B2, 1) + "|" + V("C", B1, 1)
        + "|" + V("C", B2 + 3600, 1) + "|" + T("C", P0 - 0.0020, 1) + "|"
        + T("C", P0 - 0.0020 + D * 0.5, 1) + "|"
        + T("C", P0 + D * 0.5, 2) + "|" + V("C", B2, 2);
    ObjectCreate(0, "C2", OBJ_CHANNEL, 0, B0, P0, B1, P1);
    out += "|" + V("C2", B2, 1);
    ObjectCreate(0, "F", OBJ_FIBO, 0, B0, P0, B1, P1);
    out += "|" + V("F", B2, 0) + "|" + T("F", P0 + D * 0.5, 0);
    ObjectCreate(0, "R", OBJ_RECTANGLE, 0, B0, P0, B1, P1);
    ObjectCreate(0, "Tri", OBJ_TRIANGLE, 0, B0, P0, B2, P0 + D * 0.5, B1, P1);
    ObjectCreate(0, "E", OBJ_ELLIPSE, 0, B0, P0, B1, P1);
    ObjectCreate(0, "H", OBJ_HLINE, 0, 0, P0);
    ObjectCreate(0, "VLine", OBJ_VLINE, 0, B0, 0);
    ObjectCreate(0, "Tx", OBJ_TEXT, 0, B0, P0);
    string names[] = {{"R", "Tri", "E", "H", "VLine", "Tx"}};
    for(int i = 0; i < ArraySize(names); i++)
        out += "|" + V(names[i], B2, 0) + "|" + T(names[i], P0 + D * 0.5, 0);
    return out;
}}
"#
    );
    let host = InterpHost::hourly(B0 - 5 * 3_600, B1 + 5 * 3_600);
    assert_eq!(
        run(&source, "Run", &host),
        concat!(
            "1.070000000000:0|1.070500000000:0|1.071000000000:0|0.000000000000:4205|",
            "1.068000000000:0|1.068500000000:0|1.068100000000:0|1798102800:0|",
            "1798120800:0|0:4204|0.000000000000:4205|1.070500000000:0|",
            "1.070500000000:0|1798102800:0|0.000000000000:4205|0:4204|",
            "0.000000000000:4205|0:4204|0.000000000000:4205|0:4204|",
            "0.000000000000:4205|0:4204|0.000000000000:4205|0:4204|",
            "0.000000000000:4205|0:4204"
        )
    );
}

#[test]
fn weekend_gaps_interpolate_by_bar_index_not_clock_time() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    double P0 = {P0};
    double P1 = {P1};
    double D = P1 - P0;
    datetime start = 1797620400;
    datetime end = 1797829200;
    datetime gold = 1797634800;
    datetime gnew = 1797811200;
    ObjectCreate(0, "G", OBJ_TREND, 0, start, P0, end, P1);
    string out = V("G", start, 0) + "|" + V("G", gold, 0) + "|"
        + V("G", gold + 3600, 0) + "|" + V("G", (gold + gnew) / 2, 0) + "|"
        + V("G", gnew - 1, 0) + "|" + V("G", gnew, 0) + "|" + V("G", end, 0)
        + "|" + T("G", P0 + D * 0.1, 0) + "|" + T("G", P0 + D * 0.5, 0)
        + "|" + T("G", P0 + D * 0.9, 0);
    return out;
}}
"#
    );
    let host = InterpHost::with_gap();
    assert_eq!(
        run(&source, "Run", &host),
        concat!(
            "1.070000000000:0|1.070400000000:0|1.070400000000:0|1.070400000000:0|",
            "1.070400000000:0|1.070500000000:0|1.071000000000:0|",
            "1797624000:0|1797811200:0|1797825600:0"
        )
    );
}

#[test]
fn horizontal_vertical_and_invalid_lines_report_measured_errors() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime B0 = {B0};
    datetime B1 = {B1};
    double P0 = {P0};
    double P1 = {P1};
    ObjectCreate(0, "H", OBJ_TREND, 0, B0, 1.0705, B1, 1.0705);
    ObjectCreate(0, "V", OBJ_TREND, 0, B0, P0, B0, P1);
    return V("H", B0, 0) + "|" + V("H", B1 + 3600, 0) + "|"
        + T("H", 1.0705, 0) + "|" + V("V", B0, 0) + "|" + T("V", P0 + 0.0005, 0);
}}
"#
    );
    let host = InterpHost::hourly(B0 - 5 * 3_600, B1 + 5 * 3_600);
    assert_eq!(
        run(&source, "Run", &host),
        "1.070500000000:0|0.000000000000:4205|0:4204|0.000000000000:4205|0:4204"
    );
}

/// The host may hold only the newest part of the history an anchor was taken from.
#[test]
fn an_anchor_before_the_first_bar_keeps_the_line_straight() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime B0 = {B0};
    ObjectCreate(0, "T", OBJ_TREND, 0, B0 - 360000, 1.0, B0 + 360000, 3.0);
    return V("T", B0, 0) + "|" + V("T", B0 - 356400, 0) + "|" + T("T", 1.5, 0);
}}
"#
    );
    let host = InterpHost::hourly(B0, B0 + 32_400);
    assert_eq!(
        run(&source, "Run", &host),
        format!("2.000000000000:0|1.010000000000:0|{}:0", B0 - 180_000)
    );
}

#[test]
fn a_monthly_chart_steps_by_calendar_months() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    ObjectCreate(0, "T", OBJ_TREND, 0, 1790812800, 1.0, 1793491200, 2.0);
    ObjectSetInteger(0, "T", OBJPROP_RAY_RIGHT, true);
    return V("T", 1798675200, 0) + "|" + T("T", 5.0, 0) + "|" + T("T", 16.0, 0);
}}
"#
    );
    let host = InterpHost {
        bars: vec![bar(1790812800), bar(1793491200), bar(1796083200)],
        period: 49153,
    };
    assert_eq!(
        run(&source, "Run", &host),
        "3.000000000000:0|1801440000:0|1830297600:0"
    );
}

#[test]
fn a_value_that_is_not_a_number_has_no_time() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    ObjectCreate(0, "T", OBJ_TREND, 0, {B0}, 1.0, {B1}, 2.0);
    return T("T", MathSqrt(-1), 0);
}}
"#
    );
    let host = InterpHost::hourly(B0, B1);
    assert_eq!(run(&source, "Run", &host), "0:4204");
}

#[test]
fn future_anchor_on_the_period_grid_extends_the_line_and_keeps_raw_endpoint_time() {
    let newest = B0 + 20 * 3_600;
    let future = newest + 10 * 3_600;
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime B0 = {B0};
    datetime NEWEST = {newest};
    datetime FUTURE = {future};
    double P0 = {P0};
    double P1 = {P1};
    ObjectCreate(0, "F", OBJ_TREND, 0, B0, P0, FUTURE, P1);
    return V("F", NEWEST, 0) + "|" + V("F", NEWEST + 3600, 0) + "|"
        + V("F", FUTURE, 0) + "|" + V("F", FUTURE + 3600, 0) + "|"
        + T("F", P0 + (P1 - P0) * 0.5, 0) + "|" + T("F", P1, 0);
}}
"#
    );
    let host = InterpHost::hourly(B0 - 2 * 3_600, newest);
    assert_eq!(
        run(&source, "Run", &host),
        "1.070666666667:0|1.070700000000:0|1.071000000000:0|0.000000000000:4205|1798138800:0|1798192800:0"
    );
}
