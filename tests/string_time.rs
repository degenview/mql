//! `StringToTime` forms pinned from the MT5 build 6416 oracle probes
//! (`oracle/probes/StringTimeProbe{,2,3,4,5}.mq5` and matching measurement files).

use degenview_mql::{FixedHost, Interpreter, Limits, ParseOptions, Value, lower, parse};

fn parse_probe_fixture(text: &str) -> (i64, Vec<(String, i64)>) {
    let mut local_now = 0i64;
    let mut inputs = std::collections::BTreeMap::new();
    let mut outputs = std::collections::BTreeMap::new();
    let mut direct = Vec::new();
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
            } else if let Some(input) = key.strip_prefix("p.") {
                direct.push((input.to_owned(), value.parse::<i64>().unwrap()));
            }
        }
    }
    let mut cases = Vec::new();
    for (index, input) in inputs {
        let expected = *outputs.get(&index).expect("missing output");
        cases.push((input, expected));
    }
    cases.extend(direct);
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

fn run_probe(name: &str, fixture: &str) {
    let (local_now, cases) = parse_probe_fixture(fixture);
    assert!(!cases.is_empty(), "{name}: no cases");
    let mut source = String::from("string cases[] = {");
    for (index, (input, _)) in cases.iter().enumerate() {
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
        "{name}: {}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{name}: {:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = FixedHost::new(local_now * 1000);
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    let value = interpreter
        .run("Run", Vec::new())
        .unwrap_or_else(|error| panic!("{name}: {}: {}", error.code.id(), error.message));
    let Value::String(text) = value else {
        panic!("{name}: expected string result");
    };
    let actual: Vec<i64> = text
        .split('|')
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<i64>().unwrap())
        .collect();
    assert_eq!(actual.len(), cases.len(), "{name}: result count");
    let mut mismatches = Vec::new();
    for ((input, expected), got) in cases.iter().zip(actual.iter()) {
        if got != expected {
            mismatches.push(format!("{input:?} ours {got} mt5 {expected}"));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{name}: StringToTime mismatches:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn string_to_time_probes_match_mt5() {
    run_probe(
        "StringTimeProbe",
        include_str!("../oracle/measurements/string_time_probe.txt"),
    );
    run_probe(
        "StringTimeProbe2",
        include_str!("../oracle/measurements/string_time_probe2.txt"),
    );
    run_probe(
        "StringTimeProbe3",
        include_str!("../oracle/measurements/string_time_probe3.txt"),
    );
    run_probe(
        "StringTimeProbe4",
        include_str!("../oracle/measurements/string_time_probe4.txt"),
    );
    run_probe(
        "StringTimeProbe5",
        include_str!("../oracle/measurements/string_time_probe5.txt"),
    );
}
