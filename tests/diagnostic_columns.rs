//! Diagnostic column regression tests tied to MetaEditor measurements.

use degenview_mql::{Code, ParseOptions, Severity, parse};

#[test]
fn implicit_conversion_warning_columns_match_metaeditor() {
    let source = include_str!("../oracle/probes/StringConversionProbe.mq5");
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "parse diagnostics:\n{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(
        !checked.diagnostics.iter().any(|d| d.is_error()),
        "unexpected check errors"
    );

    let mut actual: Vec<(u32, u32)> = checked
        .diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic.severity == Severity::Warning && diagnostic.code == Code::ImplicitConversion
        })
        .filter_map(|diagnostic| parsed.source_map.line_col(diagnostic.span))
        .collect();

    let mut expected: Vec<(u32, u32)> =
        include_str!("../oracle/measurements/string_conversion_probe.txt")
            .lines()
            .filter_map(|line| {
                let (_, values) = line.strip_prefix("warning.")?.split_once('=')?;
                let parts: Vec<u32> = values.split(',').filter_map(|v| v.parse().ok()).collect();
                match parts.as_slice() {
                    [line, column, _] => Some((*line, *column)),
                    _ => None,
                }
            })
            .collect();

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}
