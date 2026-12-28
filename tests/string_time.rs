//! Extra `StringToTime` edge forms pinned from the MT5 build 6416 oracle probe
//! (`oracle/probes/StringTimeProbe.mq5`, `oracle/measurements/string_time_probe.txt`).

use degenview_mql::{FixedHost, Interpreter, Limits, ParseOptions, Value, lower, parse};

fn parse_probe_fixture(text: &str) -> (i64, Vec<(usize, String, i64)>) {
    let mut local_now = 0i64;
    let mut inputs = std::collections::BTreeMap::new();
    let mut outputs = std::collections::BTreeMap::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("local=") {
            local_now = rest
                .split_whitespace()
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
        } else if let Some((key, value)) = line.split_once('=') {
            if let Some(index) = key.strip_prefix("in.") {
                inputs.insert(index.parse::<usize>().unwrap(), value.to_owned());
            } else if let Some(index) = key.strip_prefix("out.") {
                outputs.insert(
                    index.parse::<usize>().unwrap(),
                    value.parse::<i64>().unwrap(),
                );
            }
        }
    }
    let cases = inputs
        .into_iter()
        .map(|(index, input)| {
            let expected = *outputs.get(&index).expect("missing output");
            (index, input, expected)
        })
        .collect();
    (local_now, cases)
}

fn mql_string(input: &str) -> String {
    let escaped = input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\t', "\\t")
        .replace('\r', "\\r")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

#[test]
fn string_to_time_probe_matches_mt5() {
    let fixture = include_str!("../oracle/measurements/string_time_probe.txt");
    let (local_now, cases) = parse_probe_fixture(fixture);
    let mut source = String::from("string cases[] = {");
    for (index, (_, input, _)) in cases.iter().enumerate() {
        if index > 0 {
            source.push(',');
        }
        source.push_str(&mql_string(input));
    }
    source.push_str(
        r#"}; string Run() { string out = ""; for(int i = 0; i < ArraySize(cases); i++) out += IntegerToString((long)StringToTime(cases[i])) + "|"; return out; }"#,
    );
    let parsed = parse(&source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = FixedHost::new(local_now * 1000);
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    let value = interpreter
        .run("Run", Vec::new())
        .unwrap_or_else(|error| panic!("{}: {}", error.code.id(), error.message));
    let Value::String(text) = value else {
        panic!("expected string result");
    };
    let actual: Vec<i64> = text
        .split('|')
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<i64>().unwrap())
        .collect();
    assert_eq!(actual.len(), cases.len());
    // Measured MT5 parser quirks that remain documented approximations in
    // docs/known-differences.md: dot-separated time after a date, a bare three-number
    // whitespace tuple, compact numeric strings longer than eight digits, pre-1970/1601
    // calendar-corner years, seven-digit time-only text, and colon-less all-zero times.
    const DOCUMENTED_RESIDUALS: [usize; 11] = [17, 37, 40, 41, 57, 58, 64, 109, 110, 111, 112];
    let mut mismatches = Vec::new();
    for ((index, input, expected), got) in cases.iter().zip(actual.iter()) {
        if got != expected && !DOCUMENTED_RESIDUALS.contains(index) {
            mismatches.push(format!("{index}: {input:?} ours {got} mt5 {expected}"));
        }
    }
    assert!(
        mismatches.is_empty(),
        "StringToTime mismatches:\n{}",
        mismatches.join("\n")
    );
}
