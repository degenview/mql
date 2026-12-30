//! UTF-16 code-unit string semantics measured on MetaTrader 5 build 6416.
//! Fixtures: `oracle/probes/Utf16StringProbe{,2}.mq5` and
//! `oracle/measurements/utf16_string_probe{,2}.txt`.

use std::collections::BTreeMap;

use degenview_mql::{FixedHost, Interpreter, Limits, ParseOptions, Value, lower, parse};

fn harness_source(probe: &str, marker: &str) -> String {
    let source = probe
        .replace(
            "int g_file = INVALID_HANDLE;",
            "string g_out = \"\";",
        )
        .replace(
            "void W(const string key, const string value) { FileWriteString(g_file, key + \"=\" + value + \"\\r\\n\"); }",
            "void W(const string key, const string value) { g_out += key + \"=\" + value + \"\\n\"; }",
        );
    let mut source = source
        .lines()
        .filter(|line| {
            !line.contains("FileOpen(")
                && !line.contains("FileClose(")
                && !line.contains("INVALID_HANDLE")
                && !line.contains("OPEN_FAILED")
        })
        .collect::<Vec<_>>()
        .join("\n");
    source = source.replace("void OnStart()\n{", "string Run()\n{");
    source = source.replace(&format!("Print(\"{marker}\");"), "return g_out;");
    source.push('\n');
    source
}

fn run_probe(probe: &str, marker: &str) -> String {
    let source = harness_source(probe, marker);
    let parsed = parse(&source, &ParseOptions::default());
    assert!(
        parsed.is_ok(),
        "parse diagnostics:\n{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(
        checked.is_ok(),
        "check diagnostics:\n{}",
        checked
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .map(|diagnostic| format!(
                "{}[{}]: {}",
                diagnostic.severity.as_str(),
                diagnostic.code.id(),
                diagnostic.message
            ))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let lowered = lower(checked.program);
    let host = FixedHost::new(1_798_000_000_000);
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    match interpreter.run("Run", Vec::new()) {
        Ok(Value::String(text)) => text,
        other => panic!("unexpected probe result: {other:?}"),
    }
}

fn lines_map(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

#[test]
fn utf16_string_probes_match_measurements() {
    let first = run_probe(
        include_str!("../oracle/probes/Utf16StringProbe.mq5"),
        "UTF16_STRING_PROBE_DONE",
    );
    let mut first_actual = lines_map(&first);
    // These three slots expose stale allocator values in the MT5 probe's dynamic arrays; the
    // clean offsets are pinned by Utf16StringProbe2.
    for key in [
        "vals.toshort.mixed.1.2",
        "fill.full.text",
        "fill.units.text",
    ] {
        first_actual.remove(key);
    }
    let mut first_expected = lines_map(include_str!(
        "../oracle/measurements/utf16_string_probe.txt"
    ));
    for key in [
        "vals.toshort.mixed.1.2",
        "fill.full.text",
        "fill.units.text",
    ] {
        first_expected.remove(key);
    }
    assert_eq!(first_actual, first_expected);

    let second = run_probe(
        include_str!("../oracle/probes/Utf16StringProbe2.mq5"),
        "UTF16_STRING_PROBE2_DONE",
    );
    assert_eq!(
        lines_map(&second),
        lines_map(include_str!(
            "../oracle/measurements/utf16_string_probe2.txt"
        ))
    );
}
