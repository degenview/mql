//! Chart indicator listing, placement, querying and deletion measured on MT5.

use std::collections::BTreeMap;

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

struct ChartIndicatorHost {
    bars: Vec<Bar>,
}

impl ChartIndicatorHost {
    fn new() -> Self {
        let bars = (0..100)
            .map(|index| Bar {
                time: 1_700_000_000 + i64::from(index) * 3600,
                open: 10.0 + f64::from(index),
                high: 11.0 + f64::from(index),
                low: 9.0 + f64::from(index),
                close: 10.5 + f64::from(index),
                tick_volume: 100,
                real_volume: 0,
                spread: 1,
            })
            .collect();
        Self { bars }
    }
}

impl Host for ChartIndicatorHost {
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
    fn digits(&self) -> i32 {
        5
    }
    fn point(&self) -> f64 {
        0.00001
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        let known = (symbol == "EURUSD" || symbol == "GBPUSD") && matches!(period, 16385 | 16388);
        known.then_some(&self.bars)
    }
    fn custom_indicator_source(&self, name: &str) -> Option<&str> {
        match name {
            "ChartIndicatorWindow" => Some(include_str!(
                "../oracle/indicators/ChartIndicatorWindow.mq5"
            )),
            "ChartIndicatorNamed" => {
                Some(include_str!("../oracle/indicators/ChartIndicatorNamed.mq5"))
            }
            "ChartIndicatorNamed2" => Some(include_str!(
                "../oracle/indicators/ChartIndicatorNamed2.mq5"
            )),
            "ChartIndicatorSeparate" => Some(include_str!(
                "../oracle/indicators/ChartIndicatorSeparate.mq5"
            )),
            "ChartIndicatorSepTwo" => Some(include_str!(
                "../oracle/indicators/ChartIndicatorSepTwo.mq5"
            )),
            _ => None,
        }
    }
}

fn probe_harness(probe: &str) -> String {
    let mut source = probe
        .replace("int g_file = INVALID_HANDLE;", "string g_out = \"\";")
        .replace("if(g_file != INVALID_HANDLE)", "if(true)")
        .replace(
            "FileWriteString(g_file, key + \"=\" + value + \"\\r\\n\");",
            "g_out += key + \"=\" + value + \"\\n\";",
        )
        .replace("void OnStart()", "string Run()")
        .replace("FileClose(g_file);", "return g_out;");
    let lines: Vec<&str> = source
        .lines()
        .filter(|line| {
            !line.contains("g_file = FileOpen(")
                && !line.contains("g_file == INVALID_HANDLE")
                && !line.contains("Print(\"CHART_")
        })
        .collect();
    source = lines.join("\n");
    source.push('\n');
    source
}

fn run_probe(probe: &str) -> String {
    let source = probe_harness(probe);
    let parsed = parse(&source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = ChartIndicatorHost::new();
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    match interp.run("Run", Vec::new()).unwrap() {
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

fn assert_probe_match(actual: &str, expected: &str, skip: &[&str]) {
    let actual = probe_lines(actual);
    let expected = probe_lines(expected);
    for (key, value) in &expected {
        if skip.iter().any(|skipped| key == skipped) {
            continue;
        }
        assert_eq!(actual.get(key), Some(value), "{key}");
    }
}

#[test]
fn chart_indicators_probe_matches_metaeditor() {
    let actual = run_probe(include_str!("../oracle/probes/ChartIndicatorsProbe.mq5"));
    assert_probe_match(
        &actual,
        include_str!("../oracle/measurements/chart_indicators_probe.txt"),
        &["chart.id"],
    );
}

#[test]
fn chart_indicators_probe2_matches_metaeditor() {
    let actual = run_probe(include_str!("../oracle/probes/ChartIndicatorsProbe2.mq5"));
    assert_probe_match(
        &actual,
        include_str!("../oracle/measurements/chart_indicators_probe2.txt"),
        &[],
    );
}

#[test]
fn chart_window_find_probe_matches_metaeditor() {
    let actual = run_probe(include_str!("../oracle/probes/ChartWindowFindProbe.mq5"));
    assert_probe_match(
        &actual,
        include_str!("../oracle/measurements/chart_window_find_probe.txt"),
        &[],
    );
}

#[test]
fn chart_indicator_signatures_match_metaeditor() {
    let parsed = parse(
        "void OnStart() { int w = ChartWindowFind(0); Print(w); }",
        &ParseOptions::default(),
    );
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(!checked.is_ok());
    for source in [
        "void OnStart() { int t = ChartIndicatorsTotal(0, 0); Print(t); }",
        "void OnStart() { string n = ChartIndicatorName(0, 0, 0); Print(n); }",
        "void OnStart() { int h = ChartIndicatorGet(0, 0, \"x\"); Print(h); }",
        "void OnStart() { bool a = ChartIndicatorAdd(0, 0, 1); Print(a); }",
        "void OnStart() { bool d = ChartIndicatorDelete(0, 0, \"x\"); Print(d); }",
    ] {
        let parsed = parse(source, &ParseOptions::default());
        assert!(parsed.diagnostics.is_empty(), "{source}");
        let checked = parsed.check();
        assert!(checked.is_ok(), "{source}: {:?}", checked.diagnostics);
    }
}
