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

fn semantic_code(meta: u32) -> Option<Code> {
    Some(match meta {
        39 => Code::ExpressionNotBoolean,
        43 => Code::NarrowingConversion,
        44 => Code::ConstantTruncation,
        75 => Code::ShiftCountOutOfRange,
        89 => Code::UnusedExpressionResult,
        93 | 94 => Code::ImplicitConversion,
        95 => Code::ExpressionNoEffect,
        _ => return None,
    })
}

fn expected_semantic_warnings(text: &str) -> Vec<(u32, u32, Code)> {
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
        if let [line, column, code] = parts.as_slice()
            && let Some(code) = semantic_code(*code)
        {
            out.push((*line, *column, code));
        }
    }
    out.sort_unstable_by_key(|&(line, column, code)| (line, column, code.id()));
    out
}

fn checked_warnings(source: &str) -> Vec<(u32, u32, Code)> {
    let parsed = parse(source, &ParseOptions::default());
    let checked = parsed.check();
    let mut out: Vec<(u32, u32, Code)> = checked
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Warning)
        .filter_map(|diagnostic| {
            let (line, column) = parsed.source_map.line_col(diagnostic.span)?;
            Some((line, column, diagnostic.code))
        })
        .collect();
    out.sort_unstable_by_key(|&(line, column, code)| (line, column, code.id()));
    out
}

fn checked_error_locations(source: &str) -> Vec<(u32, u32, Code)> {
    let parsed = parse(source, &ParseOptions::default());
    let checked = parsed.check();
    let mut out: Vec<(u32, u32, Code)> = checked
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .filter_map(|diagnostic| {
            let (line, column) = parsed.source_map.line_col(diagnostic.span)?;
            Some((line, column, diagnostic.code))
        })
        .collect();
    out.sort_unstable_by_key(|&(line, column, code)| (line, column, code.id()));
    out
}

fn assert_semantic_probe(source: &str, expected_text: &str) {
    let expected = expected_semantic_warnings(expected_text);
    let actual = checked_warnings(source);
    assert_eq!(actual.len(), expected.len(), "warning count differs");
    assert_eq!(actual, expected);
}

#[test]
fn semantic_warning_probes_match_metaeditor() {
    assert_semantic_probe(
        include_str!("../oracle/probes/SemanticWarningsProbe.mq5"),
        include_str!("../oracle/measurements/semantic_warnings_probe.txt"),
    );
    assert_semantic_probe(
        include_str!("../oracle/probes/SemanticWarningsProbe2.mq5"),
        include_str!("../oracle/measurements/semantic_warnings_probe2.txt"),
    );
    assert_semantic_probe(
        include_str!("../oracle/probes/SemanticWarningsProbe3.mq5"),
        include_str!("../oracle/measurements/semantic_warnings_probe3.txt"),
    );
    assert_semantic_probe(
        include_str!("../oracle/probes/SemanticWarningsProbe4.mq5"),
        include_str!("../oracle/measurements/semantic_warnings_probe4.txt"),
    );
}

#[test]
fn conversion_warning_matrix_matches_metaeditor() {
    assert_semantic_probe(
        include_str!("../oracle/probes/ConversionWarningMatrixProbe.mq5"),
        include_str!("../oracle/measurements/conversion_warning_matrix_probe.txt"),
    );
}

#[test]
fn invalid_operator_warnings_and_errors_match_metaeditor() {
    let source = include_str!("../oracle/probes/InvalidOperatorWarningsProbe.mq5");
    assert_semantic_probe(
        source,
        include_str!("../oracle/measurements/invalid_operator_warnings_probe.txt"),
    );
    let parsed = parse(source, &ParseOptions::default());
    let checked = parsed.check();
    let mut errors: Vec<(u32, u32)> = checked
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == Code::InvalidOperator)
        .filter_map(|diagnostic| parsed.source_map.line_col(diagnostic.span))
        .collect();
    errors.sort_unstable();
    let mut expected: Vec<(u32, u32)> =
        include_str!("../oracle/measurements/invalid_operator_warnings_probe.txt")
            .lines()
            .filter_map(|line| {
                let (_, values) = line.strip_prefix("error.")?.split_once('=')?;
                let parts: Vec<u32> = values
                    .split(',')
                    .filter_map(|value| value.parse().ok())
                    .collect();
                match parts.as_slice() {
                    [line, column, 150] => Some((*line, *column)),
                    _ => None,
                }
            })
            .collect();
    expected.sort_unstable();
    assert_eq!(errors, expected);
}

#[test]
fn template_instantiation_warnings_and_errors_match_metaeditor() {
    let first_source = include_str!("../oracle/probes/TemplateInstantiationProbe.mq5");
    let first_expected = include_str!("../oracle/measurements/template_instantiation_probe.txt");
    assert_semantic_probe(first_source, first_expected);
    let first_errors = checked_error_locations(first_source);
    for want in [
        (8, 8, Code::ObjectByValue),
        (10, 13, Code::ObjectByValue),
        (11, 12, Code::ObjectByValue),
        (11, 28, Code::InvalidOperator),
        (11, 28, Code::ObjectReturn),
        (38, 8, Code::MemberNotFound),
        (39, 16, Code::MemberNotFound),
    ] {
        assert!(first_errors.contains(&want), "missing {want:?}");
    }

    let second_source = include_str!("../oracle/probes/TemplateInstantiationProbe2.mq5");
    let second_expected = include_str!("../oracle/measurements/template_instantiation_probe2.txt");
    assert_semantic_probe(second_source, second_expected);
    assert_eq!(
        checked_error_locations(second_source),
        vec![(8, 8, Code::ObjectByValue), (10, 13, Code::ObjectByValue)]
    );

    let third_source = include_str!("../oracle/probes/TemplateInstantiationProbe3.mq5");
    assert_semantic_probe(
        third_source,
        include_str!("../oracle/measurements/template_instantiation_probe3.txt"),
    );
    let third_errors = checked_error_locations(third_source);
    assert!(third_errors.contains(&(7, 25, Code::UnknownIdentifier)));
    assert!(third_errors.contains(&(15, 27, Code::MemberNotFound)));
    assert_eq!(
        third_errors
            .iter()
            .filter(|(_, _, code)| *code == Code::ObjectByValue)
            .count(),
        2
    );

    let fourth_source = include_str!("../oracle/probes/TemplateInstantiationProbe4.mq5");
    assert_semantic_probe(
        fourth_source,
        include_str!("../oracle/measurements/template_instantiation_probe4.txt"),
    );
    let fourth_errors = checked_error_locations(fourth_source);
    assert!(fourth_errors.contains(&(11, 7, Code::InvalidTemplate)));
    assert!(fourth_errors.contains(&(12, 4, Code::InvalidTemplate)));
}
