//! Control-flow warnings measured from MetaEditor build 6416:
//! operator precedence (`PrecedenceWarningProbe.mq5`) and empty controlled statements
//! (`EmptyStatementProbe.mq5`, `BadConditionProbe.mq5`).

use degenview_mql::{Code, ParseOptions, Severity, parse};

fn expected_fixture(text: &str) -> Vec<(u32, u32, Code)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("warning.") else {
            continue;
        };
        let Some((_, values)) = rest.split_once('=') else {
            continue;
        };
        let parts: Vec<u32> = values
            .split(',')
            .filter_map(|value| value.parse().ok())
            .collect();
        if let [line, column, code] = parts.as_slice() {
            let code = match code {
                80 => Code::OperatorPrecedence,
                69 => Code::EmptyControlledStatement,
                _ => continue,
            };
            out.push((*line, *column, code));
        }
    }
    out
}

fn parsed_warnings(source: &str) -> Vec<(u32, u32, Code)> {
    let result = parse(source, &ParseOptions::default());
    let mut out: Vec<(u32, u32, Code)> = result
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Warning)
        .filter_map(|diagnostic| {
            let (line, column) = result.source_map.line_col(diagnostic.span)?;
            Some((line, column, diagnostic.code))
        })
        .collect();
    out.sort_unstable_by_key(|&(line, column, code)| (line, column, code.id()));
    out
}

#[test]
fn operator_precedence_warnings_match_metaeditor() {
    let source = include_str!("../oracle/probes/PrecedenceWarningProbe.mq5");
    let expected = expected_fixture(include_str!(
        "../oracle/measurements/precedence_warning_probe.txt"
    ));
    let actual = parsed_warnings(source);
    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual, expected);
}

#[test]
fn empty_controlled_statement_warnings_match_metaeditor() {
    let source = include_str!("../oracle/probes/EmptyStatementProbe.mq5");
    let expected = expected_fixture(include_str!(
        "../oracle/measurements/empty_statement_probe.txt"
    ));
    let actual = parsed_warnings(source);
    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual, expected);
}

#[test]
fn bad_condition_recovery_warnings_match_metaeditor() {
    let source = include_str!("../oracle/probes/BadConditionProbe.mq5");
    let expected = expected_fixture(include_str!(
        "../oracle/measurements/bad_condition_probe.txt"
    ));
    let actual = parsed_warnings(source);
    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual, expected);
}

#[test]
fn conformance_control_flow_warning_locations_match_metaeditor() {
    let control_flow = include_str!("../conformance/valid/script_control_flow.mq5");
    assert_eq!(
        parsed_warnings(control_flow),
        vec![(31, 26, Code::OperatorPrecedence)]
    );
    let bad_if = include_str!("../conformance/invalid/bad_if.mq5");
    assert_eq!(
        parsed_warnings(bad_if),
        vec![(5, 19, Code::EmptyControlledStatement)]
    );
}
