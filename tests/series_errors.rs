//! Measured series, symbol-info and indicator-handle error states.

use std::collections::BTreeMap;

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

struct SeriesHost {
    bars: Vec<Bar>,
}

impl SeriesHost {
    fn new(count: usize) -> Self {
        let bars = (0..count)
            .map(|i| Bar {
                time: 1_700_000_000 + i as i64 * 3600,
                open: 10.0 + i as f64,
                high: 11.0 + i as f64,
                low: 9.0 + i as f64,
                close: 10.5 + i as f64,
                tick_volume: 100 + i as i64,
                real_volume: 0,
                spread: 1,
            })
            .collect();
        Self { bars }
    }
}

impl Host for SeriesHost {
    fn now_ms(&self) -> i64 {
        1_798_000_000_000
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
        (symbol == "EURUSD" && period == 16385).then_some(&self.bars)
    }
    fn symbol_info_double(&self, symbol: &str, property: i32) -> Option<f64> {
        (symbol == "EURUSD" && property == 16).then(|| self.point())
    }
    fn symbol_info_integer(&self, symbol: &str, property: i32) -> Option<i64> {
        if symbol != "EURUSD" {
            return None;
        }
        match property {
            17 => Some(i64::from(self.digits())),
            0 | 76 | 88 => Some(1),
            _ => None,
        }
    }
    fn symbol_info_string(&self, symbol: &str, property: i32) -> Option<String> {
        (symbol == "EURUSD" && property == 20).then(|| "Test symbol".to_owned())
    }
}

fn probe_harness(probe: &str, marker: &str) -> String {
    let source = probe.replace("int g_file = INVALID_HANDLE;", "string g_out = \"\";");
    let source = source.replace(
        "void W(const string key, const string value) { FileWriteString(g_file, key + \"=\" + value + \"\\r\\n\"); }",
        "void W(const string key, const string value) { g_out += key + \"=\" + value + \"\\n\"; }",
    );
    let mut source = source
        .lines()
        .filter(|line| {
            !line.contains("FileOpen(")
                && !line.contains("FileClose(")
                && !line.contains("INVALID_HANDLE")
        })
        .collect::<Vec<_>>()
        .join("\n");
    source = source.replace("void OnStart()\n{", "string Run()\n{");
    source = source.replace("Sleep(ms);", "");
    source = source.replace(&format!("Print(\"{marker}\");"), "return g_out;");
    source.push('\n');
    source
}

fn run_probe(probe: &str, marker: &str) -> String {
    let source = probe_harness(probe, marker);
    let parsed = parse(&source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = SeriesHost::new(100);
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    let value = interp
        .run("Run", vec![])
        .unwrap_or_else(|error| panic!("{}: {}", error.code.id(), error.message));
    match value {
        Value::String(text) => text,
        other => panic!("expected probe text, got {other:?}"),
    }
}

fn probe_lines(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

fn probe_field<'a>(value: &'a str, key: &str) -> Option<&'a str> {
    value.split(',').find_map(|part| {
        let (name, field) = part.split_once('=')?;
        (name == key).then_some(field)
    })
}

fn assert_probe_match(actual: &str, expected: &str, skip: impl Fn(&str) -> bool) {
    let actual = probe_lines(actual);
    let expected = probe_lines(expected);
    for (key, value) in &expected {
        if skip(key) {
            continue;
        }
        assert_eq!(actual.get(key), Some(value), "{key}");
    }
}

#[test]
fn series_and_symbol_error_probe_matches_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/SeriesErrorsProbe.mq5"),
        "SERIES_ERRORS_PROBE_DONE",
    );
    assert_probe_match(
        &actual,
        include_str!("../oracle/measurements/series_errors_probe.txt"),
        |key| matches!(key, "SII.sync.out" | "iHighest.count0"),
    );
}

#[test]
fn indicator_handle_error_probe_matches_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/IndicatorHandleErrorsProbe.mq5"),
        "INDICATOR_HANDLE_ERRORS_PROBE_DONE",
    );
    assert_probe_match(
        &actual,
        include_str!("../oracle/measurements/indicator_handle_errors_probe.txt"),
        |_| false,
    );
}

#[test]
fn symbol_property_validity_probe_matches_metaeditor() {
    let actual_text = run_probe(
        include_str!("../oracle/probes/SymbolPropertyProbe.mq5"),
        "SYMBOL_PROPERTY_PROBE_DONE",
    );
    let actual = probe_lines(&actual_text);
    let expected = probe_lines(include_str!(
        "../oracle/measurements/symbol_property_probe.txt"
    ));
    for (key, value) in &expected {
        let got = actual.get(key).unwrap_or_else(|| panic!("missing {key}"));
        if key.starts_with("P.") {
            for field in ["de", "ie", "se"] {
                assert_eq!(
                    probe_field(got, field),
                    probe_field(value, field),
                    "{key}.{field}: {got} vs {value}"
                );
            }
        } else {
            assert_eq!(got, value, "{key}");
        }
    }
}
