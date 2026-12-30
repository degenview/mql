//! Chart pixel, text metrics and symbol-period builtins driven through the host hooks.

use degenview_mql::runtime::Host;
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

struct ChartProbeHost;

impl Host for ChartProbeHost {
    fn now_ms(&self) -> i64 {
        1_798_000_000_000
    }
    fn chart_id(&self) -> i64 {
        7
    }
    fn symbol(&self) -> &str {
        "EURUSD"
    }
    fn period(&self) -> i32 {
        16385
    }
    fn chart_time_price_to_xy(
        &self,
        chart_id: i64,
        sub_window: i32,
        time: i64,
        price: f64,
    ) -> Option<(i32, i32)> {
        (chart_id == 7 && sub_window == 0 && time == 1_700_000_000 && (price - 1.25).abs() < 1e-9)
            .then_some((321, 123))
    }
    fn chart_xy_to_time_price(&self, chart_id: i64, x: i32, y: i32) -> Option<(i32, i64, f64)> {
        (chart_id == 7 && x == 321 && y == 123).then_some((0, 1_700_000_000, 1.25))
    }
    fn text_size(
        &self,
        text: &str,
        font: &str,
        size: i32,
        flags: u32,
        angle: i32,
    ) -> Option<(u32, u32)> {
        (text == "Hello" && font == "Arial" && size == 12 && flags == 16 && angle == 15)
            .then_some((48, 14))
    }
}

#[test]
fn chart_pixel_text_and_symbol_period_builtins() {
    let source = r#"
string Run()
{
   string out = "";
   int x = 0, y = 0;
   bool ok = ChartTimePriceToXY(0, 0, 1700000000, 1.25, x, y);
   out += IntegerToString(ok) + "," + IntegerToString(x) + "," + IntegerToString(y) + "|";
   int sub = -1;
   datetime tm = 0;
   double pr = 0.0;
   ok = ChartXYToTimePrice(0, 321, 123, sub, tm, pr);
   out += IntegerToString(ok) + "," + IntegerToString(sub) + "," + IntegerToString((long)tm) + "," + DoubleToString(pr, 2) + "|";
   ResetLastError();
   x = 11; y = 22;
   ok = ChartTimePriceToXY(99, 0, 1700000000, 1.25, x, y);
   out += IntegerToString(ok) + "," + IntegerToString(GetLastError()) + "," + IntegerToString(x) + "," + IntegerToString(y) + "|";
   ResetLastError();
   ok = ChartTimePriceToXY(0, 5, 1700000000, 1.25, x, y);
   out += IntegerToString(ok) + "," + IntegerToString(GetLastError()) + "|";
   ResetLastError();
   sub = 3; tm = 5; pr = 7.0;
   ok = ChartXYToTimePrice(99, 321, 123, sub, tm, pr);
   out += IntegerToString(ok) + "," + IntegerToString(GetLastError()) + "," + IntegerToString(sub) + "," + IntegerToString((long)tm) + "," + DoubleToString(pr, 2) + "|";
   ResetLastError();
   ok = ChartXYToTimePrice(0, -1, 123, sub, tm, pr);
   out += IntegerToString(ok) + "," + IntegerToString(GetLastError()) + "|";
   ok = TextSetFont("", 12, 16, 15);
   out += IntegerToString(ok) + "|";
   ok = TextSetFont("Arial", 12, 16, 15);
   out += IntegerToString(ok) + "|";
   uint w = 0, h = 0;
   ok = TextGetSize("Hello", w, h);
   out += IntegerToString(ok) + "," + IntegerToString((long)w) + "," + IntegerToString((long)h) + "|";
   ok = TextSetFont("NoFont", 10, 0);
   w = 9; h = 9;
   ok = TextGetSize("Hello", w, h);
   out += IntegerToString(ok) + "," + IntegerToString((long)w) + "," + IntegerToString((long)h) + "|";
   ok = ChartSetSymbolPeriod(0, "EURUSD", 16385);
   bool other = ChartSetSymbolPeriod(0, "GBPUSD", 16388);
   ResetLastError();
   bool bad = ChartSetSymbolPeriod(99, "EURUSD", 16385);
   out += IntegerToString(ok) + "," + IntegerToString(other) + "," + IntegerToString(bad) + "," + IntegerToString(GetLastError());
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
    let host = ChartProbeHost;
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    let value = interpreter
        .run("Run", Vec::new())
        .unwrap_or_else(|error| panic!("{}: {}", error.code.id(), error.message));
    let Value::String(text) = value else {
        panic!("expected string result");
    };
    assert_eq!(
        text,
        "1,321,123|1,0,1700000000,1.25|0,4101,11,22|0,4107|0,4101,3,5,7.00|0,4107|0|1|1,48,14|0,9,9|1,1,0,4101"
    );
}
