//! Measured chart query helpers and dropped-object defaults (`MoreBuiltinsProbe.mq5`).

use degenview_mql::runtime::Host;
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

struct ProbeHost;

impl Host for ProbeHost {
    fn now_ms(&self) -> i64 {
        1_798_000_000_000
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
}

#[test]
fn chart_symbol_period_and_dropped_helpers_match_mt5() {
    let source = r#"
string Probe()
{
   string out = "";
   out += ChartSymbol(0) + "|" + ChartSymbol() + "|" + ChartSymbol(ChartID()) + "|";
   ResetLastError();
   out += ChartSymbol(12345) + "|" + IntegerToString(GetLastError()) + "|";
   out += IntegerToString(ChartPeriod(0)) + "|" + IntegerToString(ChartPeriod()) + "|" + IntegerToString(ChartPeriod(ChartID())) + "|";
   ResetLastError();
   out += IntegerToString(ChartPeriod(12345)) + "|" + IntegerToString(GetLastError()) + "|";
   out += IntegerToString(ChartWindowOnDropped()) + "|" + IntegerToString(ChartXOnDropped()) + "|" + IntegerToString(ChartYOnDropped()) + "|";
   out += DoubleToString(ChartPriceOnDropped(), 8) + "|" + IntegerToString((long)ChartTimeOnDropped());
   return out;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = ProbeHost;
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    let value = interpreter
        .run("Probe", Vec::new())
        .unwrap_or_else(|error| panic!("{}: {}", error.code.id(), error.message));
    let Value::String(text) = value else {
        panic!("expected string result");
    };
    assert_eq!(
        text,
        "EURUSD|EURUSD|EURUSD||4101|16385|16385|16385|0|4101|0|0|0|0.00000000|0"
    );
}
