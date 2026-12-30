//! Additional built-in indicator handles pinned to the MT5 short-history oracle fixture
//! (`MoreBuiltinWarmupProbe.mq5`, MetaTrader 5 build 6416, 2026-12-30).

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{FixedHost, Interpreter, Limits, ParseOptions, lower, parse};

struct CsvHost {
    bars: Vec<Bar>,
    clock: FixedHost,
}

impl Host for CsvHost {
    fn now_ms(&self) -> i64 {
        self.clock.now_ms()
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
        if symbol == "EURUSD" && period == 16385 {
            Some(&self.bars)
        } else {
            None
        }
    }
}

fn parse_fixture(csv: &str) -> (Vec<Bar>, Vec<Vec<f64>>) {
    let mut bars = Vec::new();
    let mut columns = Vec::new();
    for line in csv.lines() {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 38 {
            continue;
        }
        let row: Vec<f64> = fields
            .iter()
            .map(|value| value.parse::<f64>().unwrap())
            .collect();
        bars.push(Bar {
            time: row[0] as i64,
            open: row[1],
            high: row[2],
            low: row[3],
            close: row[4],
            tick_volume: row[5] as i64,
            real_volume: row[6] as i64,
            spread: row[7] as i32,
        });
        columns.push(row);
    }
    (bars, columns)
}

#[test]
fn additional_builtin_handles_match_mt5_short_history() {
    let (bars, columns) = parse_fixture(include_str!(
        "../oracle/measurements/more_builtin_short60.csv"
    ));
    assert_eq!(bars.len(), 60);
    let host = CsvHost {
        bars,
        clock: FixedHost::default(),
    };
    let source = include_str!("../oracle/indicators/MoreBuiltinHandles.mq5");
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    assert_eq!(result.buffers.len(), 30);
    for (buffer_index, buffer) in result.buffers.iter().enumerate() {
        let expected_col = 8 + buffer_index;
        for (bar_index, row) in columns.iter().enumerate() {
            let got = buffer.values[bar_index];
            let want = row[expected_col];
            if want.is_finite() && want > 1e300 {
                assert_eq!(
                    got,
                    f64::MAX,
                    "buffer {buffer_index} bar {bar_index}: expected EMPTY_VALUE, got {got}"
                );
            } else {
                assert!(
                    (got - want).abs() < 1e-5 * want.abs().max(1.0),
                    "buffer {buffer_index} bar {bar_index}: ours {got} mt5 {want}"
                );
            }
        }
    }
}
