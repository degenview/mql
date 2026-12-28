//! Short-history and deep-history warm-up parity for built-in indicator handles.
//! Fixtures were measured on MetaTrader 5 build 6416, EURUSD H1, 2026-12-28:
//! `BuiltinWarmupProbe.mq5` copied real bars into custom symbols whose history starts at
//! bar 0, and also exported 600 bars of EURUSD history.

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

fn parse_fixture(csv: &str) -> (Vec<Bar>, Vec<[f64; 32]>) {
    let mut bars = Vec::new();
    let mut columns = Vec::new();
    for line in csv.lines() {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 32 {
            continue;
        }
        let row: [f64; 32] = fields
            .iter()
            .map(|value| value.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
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

fn run_builtin_handles(bars: Vec<Bar>) -> Vec<Vec<f64>> {
    let host = CsvHost {
        bars,
        clock: FixedHost::default(),
    };
    let source = include_str!("../oracle/indicators/BuiltinHandles.mq5");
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
    assert_eq!(result.buffers.len(), 24);
    result
        .buffers
        .into_iter()
        .map(|buffer| buffer.values)
        .collect()
}

#[test]
fn short_history_indicators_match_mt5_warmup_and_empty_bars() {
    for csv in [
        include_str!("../oracle/measurements/builtin_short60_eurusd_h1.csv"),
        include_str!("../oracle/measurements/builtin_short60_13_eurusd_h1.csv"),
    ] {
        let (bars, columns) = parse_fixture(csv);
        assert_eq!(bars.len(), 60);
        let buffers = run_builtin_handles(bars);
        // BuiltinHandles buffer order differs from the CSV column order after CCI.
        const COLUMN: [usize; 24] = [
            8, 9, 10, 11, 12, 13, 14, 15, 16, 27, 28, 20, 21, 17, 18, 19, 22, 23, 24, 25, 26, 29,
            30, 31,
        ];
        for (buffer_index, values) in buffers.iter().enumerate() {
            assert_eq!(values.len(), columns.len(), "buffer {buffer_index} length");
            for (bar_index, got) in values.iter().enumerate() {
                let want = columns[bar_index][COLUMN[buffer_index]];
                if want == f64::MAX {
                    assert!(
                        *got == f64::MAX,
                        "buffer {buffer_index} bar {bar_index}: expected EMPTY_VALUE, got {got}"
                    );
                } else {
                    assert!(
                        (got - want).abs() < 1e-6,
                        "buffer {buffer_index} bar {bar_index}: ours {got} mt5 {want}"
                    );
                }
            }
        }
    }
}

#[test]
fn sar_short_history_direction_and_initial_extreme_match_mt5() {
    let text = include_str!("../oracle/measurements/builtin_sar_warmup_eurusd_h1.txt");
    let mut bars = Vec::new();
    let mut expected = Vec::new();
    for line in text.lines().skip(1) {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 6 {
            continue;
        }
        bars.push(Bar {
            time: fields[0].parse().unwrap(),
            open: fields[1].parse().unwrap(),
            high: fields[2].parse().unwrap(),
            low: fields[3].parse().unwrap(),
            close: fields[4].parse().unwrap(),
            tick_volume: 0,
            real_volume: 0,
            spread: 0,
        });
        expected.push(fields[5].parse::<f64>().unwrap());
    }
    assert_eq!(bars.len(), 30);
    let buffers = run_builtin_handles(bars);
    let sar = &buffers[21];
    for (index, (got, want)) in sar.iter().zip(expected.iter()).enumerate() {
        if *want == f64::MAX {
            assert_eq!(*got, f64::MAX, "SAR bar {index}");
        } else {
            assert!(
                (got - want).abs() < 1e-6,
                "SAR bar {index}: ours {got} mt5 {want}"
            );
        }
    }
}

#[test]
fn deep_history_warmup_matches_the_200_bar_mt5_fixture_from_its_first_bar() {
    let deep_csv = include_str!("../oracle/measurements/builtin_deep_eurusd_h1.csv");
    let old_csv = include_str!("../oracle/measurements/builtin_eurusd_h1.csv");
    let (bars, deep_columns) = parse_fixture(deep_csv);
    let (_, old_columns) = parse_fixture(old_csv);
    assert_eq!(bars.len(), 600);
    assert_eq!(deep_columns.len(), 600);
    assert_eq!(old_columns.len(), 200);
    for index in 0..200 {
        assert_eq!(deep_columns[400 + index][0..8], old_columns[index][0..8]);
    }
    let buffers = run_builtin_handles(bars);
    const COLUMN: [usize; 24] = [
        8, 9, 10, 11, 12, 13, 14, 15, 16, 27, 28, 20, 21, 17, 18, 19, 22, 23, 24, 25, 26, 29, 30,
        31,
    ];
    for (buffer_index, values) in buffers.iter().enumerate() {
        if buffer_index == 9 {
            // OBV is cumulative from MT5's unseen earlier history; adjacent changes match.
            for index in 401..600 {
                let got = values[index] - values[index - 1];
                let want = old_columns[index - 400][27] - old_columns[index - 401][27];
                assert!(
                    (got - want).abs() < 1e-6,
                    "OBV delta bar {index}: ours {got} mt5 {want}"
                );
            }
            continue;
        }
        for index in 400..600 {
            let got = values[index];
            let want = old_columns[index - 400][COLUMN[buffer_index]];
            if want == f64::MAX {
                assert!(
                    got == f64::MAX,
                    "buffer {buffer_index} bar {index}: expected EMPTY_VALUE, got {got}"
                );
            } else {
                assert!(
                    (got - want).abs() < 1e-6,
                    "buffer {buffer_index} bar {index}: ours {got} mt5 {want} diff {}",
                    (got - want).abs()
                );
            }
        }
    }
}
