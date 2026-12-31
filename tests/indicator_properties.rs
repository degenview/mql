//! Measured `IndicatorSet*`/`IndicatorParameters` runtime behavior.

use std::collections::BTreeMap;

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

struct IndicatorHost {
    bars: Vec<Bar>,
}

impl IndicatorHost {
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

impl Host for IndicatorHost {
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
    fn custom_indicator_source(&self, name: &str) -> Option<&str> {
        match name {
            "IndicatorParamsTarget" => Some(include_str!(
                "../oracle/indicators/IndicatorParamsTarget.mq5"
            )),
            "IndicatorParamsOne" => {
                Some(include_str!("../oracle/indicators/IndicatorParamsOne.mq5"))
            }
            "IndicatorParamsTypes" => Some(include_str!(
                "../oracle/indicators/IndicatorParamsTypes.mq5"
            )),
            _ => None,
        }
    }
}

fn probe_lines(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

fn assert_fixture_matches(actual: &str, expected: &str, skip: &[&str]) {
    let actual = probe_lines(actual);
    let expected = probe_lines(expected);
    for (key, value) in &expected {
        if skip.iter().any(|skipped| key == skipped) {
            continue;
        }
        assert_eq!(actual.get(key), Some(value), "{key}");
    }
}

fn probe_to_string(source: &str, indicator: bool) -> String {
    let mut source = source
        .replace("int g_file = INVALID_HANDLE;", "string g_out = \"\";")
        .replace(
            "if(g_file != INVALID_HANDLE && rates_total > 0)",
            "if(rates_total > 0)",
        )
        .replace("if(g_file != INVALID_HANDLE)", "if(true)")
        .replace(
            "FileWriteString(g_file, key + \"=\" + value + \"\\r\\n\");",
            "g_out += key + \"=\" + value + \"\\n\";",
        );
    if indicator {
        let lines: Vec<&str> = source
            .lines()
            .filter(|line| {
                !line.contains("g_file = FileOpen(")
                    && !line.contains("g_file = INVALID_HANDLE;")
                    && !line.trim_start().starts_with("FileClose(g_file);")
            })
            .collect();
        source = lines.join("\n");
        source.push_str("\nstring Report() { return g_out; }\n");
    } else {
        source = source
            .replace("void OnStart()", "string Run()")
            .replace("FileClose(g_file);", "return g_out;");
        let lines: Vec<&str> = source
            .lines()
            .filter(|line| {
                !line.contains("g_file = FileOpen(") && !line.contains("g_file == INVALID_HANDLE")
            })
            .collect();
        source = lines.join("\n");
    }
    source
}

fn check_and_lower(source: &str) -> degenview_mql::lower::LoweredProgram {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    lower(checked.program)
}

fn run_script_probe(source: &str) -> String {
    let lowered = check_and_lower(&probe_to_string(source, false));
    let host = IndicatorHost::new();
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    match interp.run("Run", Vec::new()).unwrap() {
        Value::String(text) => text,
        other => panic!("expected string, got {other:?}"),
    }
}

fn run_indicator_probe(source: &str) -> String {
    let lowered = check_and_lower(&probe_to_string(source, true));
    let host = IndicatorHost::new();
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let _ = interp.run_on_calculate(0).unwrap();
    match interp.run("Report", Vec::new()).unwrap() {
        Value::String(text) => text,
        other => panic!("expected string, got {other:?}"),
    }
}

#[test]
fn indicator_set_probe_matches_metaeditor() {
    let actual = run_indicator_probe(include_str!("../oracle/indicators/IndicatorSetProbe.mq5"));
    assert_fixture_matches(
        &actual,
        include_str!("../oracle/measurements/indicator_set_probe.txt"),
        &[],
    );
}

#[test]
fn indicator_levels_probe_matches_metaeditor() {
    let actual = run_indicator_probe(include_str!(
        "../oracle/indicators/IndicatorLevelsProbe.mq5"
    ));
    assert_fixture_matches(
        &actual,
        include_str!("../oracle/measurements/indicator_levels_probe.txt"),
        &[],
    );
}

#[test]
fn indicator_set_script_probe_matches_metaeditor() {
    let actual = run_script_probe(include_str!("../oracle/probes/IndicatorSetScriptProbe.mq5"));
    assert_fixture_matches(
        &actual,
        include_str!("../oracle/measurements/indicator_set_script_probe.txt"),
        &[],
    );
}

#[test]
fn indicator_parameters_probe_matches_metaeditor() {
    let actual = run_script_probe(include_str!(
        "../oracle/probes/IndicatorParametersProbe.mq5"
    ));
    assert_fixture_matches(
        &actual,
        include_str!("../oracle/measurements/indicator_parameters_probe.txt"),
        &["default"],
    );
}

#[test]
fn indicator_parameters_builtins_probe_matches_metaeditor() {
    let actual = run_script_probe(include_str!(
        "../oracle/probes/IndicatorParametersBuiltinsProbe.mq5"
    ));
    assert_fixture_matches(
        &actual,
        include_str!("../oracle/measurements/indicator_parameters_builtins_probe.txt"),
        &[],
    );
}

#[test]
fn indicator_parameters_extra_probe_matches_metaeditor() {
    let actual = run_script_probe(include_str!(
        "../oracle/probes/IndicatorParametersExtraProbe.mq5"
    ));
    assert_fixture_matches(
        &actual,
        include_str!("../oracle/measurements/indicator_parameters_extra_probe.txt"),
        &["one.fixed3.p.2"],
    );
}

#[test]
fn indicator_parameters_types_probe_matches_metaeditor() {
    let actual = run_script_probe(include_str!(
        "../oracle/probes/IndicatorParametersTypesProbe.mq5"
    ));
    assert_fixture_matches(
        &actual,
        include_str!("../oracle/measurements/indicator_parameters_types_probe.txt"),
        &[],
    );
}

#[test]
fn indicator_set_property_and_parameters_signatures_match_metaeditor() {
    let rejected = [
        "void OnStart() { bool a = IndicatorSetInteger(INDICATOR_SHORTNAME, 1); }",
        "void OnStart() { bool a = IndicatorSetInteger(INDICATOR_LEVELVALUE, 0, 5); }",
        "void OnStart() { bool a = IndicatorSetDouble(INDICATOR_DIGITS, 1.5); }",
        "void OnStart() { bool a = IndicatorSetDouble(INDICATOR_SHORTNAME, 1.5); }",
        "void OnStart() { bool a = IndicatorSetDouble(INDICATOR_LEVELS, 1.5); }",
        "void OnStart() { bool a = IndicatorSetString(INDICATOR_DIGITS, \"x\"); }",
        "void OnStart() { int p = 0; bool a = IndicatorSetInteger(p, 1); }",
        "void OnStart() { int h = 0; ENUM_INDICATOR t; MqlParam p[]; int n = IndicatorParameters(h, t, p, 0); }",
        "void OnStart() { int h = 0; ENUM_INDICATOR t; int p[]; int n = IndicatorParameters(h, t, p); }",
    ];
    for source in rejected {
        let parsed = parse(source, &ParseOptions::default());
        assert!(parsed.diagnostics.is_empty(), "{source}");
        let checked = parsed.check();
        assert!(!checked.is_ok(), "expected rejection: {source}");
    }
    let accepted = [
        "void OnStart() { bool a = IndicatorSetInteger(INDICATOR_DIGITS, 0, 3); }",
        "void OnStart() { bool a = IndicatorSetDouble(INDICATOR_MINIMUM, 0, 12.5); }",
        "void OnStart() { bool a = IndicatorSetInteger((int)INDICATOR_LEVELCOLOR, (int)0, (int)0x112233); }",
        "void OnStart() { bool a = IndicatorSetString(INDICATOR_SHORTNAME, 0, \"x\"); }",
        "void OnStart() { int h = 0; ENUM_INDICATOR t; MqlParam p[]; int n = IndicatorParameters(h, t, p); }",
    ];
    for source in accepted {
        let parsed = parse(source, &ParseOptions::default());
        assert!(parsed.diagnostics.is_empty(), "{source}");
        let checked = parsed.check();
        assert!(checked.is_ok(), "{source}: {:?}", checked.diagnostics);
    }
}
