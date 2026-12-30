//! Plot metadata, buffer-count warnings and PlotIndex property behavior measured on MT5.

use degenview_mql::indicator::IndicatorMetadata;
use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Code, Interpreter, Limits, ParseOptions, Severity, lower, parse};

struct PlotHost {
    bars: Vec<Bar>,
}

impl PlotHost {
    fn new(count: usize) -> Self {
        let bars = (0..count)
            .map(|index| Bar {
                time: 1_700_000_000 + index as i64 * 3600,
                open: 10.0 + index as f64,
                high: 11.0 + index as f64,
                low: 9.0 + index as f64,
                close: 10.5 + index as f64,
                tick_volume: 100,
                real_volume: 0,
                spread: 1,
            })
            .collect();
        Self { bars }
    }
}

impl Host for PlotHost {
    fn now_ms(&self) -> i64 {
        1_798_000_000_000
    }
    fn symbol(&self) -> &str {
        "TEST"
    }
    fn period(&self) -> i32 {
        16385
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        (symbol == "TEST" && period == 16385).then_some(&self.bars)
    }
}

fn parse_and_check(source: &str) -> degenview_mql::CheckResult {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    parsed.check()
}

#[test]
fn plot_metadata_defaults_and_buffer_count_warning_match_metaeditor() {
    let fixture = include_str!("../oracle/measurements/plot_buffer_count_probe.txt");
    for line in fixture.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Some(case) = key.strip_prefix("case.") else {
            continue;
        };
        let probe = match case {
            "1" => include_str!("../oracle/probes/PlotBufferCountProbe1.mq5"),
            "2" => include_str!("../oracle/probes/PlotBufferCountProbe2.mq5"),
            "3" => include_str!("../oracle/probes/PlotBufferCountProbe3.mq5"),
            "4" => include_str!("../oracle/probes/PlotBufferCountProbe4.mq5"),
            "5" => include_str!("../oracle/probes/PlotBufferCountProbe5.mq5"),
            "6" => include_str!("../oracle/probes/PlotBufferCountProbe6.mq5"),
            _ => continue,
        };
        let checked = parse_and_check(probe);
        let warnings = checked
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Warning)
            .filter(|diagnostic| diagnostic.code == Code::IndicatorBuffersInsufficient)
            .count();
        assert_eq!(warnings, usize::from(value == "1"), "case {case}");
    }

    let mut source = String::from(
        "#property indicator_chart_window\n#property indicator_buffers 43\n#property indicator_plots 18\n",
    );
    for (plot, draw) in (1..=18).zip([
        "DRAW_NONE",
        "DRAW_LINE",
        "DRAW_SECTION",
        "DRAW_HISTOGRAM",
        "DRAW_ARROW",
        "DRAW_HISTOGRAM2",
        "DRAW_ZIGZAG",
        "DRAW_FILLING",
        "DRAW_BARS",
        "DRAW_CANDLES",
        "DRAW_COLOR_LINE",
        "DRAW_COLOR_SECTION",
        "DRAW_COLOR_HISTOGRAM",
        "DRAW_COLOR_HISTOGRAM2",
        "DRAW_COLOR_ARROW",
        "DRAW_COLOR_ZIGZAG",
        "DRAW_COLOR_BARS",
        "DRAW_COLOR_CANDLES",
    ]) {
        source.push_str(&format!("#property indicator_type{plot} {draw}\n"));
    }
    let checked = parse_and_check(&source);
    assert!(checked.warnings().next().is_none());
    let metadata = IndicatorMetadata::extract(&checked.program);
    assert_eq!(metadata.buffer_count, 43);
    assert_eq!(metadata.plots.len(), 18);
    let expected_draws = [0, 1, 4, 2, 3, 5, 6, 7, 8, 9, 10, 13, 11, 14, 12, 15, 16, 17];
    for (plot, draw) in metadata.plots.iter().zip(expected_draws) {
        assert_eq!(plot.draw_type, draw);
        let arrow = if matches!(draw, 3 | 12) { 159 } else { 0 };
        assert_eq!(plot.arrow, arrow);
        assert_eq!(plot.arrow_shift, 0);
        assert_eq!(plot.draw_begin, 0);
        assert!(plot.show_data);
        assert_eq!(plot.shift, 0);
        assert_eq!(plot.style, 0);
        assert_eq!(plot.width, 1);
        assert_eq!(plot.color_indexes, 0);
        assert!(plot.colors.is_empty());
        assert_eq!(plot.empty_value, f64::MAX);
    }

    let color_source = r#"
#property indicator_chart_window
#property indicator_buffers 2
#property indicator_plots 1
#property indicator_type1 DRAW_COLOR_LINE
#property indicator_color1 clrRed,clrBlue,clrLime
#property indicator_label1 "AA;BB"
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[]) { return rates_total; }
"#;
    let checked = parse_and_check(color_source);
    assert!(checked.warnings().next().is_none());
    let metadata = IndicatorMetadata::extract(&checked.program);
    let plot = &metadata.plots[0];
    assert_eq!(plot.draw_type, 10);
    assert_eq!(plot.color_indexes, 3);
    assert_eq!(plot.colors, vec![255, 16_711_680, 65_280]);
    assert_eq!(plot.labels, vec!["AA", "BB"]);
}

#[test]
fn plot_index_properties_defaults_setters_and_errors_match_metaeditor() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 5
#property indicator_plots 3
#property indicator_type1 DRAW_COLOR_LINE
#property indicator_color1 clrRed,clrBlue,clrLime
#property indicator_label1 "AA;BB"
#property indicator_type2 DRAW_ARROW
#property indicator_type3 DRAW_LINE
double Out[], B1[], B2[], B3[], B4[];
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    SetIndexBuffer(1, B1, INDICATOR_COLOR_INDEX);
    SetIndexBuffer(2, B2, INDICATOR_DATA);
    SetIndexBuffer(3, B3, INDICATOR_DATA);
    SetIndexBuffer(4, B4, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int i = 0;
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(0, PLOT_DRAW_TYPE) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(0, PLOT_COLOR_INDEXES) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(0, PLOT_LINE_COLOR) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(0, PLOT_LINE_COLOR, 2) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(0, PLOT_LINE_COLOR, 3) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(1, PLOT_ARROW) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(2, PLOT_ARROW) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(2, PLOT_LINE_COLOR) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(2, PLOT_LINE_COLOR, 0) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = (double)PlotIndexGetInteger(2, PLOT_COLOR_INDEXES) * 1000.0 + (double)GetLastError();

    ResetLastError(); Out[i++] = PlotIndexGetInteger(99, PLOT_DRAW_TYPE) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = PlotIndexGetInteger(0, (ENUM_PLOT_PROPERTY_INTEGER)9999) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = PlotIndexSetInteger(99, PLOT_DRAW_TYPE, DRAW_LINE) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexSetInteger(0, (ENUM_PLOT_PROPERTY_INTEGER)9999, 1) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexSetDouble(99, PLOT_EMPTY_VALUE, 1.0) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexSetDouble(0, (ENUM_PLOT_PROPERTY_DOUBLE)9999, 1.0) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexSetString(99, PLOT_LABEL, "x") ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexSetString(0, (ENUM_PLOT_PROPERTY_STRING)9999, "x") ? 1.0 : (double)GetLastError() / 1000.0;

    PlotIndexSetInteger(1, PLOT_ARROW, 233);
    ResetLastError(); Out[i++] = PlotIndexGetInteger(1, PLOT_ARROW) * 1000.0 + (double)GetLastError();
    PlotIndexSetInteger(1, PLOT_DRAW_TYPE, DRAW_ARROW);
    ResetLastError(); Out[i++] = PlotIndexGetInteger(1, PLOT_ARROW) * 1000.0 + (double)GetLastError();
    PlotIndexSetInteger(1, PLOT_DRAW_TYPE, DRAW_LINE);
    ResetLastError(); Out[i++] = PlotIndexGetInteger(1, PLOT_ARROW) * 1000.0 + (double)GetLastError();

    ResetLastError(); Out[i++] = PlotIndexSetInteger(2, PLOT_LINE_COLOR, 0x112233) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexGetInteger(2, PLOT_COLOR_INDEXES) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = PlotIndexGetInteger(2, PLOT_LINE_COLOR) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = PlotIndexSetInteger(2, PLOT_LINE_COLOR, 1, 0x445566) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexSetInteger(2, PLOT_COLOR_INDEXES, 4) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexGetInteger(2, PLOT_LINE_COLOR, 1) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = PlotIndexGetInteger(2, PLOT_LINE_COLOR, 3) * 1000.0 + (double)GetLastError();
    ResetLastError(); Out[i++] = PlotIndexSetInteger(2, PLOT_LINE_COLOR, 1, 0x445566) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexGetInteger(2, PLOT_LINE_COLOR, 1) * 1000.0 + (double)GetLastError();

    Out[i++] = PlotIndexSetInteger(1, PLOT_ARROW_SHIFT, 5) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetInteger(1, PLOT_DRAW_BEGIN, 7) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetInteger(1, PLOT_SHOW_DATA, 0) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetInteger(1, PLOT_SHIFT, 3) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetInteger(1, PLOT_LINE_STYLE, 2) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetInteger(1, PLOT_LINE_WIDTH, 4) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetInteger(1, PLOT_COLOR_INDEXES, 6) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetDouble(1, PLOT_EMPTY_VALUE, 12.5) ? 1.0 : 0.0;
    Out[i++] = PlotIndexSetString(1, PLOT_LABEL, "AA;BB") ? 1.0 : 0.0;
    Out[i++] = (double)PlotIndexGetInteger(1, PLOT_ARROW_SHIFT);
    Out[i++] = (double)PlotIndexGetInteger(1, PLOT_DRAW_BEGIN);
    Out[i++] = (double)PlotIndexGetInteger(1, PLOT_SHOW_DATA);
    Out[i++] = (double)PlotIndexGetInteger(1, PLOT_SHIFT);
    Out[i++] = (double)PlotIndexGetInteger(1, PLOT_LINE_STYLE);
    Out[i++] = (double)PlotIndexGetInteger(1, PLOT_LINE_WIDTH);
    Out[i++] = (double)PlotIndexGetInteger(1, PLOT_COLOR_INDEXES);

    ResetLastError(); Out[i++] = PlotIndexSetInteger(0, PLOT_LINE_COLOR, 1, 0x112233) ? 1.0 : (double)GetLastError() / 1000.0;
    ResetLastError(); Out[i++] = PlotIndexGetInteger(0, PLOT_LINE_COLOR, 1) * 1000.0 + (double)GetLastError();
    return rates_total;
}
"#;
    let checked = parse_and_check(source);
    assert!(checked.warnings().next().is_none());
    let lowered = lower(checked.program);
    let host = PlotHost::new(100);
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interpreter.run_on_init().unwrap(), 0);
    let result = interpreter.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    let expected = [
        10_000.0,
        3_000.0,
        255_000.0,
        65_280_000.0,
        4_603.0,
        159_000.0,
        0.0,
        4_603.0,
        4_603.0,
        0.0,
        4_603.0,
        4_603.0,
        4.603,
        4.603,
        4.603,
        4.603,
        4.603,
        4.603,
        233_000.0,
        159_000.0,
        159_000.0,
        1.0,
        1_000.0,
        1_122_867_000.0,
        4.603,
        1.0,
        0.0,
        0.0,
        1.0,
        4_478_310_000.0,
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        5.0,
        7.0,
        0.0,
        3.0,
        2.0,
        4.0,
        6.0,
        1.0,
        1_122_867_000.0,
    ];
    assert_eq!(out.len(), 100);
    for (index, (actual, wanted)) in out[..expected.len()].iter().zip(expected).enumerate() {
        assert!(
            (actual - wanted).abs() < 1e-6,
            "out[{index}] = {actual}, expected {wanted}"
        );
    }
}
