//! Measured `#property` acceptance, error locations and file-level indicator warnings.

use degenview_mql::indicator::IndicatorMetadata;
use degenview_mql::{Code, Diagnostic, ParseOptions, Severity, parse};

fn parsed(source: &str) -> degenview_mql::ParseResult {
    let result = parse(source, &ParseOptions::default());
    assert!(
        result.diagnostics.is_empty(),
        "{}",
        result.render_diagnostics()
    );
    result
}

fn warning_count(diagnostics: &[Diagnostic], code: Code) -> usize {
    diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning && d.code == code)
        .count()
}

#[test]
fn accepted_property_directives_match_metaeditor() {
    let result = parsed(include_str!(
        "../oracle/probes/PropertyDirectivesValidProbe.mq5"
    ));
    let checked = result.check();
    assert!(checked.is_ok());
    let warnings: Vec<_> = checked.warnings().collect();
    assert!(
        warnings.is_empty(),
        "unexpected warnings: {:?}",
        warnings
            .iter()
            .map(|d| d.message.clone())
            .collect::<Vec<_>>()
    );
    let metadata = IndicatorMetadata::extract(&checked.program);
    assert!(metadata.chart_window);
    assert!(!metadata.separate_window);
    assert_eq!(metadata.buffer_count, 3);
    assert_eq!(metadata.plot_count, 2);
    assert_eq!(metadata.minimum, Some(0.0));
    assert_eq!(metadata.maximum, Some(100.0));
    assert_eq!(metadata.height, Some(120));
    assert_eq!(metadata.levels.len(), 1);
    assert_eq!(metadata.levels[0].value, 10.0);
    assert_eq!(metadata.levels[0].color, 255);
    assert_eq!(metadata.levels[0].style, 2);
    assert_eq!(metadata.levels[0].width, 2);
    assert_eq!(metadata.plots[0].colors, vec![255, 16_711_680]);
    assert_eq!(metadata.plots[0].color_indexes, 2);
    assert_eq!(metadata.plots[0].width, 2);
    assert_eq!(metadata.plots[0].style, 2);
    assert_eq!(metadata.plots[0].labels, vec!["A", "B"]);
}

#[test]
fn rejected_property_names_and_indices_match_metaeditor() {
    let result = parsed(include_str!(
        "../oracle/probes/PropertyDirectiveErrorsProbe.mq5"
    ));
    let checked = result.check();
    assert!(!checked.is_ok());
    let fixture = include_str!("../oracle/measurements/property_directives_probe.txt");
    let mut expected = Vec::new();
    for line in fixture.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let code = match key {
            "error.288" => Code::UnknownProperty,
            "error.290" => Code::InvalidPropertyIndex,
            _ => continue,
        };
        let parts: Vec<_> = value.split(',').collect();
        let line: u32 = parts[0].parse().expect("line");
        let column: u32 = parts[1].parse().expect("column");
        expected.push((line, column, code));
    }
    let mut actual: Vec<_> = checked
        .diagnostics
        .iter()
        .filter(|d| d.is_error())
        .filter_map(|d| {
            let (line, column) = result.source_map.line_col(d.span)?;
            Some((line, column, d.code))
        })
        .collect();
    actual.sort_unstable_by_key(|&(line, column, _)| (line, column));
    expected.sort_unstable_by_key(|&(line, column, _)| (line, column));
    assert_eq!(actual, expected);
    assert_eq!(
        warning_count(&checked.diagnostics, Code::IndicatorNoPlots),
        1
    );
}

#[test]
fn missing_and_conflicting_window_properties_match_metaeditor() {
    let missing = parsed(include_str!(
        "../oracle/probes/PropertyWindowMissingProbe.mq5"
    ));
    let checked = missing.check();
    assert!(checked.is_ok());
    assert_eq!(
        warning_count(&checked.diagnostics, Code::IndicatorNoWindow),
        1
    );
    assert_eq!(
        warning_count(&checked.diagnostics, Code::IndicatorNoPlots),
        1
    );
    let metadata = IndicatorMetadata::extract(&checked.program);
    assert!(metadata.chart_window);
    assert!(!metadata.separate_window);

    let both = parsed(include_str!("../oracle/probes/PropertyWindowBothProbe.mq5"));
    let checked = both.check();
    assert!(checked.is_ok());
    let duplicate: Vec<_> = checked
        .diagnostics
        .iter()
        .filter(|d| d.code == Code::IndicatorDuplicateProperty)
        .collect();
    assert_eq!(duplicate.len(), 1);
    let (line, column) = both
        .source_map
        .line_col(duplicate[0].span)
        .expect("location");
    assert_eq!((line, column), (3, 11));
    assert_eq!(
        warning_count(&checked.diagnostics, Code::IndicatorNoPlots),
        1
    );
    let metadata = IndicatorMetadata::extract(&checked.program);
    assert!(metadata.chart_window);
    assert!(!metadata.separate_window);

    let no_plots = parsed(include_str!("../oracle/probes/PropertyNoPlotsProbe.mq5"));
    let checked = no_plots.check();
    assert!(checked.is_ok());
    assert_eq!(
        warning_count(&checked.diagnostics, Code::IndicatorNoPlots),
        1
    );
    assert_eq!(
        warning_count(&checked.diagnostics, Code::IndicatorNoWindow),
        0
    );
}

#[test]
fn undeclared_show_labels_constant_and_plot_warning_match_metaeditor() {
    let result = parsed(include_str!("../oracle/probes/PropertyShowLabelsProbe.mq5"));
    let checked = result.check();
    assert!(!checked.is_ok());
    let error = checked
        .diagnostics
        .iter()
        .find(|d| d.is_error())
        .expect("error");
    assert_eq!(error.code, Code::UnknownIdentifier);
    let (line, column) = result.source_map.line_col(error.span).expect("location");
    assert_eq!((line, column), (3, 18));
    assert_eq!(
        warning_count(&checked.diagnostics, Code::IndicatorNoPlots),
        1
    );
}
