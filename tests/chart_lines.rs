//! Channel, angle-line and arrowed-line geometry follows the measured MT5 line contract.
//! Fixtures are pinned from MetaTrader 5 build 6416 (`oracle/probes/ChartLinesProbe.mq5`,
//! `oracle/measurements/chart_lines_probe.txt`, EURUSD H1, 2026-12-28).
//!
//! MT5 quantises channel half-widths to the chart's screen pixel grid. The engine has no chart
//! pixel scale, so it returns the measured price-space statistics (largest regression residual
//! and population standard deviation of closes), which stay within one MT5 screen pixel of the
//! probe's chart widths.

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

const S34: i64 = 1_798_034_400;
const S30: i64 = 1_798_048_800;
const S25: i64 = 1_798_066_800;
const S24: i64 = 1_798_070_400;
const S20: i64 = 1_798_084_800;
const S19: i64 = 1_798_088_400;
const S15: i64 = 1_798_102_800;
const S10: i64 = 1_798_120_800;
const P0: f64 = 1.0700;
const P1: f64 = 1.0710;

// Closes for shifts 34 down to 6 from the probe fixture, oldest first.
const CLOSES: [f64; 29] = [
    1.06761, 1.06673, 1.06642, 1.06688, 1.06725, 1.06754, 1.06740, 1.06730, 1.06747, 1.06765,
    1.06754, 1.06727, 1.06753, 1.06879, 1.06889, 1.06861, 1.06834, 1.06873, 1.06852, 1.06873,
    1.06752, 1.06818, 1.06856, 1.06908, 1.06927, 1.07016, 1.07126, 1.07028, 1.07099,
];

struct LinesHost {
    bars: Vec<Bar>,
}

impl LinesHost {
    fn fixture() -> Self {
        let bars = CLOSES
            .iter()
            .enumerate()
            .map(|(index, close)| Bar {
                time: S34 + index as i64 * 3_600,
                open: *close,
                high: *close,
                low: *close,
                close: *close,
                tick_volume: 0,
                real_volume: 0,
                spread: 0,
            })
            .collect();
        Self { bars }
    }
}

impl Host for LinesHost {
    fn now_ms(&self) -> i64 {
        1_798_454_716_000
    }
    fn chart_id(&self) -> i64 {
        123
    }
    fn symbol(&self) -> &str {
        "EURUSD"
    }
    fn period(&self) -> i32 {
        16385
    }
    fn digits(&self) -> i32 {
        5
    }
    fn point(&self) -> f64 {
        0.00001
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        if symbol == "EURUSD" && (period == 16385 || period == 0) {
            Some(&self.bars)
        } else {
            None
        }
    }
}

fn run(source: &str, function: &str) -> String {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = LinesHost::fixture();
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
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
fn regression_and_stddev_channels_use_ols_closes_and_anchor_ranges() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime S30 = {S30};
    datetime S25 = {S25};
    datetime S24 = {S24};
    datetime S20 = {S20};
    datetime S19 = {S19};
    datetime S15 = {S15};
    datetime S14 = S15 + 3600;
    datetime S10 = {S10};
    datetime U0 = S25 + 1000;
    datetime U1 = S15 + 2500;
    double P0 = {P0};
    double P1 = {P1};
    ObjectCreate(0, "R", OBJ_REGRESSION, 0, S30, P0, S10, P1);
    ObjectCreate(0, "S", OBJ_STDDEVCHANNEL, 0, S30, P0, S10, P1);

    string out = V("R", S30, 0) + "|" + V("R", S20, 0) + "|" + V("R", S10, 0);
    out += "|" + V("R", S30, 1) + "|" + V("R", S10, 1);
    out += "|" + V("R", S30, 2) + "|" + V("R", S10, 2);
    out += "|" + V("S", S30, 0) + "|" + V("S", S20, 0);
    out += "|" + V("S", S30, 1) + "|" + V("S", S30, 2);
    out += "|" + V("R", S30 - 1, 0) + "|" + V("R", S10 + 1, 1) + "|" + V("R", S20, 3);

    out += "|" + T("R", 1.0672599567099565, 0);
    out += "|" + T("R", 1.0681033333335, 0) + "|" + T("R", 1.0689467099567098, 0);
    out += "|" + T("R", 1.0600, 0) + "|" + T("S", 1.068784285714, 1);

    // Reversed anchors expose the straight anchor line on all three line ids.
    ObjectCreate(0, "REV", OBJ_REGRESSION, 0, S15, P0, S25, P1);
    out += "|" + V("REV", S25, 0) + "|" + V("REV", S20, 0) + "|" + V("REV", S15, 0);
    out += "|" + V("REV", S20, 1) + "|" + V("REV", S20, 2);
    out += "|" + T("REV", 1.0705, 0);

    // One bar cannot be fitted; two bars produce a zero-width regression and a price-deviation
    // standard-deviation channel.
    ObjectCreate(0, "ONE", OBJ_REGRESSION, 0, S20, P0, S20, P1);
    out += "|" + V("ONE", S20, 0) + "|" + T("ONE", 1.068, 0);
    ObjectCreate(0, "TWO", OBJ_REGRESSION, 0, S20, P0, S19, P1);
    out += "|" + V("TWO", S20, 0) + "|" + V("TWO", S19, 0);
    out += "|" + V("TWO", S20, 1) + "|" + V("TWO", S19, 2);
    ObjectCreate(0, "TWOS", OBJ_STDDEVCHANNEL, 0, S20, P0, S19, P1);
    out += "|" + V("TWOS", S20, 0) + "|" + V("TWOS", S19, 0);
    out += "|" + V("TWOS", S20, 1) + "|" + V("TWOS", S19, 1);
    out += "|" + V("TWOS", S20, 2) + "|" + V("TWOS", S19, 2);

    // Anchors inside bars use those containing bars for the fit, keep the raw anchor range
    // for value queries, and return bar times from time-by-value.
    ObjectCreate(0, "UN", OBJ_REGRESSION, 0, U0, P0, U1, P1);
    out += "|" + V("UN", U0, 0) + "|" + V("UN", S24, 0) + "|" + V("UN", S20, 0);
    out += "|" + V("UN", S15, 0) + "|" + V("UN", U1, 0);
    out += "|" + V("UN", S25, 0) + "|" + V("UN", S14, 0);
    out += "|" + V("UN", U0, 1) + "|" + V("UN", U0, 2);
    out += "|" + T("UN", 1.0675481818181816, 0) + "|" + T("UN", 1.0682363636363634, 0);
    out += "|" + T("UN", 1.0689245454545453, 0);
    return out;
}}
"#
    );
    assert_eq!(
        run(&source, "Run"),
        concat!(
            "1.067259956710:0|1.068103333333:0|1.068946709957:0|",
            "1.068349316017:0|1.070036069264:0|1.066170597403:0|1.067857350649:0|",
            "1.067259956710:0|1.068103333333:0|1.067927734356:0|1.066592179064:0|",
            "0.000000000000:4205|0.000000000000:4205|0.000000000000:4205|",
            "1798048800:0|1798084800:0|1798120800:0|0:4204|1798084800:0|",
            "1.071000000000:0|1.070500000000:0|1.070000000000:0|1.070500000000:0|",
            "1.070500000000:0|1798084800:0|",
            "0.000000000000:4205|0:4204|",
            "1.068890000000:0|1.068610000000:0|1.068890000000:0|1.068610000000:0|",
            "1.068890000000:0|1.068610000000:0|",
            "1.069030000000:0|1.068750000000:0|1.068750000000:0|1.068470000000:0|",
            "1.067548181818:0|1.067685818182:0|1.068236363636:0|1.068924545455:0|",
            "1.068924545455:0|0.000000000000:4205|0.000000000000:4205|",
            "1.068239454545:0|1.066856909091:0|0:4204|1798084800:0|1798102800:0"
        )
    );
}

#[test]
fn trend_by_angle_and_arrowed_lines_follow_measured_line_contract() {
    let source = format!(
        r#"
{HELPERS}
string Run()
{{
    datetime S20 = {S20};
    datetime S15 = {S15};
    datetime S10 = {S10};
    double P0 = {P0};
    double P1 = {P1};
    string out = IntegerToString((long)OBJ_TRENDBYANGLE) + ":" + IntegerToString((long)OBJ_ARROWED_LINE)
        + ":" + IntegerToString((long)OBJPROP_ANGLE);

    ObjectCreate(0, "TA1", OBJ_TRENDBYANGLE, 0, S20, P0);
    out += "|" + DoubleToString(ObjectGetDouble(0, "TA1", OBJPROP_ANGLE), 12);
    out += "|" + V("TA1", S20, 0) + "|" + V("TA1", S20 + 3600, 0) + "|" + T("TA1", P0, 0);
    ObjectSetDouble(0, "TA1", OBJPROP_ANGLE, -45.0);
    out += "|" + DoubleToString(ObjectGetDouble(0, "TA1", OBJPROP_ANGLE), 12);

    ObjectCreate(0, "TA2", OBJ_TRENDBYANGLE, 0, S20, P0, S10, P1);
    out += "|" + DoubleToString(ObjectGetDouble(0, "TA2", OBJPROP_ANGLE), 12);
    ObjectSetDouble(0, "TA2", OBJPROP_ANGLE, 450.0);
    out += "|" + DoubleToString(ObjectGetDouble(0, "TA2", OBJPROP_ANGLE), 12);
    out += "|" + V("TA2", S20, 0) + "|" + V("TA2", S20 + 3600, 0) + "|" + V("TA2", S10, 0);
    out += "|" + V("TA2", S20 - 3600, 0) + "|" + V("TA2", S10 + 3600, 0);
    out += "|" + V("TA2", S20, 1) + "|" + T("TA2", P0 + 0.0005, 0);
    ObjectSetInteger(0, "TA2", OBJPROP_RAY_LEFT, true);
    ObjectSetInteger(0, "TA2", OBJPROP_RAY_RIGHT, true);
    out += "|" + V("TA2", S20 - 3600, 0) + "|" + V("TA2", S10 + 3600, 0);
    out += "|" + T("TA2", P0 - 0.0001, 0) + "|" + T("TA2", P1 + 0.0001, 0);
    ObjectMove(0, "TA2", 1, S10, P0 + 0.0020);
    out += "|" + V("TA2", S10, 0) + "|" + V("TA2", S15, 0);

    ObjectCreate(0, "AL", OBJ_ARROWED_LINE, 0, S20, P0, S10, P1);
    out += "|" + V("AL", S20 - 3600, 0) + "|" + V("AL", S20, 0) + "|" + V("AL", S20 + 3600, 0);
    out += "|" + V("AL", S15, 0) + "|" + V("AL", S10, 0) + "|" + V("AL", S10 + 3600, 0);
    out += "|" + V("AL", S15, 1) + "|" + T("AL", P0, 0) + "|" + T("AL", P0 + 0.0005, 0);
    out += "|" + T("AL", P1, 0) + "|" + T("AL", P0 - 0.0010, 0);
    ObjectSetInteger(0, "AL", OBJPROP_RAY_LEFT, true);
    ObjectSetInteger(0, "AL", OBJPROP_RAY_RIGHT, true);
    out += "|" + V("AL", S20 - 3600, 0) + "|" + V("AL", S10 + 3600, 0);
    out += "|" + T("AL", P0 - 0.0010, 0) + "|" + T("AL", P1 + 0.0010, 0);
    return out;
}}
"#
    );
    assert_eq!(
        run(&source, "Run"),
        concat!(
            "3:108:1007|90.000000000000|0.000000000000:4205|0.000000000000:4205|0:4204|315.000000000000|",
            "90.000000000000|90.000000000000|1.070000000000:0|1.070100000000:0|1.071000000000:0|",
            "0.000000000000:4205|0.000000000000:4205|0.000000000000:4205|1798102800:0|",
            "1.069900000000:0|1.071100000000:0|1798081200:0|1798124400:0|",
            "1.072000000000:0|1.071000000000:0|",
            "0.000000000000:4205|1.070000000000:0|1.070100000000:0|1.070500000000:0|",
            "1.071000000000:0|0.000000000000:4205|0.000000000000:4205|",
            "1798084800:0|1798102800:0|1798120800:0|0:4204|",
            "0.000000000000:4205|0.000000000000:4205|0:4204|0:4204"
        )
    );
}
