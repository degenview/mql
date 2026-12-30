//! Stage 4 indicator-host tests: metadata extraction, buffer binding and OnCalculate lifecycle.

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{FixedHost, Interpreter, Limits, ParseOptions, lower, parse};

struct TestHost {
    bars: Vec<Bar>,
    clock: FixedHost,
}

impl TestHost {
    fn new(bars: Vec<Bar>) -> Self {
        Self {
            bars,
            clock: FixedHost::new(1_798_000_000_000),
        }
    }
}

impl Host for TestHost {
    fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }

    fn symbol(&self) -> &str {
        "TEST"
    }

    fn period(&self) -> i32 {
        16385 // PERIOD_H1
    }

    fn digits(&self) -> i32 {
        5
    }

    fn point(&self) -> f64 {
        0.00001
    }

    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        if symbol == "TEST" && period == 16385 {
            Some(&self.bars)
        } else {
            None
        }
    }

    fn symbol_info_double(&self, symbol: &str, property: i32) -> Option<f64> {
        if symbol == "TEST" {
            match property {
                16 => Some(self.point()),
                17 => Some(f64::from(self.digits())),
                _ => None,
            }
        } else {
            None
        }
    }

    fn symbol_info_integer(&self, symbol: &str, property: i32) -> Option<i64> {
        if symbol == "TEST" {
            match property {
                17 => Some(i64::from(self.digits())),
                0 | 76 | 88 => Some(1),
                _ => None,
            }
        } else {
            None
        }
    }

    fn symbol_info_string(&self, symbol: &str, property: i32) -> Option<String> {
        if symbol == "TEST" && property == 20 {
            Some("Test symbol".to_owned())
        } else {
            None
        }
    }

    fn custom_indicator_source(&self, name: &str) -> Option<&str> {
        if name == "Included" {
            Some(INCLUDED_INDICATOR)
        } else if name == "Loop" {
            Some(LOOP_INDICATOR)
        } else if name == "Counter" {
            Some(COUNTER_INDICATOR)
        } else if name == "History" {
            Some(HISTORY_INDICATOR)
        } else {
            None
        }
    }

    fn custom_indicator_file(&self, path: &str) -> Option<String> {
        (path == "Shared.mqh")
            .then(|| "double Scaled(double value) { return value * 3.0; }\n".to_owned())
    }
}

const COUNTER_INDICATOR: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int calls = 0;
double last_prev = 0.0;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    calls = 0;
    last_prev = 0.0;
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    calls++;
    last_prev = (double)prev_calculated;
    for(int i = 0; i < rates_total; i++)
        Out[i] = (double)calls * 1000.0 + last_prev;
    return rates_total;
}
"#;

const HISTORY_INDICATOR: &str = r#"
#property indicator_chart_window
#property indicator_buffers 2
#property indicator_plots 2
double Prev[];
double Seen[];
int OnInit()
{
    SetIndexBuffer(0, Prev, INDICATOR_DATA);
    SetIndexBuffer(1, Seen, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    Seen[rates_total - 1] = (double)rates_total;
    Prev[rates_total - 1] = (double)prev_calculated;
    return 1;
}
"#;

const LOOP_INDICATOR: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int spins = 0;
    while(rates_total >= 0) spins++;
    return rates_total;
}
"#;

const INCLUDED_INDICATOR: &str = r#"
#include "Shared.mqh"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    for(int i = 0; i < rates_total; i++) Out[i] = Scaled(close[i]);
    return rates_total;
}
"#;

fn make_bars(count: usize) -> Vec<Bar> {
    (0..count)
        .map(|i| {
            let base = i as f64;
            Bar {
                time: 1_700_000_000 + (i as i64) * 3600,
                open: base + 1.0,
                high: base + 2.0,
                low: base,
                close: base + 1.0,
                tick_volume: 100 + i as i64,
                real_volume: 200 + i as i64,
                spread: 2,
            }
        })
        .collect()
}

#[test]
fn indicator_average_metadata_and_buffers_match_expected_values() {
    let source = include_str!("../corpus/valid/indicator_average.mq5");
    let truncated = parse(source, &ParseOptions::default());
    assert!(truncated.diagnostics.is_empty());
    let checked = truncated.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);

    let metadata = &lowered.indicator;
    assert!(metadata.chart_window);
    assert!(!metadata.separate_window);
    assert_eq!(metadata.buffer_count, 2);
    assert_eq!(metadata.plot_count, 2);
    assert_eq!(metadata.plots.len(), 2);
    assert_eq!(metadata.plots[0].draw_type, 1);
    assert_eq!(metadata.plots[0].colors, vec![0x00FFFF, 0xFFFF00]);
    assert_eq!(metadata.plots[0].width, 1);
    assert_eq!(metadata.plots[0].style, 0);
    assert_eq!(metadata.plots[0].labels, vec!["Average", "Signal"]);
    assert_eq!(metadata.levels.len(), 1);
    assert_eq!(metadata.levels[0].value, 50.0);
    assert_eq!(metadata.levels[0].style, 2);
    assert_eq!(
        metadata.descriptions,
        vec!["Corpus: moving average style indicator"]
    );
    assert_eq!(
        metadata.inputs,
        vec!["Period", "Shift", "LineColor", "StartTime"]
    );
    assert_eq!(metadata.input_definitions.len(), 4);
    assert_eq!(metadata.input_definitions[0].id, "Period");
    assert_eq!(
        metadata.input_definitions[0].kind,
        degenview_mql::indicator::InputKind::Int
    );
    assert_eq!(
        metadata.input_definitions[0].default,
        degenview_mql::indicator::InputDefault::Int(14)
    );
    assert_eq!(
        metadata.input_definitions[2].kind,
        degenview_mql::indicator::InputKind::Color
    );
    assert_eq!(
        metadata.input_definitions[3].kind,
        degenview_mql::indicator::InputKind::Datetime
    );
    assert!(metadata.on_init.is_some());
    assert!(metadata.on_calculate.is_some());

    let host = TestHost::new(make_bars(100));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    assert_eq!(interp.indicator_metadata().short_name, "Corpus Average(14)");
    assert_eq!(interp.indicator_metadata().digits, Some(5));
    assert_eq!(interp.indicator_metadata().plots[0].draw_begin, 14);
    assert_eq!(
        interp.indicator_metadata().plots[0].colors,
        vec![0x00C8FF, 0xFFFF00]
    );
    assert_eq!(interp.indicator_metadata().plots[0].empty_value, f64::MAX);

    let result = interp.run_on_calculate(0).unwrap();
    assert_eq!(result.return_value, 100);
    assert_eq!(result.buffers.len(), 2);
    assert_eq!(result.buffers[0].index, 0);
    assert_eq!(result.buffers[0].values.len(), 100);
    assert_eq!(result.buffers[0].values[14], 8.5);
    assert_eq!(result.buffers[0].values[99], 93.5);
    assert_eq!(result.buffers[1].values[99], 93.0);
    assert_eq!(result.metadata.plots[0].draw_begin, 14);
}

#[test]
fn series_and_symbol_builtins_read_host_data() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return 0; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double copied[];
    int n = CopyClose(_Symbol, _Period, 0, 3, copied);
    Out[0] = n;
    Out[1] = iClose(_Symbol, _Period, 1);
    Out[2] = Bars(_Symbol, _Period);
    Out[3] = SeriesInfoInteger(_Symbol, _Period, SERIES_BARS_COUNT);
    Out[4] = SymbolInfoDouble(_Symbol, SYMBOL_POINT);
    Out[5] = SymbolInfoInteger(_Symbol, SYMBOL_DIGITS);
    Out[6] = Digits();
    Out[7] = Period();
    Out[8] = Point();
    Out[9] = copied[0];
    Out[10] = copied[2];
    Out[11] = iBarShift(_Symbol, _Period, time[99]);
    Out[12] = iHighest(_Symbol, _Period, MODE_HIGH, 5, 0);
    Out[13] = iLowest(_Symbol, _Period, MODE_LOW, 5, 0);
    Out[14] = StringLen(SymbolInfoString(_Symbol, SYMBOL_DESCRIPTION)) > 0 ? 1.0 : 0.0;
    long ref_count = -1;
    long ref_first = -1;
    long ref_sync = -1;
    long ref_last = -1;
    long ref_missing = 42;
    bool count_ok = SeriesInfoInteger(_Symbol, _Period, SERIES_BARS_COUNT, ref_count);
    bool first_ok = SeriesInfoInteger(_Symbol, _Period, SERIES_FIRSTDATE, ref_first);
    bool sync_ok = SeriesInfoInteger(_Symbol, _Period, SERIES_SYNCHRONIZED, ref_sync);
    bool last_ok = SeriesInfoInteger(_Symbol, _Period, SERIES_LASTBAR_DATE, ref_last);
    bool missing_ok = SeriesInfoInteger("MISSING", _Period, SERIES_BARS_COUNT, ref_missing);
    bool bad_prop_ok = SeriesInfoInteger(_Symbol, _Period, 3, ref_missing);
    Out[15] = count_ok && first_ok && sync_ok && last_ok ? 1.0 : 0.0;
    Out[16] = (double)ref_count;
    Out[17] = (double)ref_first;
    Out[18] = (double)ref_sync;
    Out[19] = (double)ref_last;
    Out[20] = missing_ok ? 1.0 : 0.0;
    Out[21] = (double)ref_missing;
    Out[22] = bad_prop_ok ? 1.0 : 0.0;
    Out[23] = (double)ref_missing;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let metadata = &lowered.indicator;
    assert_eq!(metadata.buffer_count, 1);
    assert_eq!(metadata.plot_count, 1);
    let host = TestHost::new(make_bars(100));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 3.0);
    assert_eq!(out[1], 99.0); // iClose shift 1: bar 98 close = 99
    assert_eq!(out[2], 100.0);
    assert_eq!(out[3], 100.0);
    assert!((out[4] - 0.00001).abs() < 1e-12);
    assert_eq!(out[5], 5.0);
    assert_eq!(out[6], 5.0);
    assert_eq!(out[7], 16385.0);
    assert!((out[8] - 0.00001).abs() < 1e-12);
    assert_eq!(out[9], 98.0); // copied oldest of last 3 bars: bar 97 close
    assert_eq!(out[10], 100.0);
    assert_eq!(out[11], 0.0); // newest bar shift is 0
    assert_eq!(out[12], 0.0); // highest high among last 5 bars is newest -> shift 0
    assert_eq!(out[13], 4.0); // lowest low is oldest of last 5 -> shift 4
    assert_eq!(out[14], 1.0);
    assert_eq!(out[15], 1.0);
    assert_eq!(out[16], 100.0);
    assert_eq!(out[17], 1_700_000_000.0);
    assert_eq!(out[18], 1.0);
    assert_eq!(out[19], 1_700_000_000.0 + 99.0 * 3600.0);
    assert_eq!(out[20], 0.0);
    assert_eq!(out[21], 42.0);
    assert_eq!(out[22], 0.0);
    assert_eq!(out[23], 42.0);
}

#[test]
fn icustom_resolves_host_include_files() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int handle = iCustom(_Symbol, _Period, "Included");
    if(handle == INVALID_HANDLE) { Out[0] = -1.0; return rates_total; }
    double values[];
    int copied = CopyBuffer(handle, 0, 0, 5, values);
    Out[0] = copied;
    Out[1] = copied > 0 ? values[0] : -2.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(10));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 5.0);
    assert_eq!(out[1], 18.0);
}

#[test]
fn copy_buffer_into_indicator_buffer_fills_partial_calls_in_place() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 3
#property indicator_plots 1
#property indicator_type1 DRAW_LINE
double Out[];
double Atr[];
double Rev[];
int handle;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    SetIndexBuffer(1, Atr, INDICATOR_CALCULATIONS);
    SetIndexBuffer(2, Rev, INDICATOR_CALCULATIONS);
    ArraySetAsSeries(Rev, true);
    handle = iATR(_Symbol, _Period, 3);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int to_copy = (prev_calculated > rates_total || prev_calculated <= 0) ? rates_total : rates_total - prev_calculated + 1;
    if(CopyBuffer(handle, 0, 0, to_copy, Atr) <= 0) return 0;
    if(CopyBuffer(handle, 0, 0, to_copy, Rev) <= 0) return 0;
    int first = (prev_calculated > rates_total || prev_calculated <= 0) ? 0 : prev_calculated - 1;
    for(int i = first; i < rates_total; i++)
        if(i > 0)
            Out[i] = Atr[i];
    Out[0] = ArraySize(Atr);
    Out[1] = Atr[rates_total - 1];
    Out[2] = ArraySize(Rev);
    Out[3] = Rev[0];
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(100));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let first = interp.run_on_calculate(0).unwrap();
    let out = &first.buffers[0].values;
    assert_eq!(out[0], 100.0);
    assert_eq!(out[2], 100.0);
    assert_eq!(out[1], out[3]);
    assert!(out[1] > 0.0);
    let second = interp.run_on_calculate(100).unwrap();
    let out = &second.buffers[0].values;
    assert_eq!(out[0], 100.0);
    assert_eq!(out[2], 100.0);
    assert_eq!(out[1], out[3]);
    assert!(out[1] > 0.0);
}

#[test]
fn wpr_and_demarker_handles_copy_values() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 2
#property indicator_plots 2
double W[];
double D[];
int OnInit()
{
    SetIndexBuffer(0, W, INDICATOR_DATA);
    SetIndexBuffer(1, D, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int hw = iWPR(_Symbol, _Period, 5);
    int hd = iDeMarker(_Symbol, _Period, 5);
    double w[2];
    double d[2];
    int cw = CopyBuffer(hw, 0, 0, 2, w);
    int cd = CopyBuffer(hd, 0, 0, 2, d);
    W[0] = hw >= 0 ? 1.0 : 0.0;
    W[1] = cw;
    W[2] = w[0];
    W[3] = w[1];
    D[0] = hd >= 0 ? 1.0 : 0.0;
    D[1] = cd;
    D[2] = d[1];
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(30));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let w = &result.buffers[0].values;
    let d = &result.buffers[1].values;
    assert_eq!(w[0], 1.0);
    assert_eq!(w[1], 2.0);
    assert!((-100.0..=0.0).contains(&w[2]));
    assert!((-100.0..=0.0).contains(&w[3]));
    assert_eq!(d[0], 1.0);
    assert_eq!(d[1], 2.0);
    assert!((0.0..=1.0).contains(&d[2]));
}

#[test]
fn indicator_set_double_accepts_a_level_modifier() {
    let source = r#"
#property indicator_separate_window
#property indicator_buffers 1
#property indicator_plots 1
#property indicator_type1 DRAW_LINE
#property indicator_level1 10.0
double Out[];
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 42.5);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(10));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    assert_eq!(interp.indicator_metadata().levels[0].value, 42.5);
}

#[test]
fn indicator_buffer_series_flag_set_before_binding_is_kept() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
#property indicator_type1 DRAW_LINE
double Out[];
int OnInit()
{
    ArraySetAsSeries(Out, true);
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    Out[0] = 123.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(100));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[99], 123.0);
    assert_eq!(out[0], 0.0);
}

#[test]
fn indicator_functions_accept_null_symbol_and_current_period() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int handle = iMA(NULL, PERIOD_CURRENT, 3, 0, MODE_SMA, PRICE_CLOSE);
    double values[];
    int copied = CopyBuffer(handle, 0, 0, 2, values);
    Out[0] = handle >= 0 ? 1.0 : 0.0;
    Out[1] = copied;
    Out[2] = values[0];
    Out[3] = values[1];
    Out[4] = iClose(NULL, 0, 0);
    Out[5] = PeriodSeconds();
    Out[6] = PeriodSeconds(PERIOD_CURRENT);
    Out[7] = PeriodSeconds(PERIOD_M5);
    Out[8] = Bars(NULL, 0);
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(100));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 1.0);
    assert_eq!(out[1], 2.0);
    assert_eq!(out[2], 98.0);
    assert_eq!(out[3], 99.0);
    assert_eq!(out[4], 100.0);
    assert_eq!(out[5], 3600.0);
    assert_eq!(out[6], 3600.0);
    assert_eq!(out[7], 300.0);
    assert_eq!(out[8], 100.0);
}

#[test]
fn negative_property_bounds_and_levels_are_parsed() {
    let source = r#"
#property indicator_separate_window
#property indicator_buffers 1
#property indicator_plots 1
#property indicator_type1 DRAW_LINE
#property indicator_minimum -100
#property indicator_maximum 100
#property indicator_level1 -50
#property indicator_level2 0
#property indicator_level3 50
double Out[];
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let metadata = &lowered.indicator;
    assert_eq!(metadata.minimum, Some(-100.0));
    assert_eq!(metadata.maximum, Some(100.0));
    let levels: Vec<f64> = metadata.levels.iter().map(|level| level.value).collect();
    assert_eq!(levels, vec![-50.0, 0.0, 50.0]);
}

#[test]
fn builtin_ma_handle_and_copy_buffer() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int handle = iMA(_Symbol, _Period, 3, 0, MODE_SMA, PRICE_CLOSE);
    double buf[];
    int copied = CopyBuffer(handle, 0, 0, 2, buf);
    Out[0] = handle >= 0 ? 1.0 : 0.0;
    Out[1] = copied;
    Out[2] = buf[0];
    Out[3] = buf[1];
    Out[4] = BarsCalculated(handle);
    Out[5] = IndicatorRelease(handle) ? 1.0 : 0.0;
    Out[6] = BarsCalculated(handle);
    int rsi_handle = iRSI(_Symbol, _Period, 3, PRICE_CLOSE);
    double rsi_buf[];
    Out[7] = CopyBuffer(rsi_handle, 0, 0, 1, rsi_buf);
    Out[8] = rsi_buf[0];
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(100));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 1.0);
    assert_eq!(out[1], 2.0);
    assert_eq!(out[2], 98.0);
    assert_eq!(out[3], 99.0);
    assert_eq!(out[4], 100.0);
    assert_eq!(out[5], 1.0);
    // BarsCalculated on a released/invalid handle reports -1 as MT5 specifies.
    assert_eq!(out[6], -1.0);
    assert_eq!(out[7], 1.0);
    assert_eq!(out[8], 100.0);
}

struct CsvHost {
    symbol: String,
    period: i32,
    digits: i32,
    point: f64,
    bars: Vec<Bar>,
    clock: FixedHost,
}

impl Host for CsvHost {
    fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }
    fn symbol(&self) -> &str {
        &self.symbol
    }
    fn period(&self) -> i32 {
        self.period
    }
    fn digits(&self) -> i32 {
        self.digits
    }
    fn point(&self) -> f64 {
        self.point
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        if symbol == self.symbol && period == self.period {
            Some(&self.bars)
        } else {
            None
        }
    }
    fn custom_indicator_source(&self, name: &str) -> Option<&str> {
        if name == "SmaSample" {
            Some(include_str!("../oracle/indicators/SmaSample.mq5"))
        } else {
            None
        }
    }
}

fn compare_sma_fixture(symbol: &str, period: i32, csv: &str, bar_count: usize) {
    let mut lines = csv.lines();
    let header = lines.next().unwrap_or("");
    assert!(header.contains("values="));
    let mut bars = Vec::new();
    let mut expected = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 9 {
            continue;
        }
        bars.push(Bar {
            time: fields[0].parse().unwrap(),
            open: fields[1].parse().unwrap(),
            high: fields[2].parse().unwrap(),
            low: fields[3].parse().unwrap(),
            close: fields[4].parse().unwrap(),
            tick_volume: fields[5].parse().unwrap(),
            real_volume: fields[6].parse().unwrap(),
            spread: fields[7].parse().unwrap(),
        });
        expected.push(fields[8].parse::<f64>().unwrap());
    }
    assert_eq!(bars.len(), bar_count);
    let host = CsvHost {
        symbol: symbol.to_owned(),
        period,
        digits: 5,
        point: 0.00001,
        bars,
        clock: FixedHost::default(),
    };
    let parsed = parse(
        include_str!("../oracle/indicators/SmaSample.mq5"),
        &ParseOptions::default(),
    );
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    assert_eq!(result.return_value, bar_count as i64);
    assert_eq!(interp.indicator_metadata().short_name, "SMA(14)");
    assert_eq!(interp.indicator_metadata().plots[0].draw_begin, 14);
    let values = &result.buffers[0].values;
    assert_eq!(values.len(), bar_count);
    let mut compared = 0usize;
    for (index, (got, want)) in values.iter().zip(expected.iter()).enumerate().skip(13) {
        assert!(
            (got - want).abs() < 1e-6,
            "bar {index}: ours {got} mt5 {want}"
        );
        compared += 1;
    }
    assert_eq!(compared, bar_count - 13);
}

#[test]
fn oracle_indicator_sma_eurusd_h1_matches_mt5_buffer() {
    compare_sma_fixture(
        "EURUSD",
        16385,
        include_str!("../oracle/measurements/indicator_sma_eurusd_h1.csv"),
        200,
    );
}

#[test]
fn oracle_indicator_sma_gbpusd_h4_matches_mt5_buffer() {
    compare_sma_fixture(
        "GBPUSD",
        16388,
        include_str!("../oracle/measurements/indicator_sma_gbpusd_h4.csv"),
        150,
    );
}

#[test]
fn events_and_buffer_resize_protection() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int g_timer_ticks = 0;
long g_event_id = 0;
long g_event_lparam = 0;
double g_event_dparam = 0.0;
string g_event_sparam = "";
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    EventSetMillisecondTimer(250);
    EventChartCustom(7, 3, 1.5, "payload");
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    ResetLastError();
    Out[0] = g_timer_ticks;
    Out[1] = (double)g_event_id;
    Out[2] = (double)g_event_lparam;
    Out[3] = g_event_dparam;
    Out[4] = (double)StringLen(g_event_sparam);
    Out[5] = (double)ArrayResize(Out, 10);
    Out[6] = (double)GetLastError();
    return rates_total;
}
void OnTimer() { g_timer_ticks++; }
void OnChartEvent(const int id, const long &lparam, const double &dparam, const string &sparam)
{
    g_event_id = id;
    g_event_lparam = lparam;
    g_event_dparam = dparam;
    g_event_sparam = sparam;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(50));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    assert_eq!(interp.timer_interval_ms(), Some(250));
    assert!(interp.timer_is_millisecond());
    interp.run_on_timer().unwrap();
    interp.run_on_timer().unwrap();
    let event = interp
        .take_chart_custom_event()
        .expect("custom event queued");
    assert_eq!(event.0, 1007);
    assert_eq!(event.1, 3);
    assert_eq!(event.2, 1.5);
    assert_eq!(event.3, "payload");
    interp
        .run_on_chart_event(event.0, event.1, event.2, &event.3)
        .unwrap();
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 2.0);
    assert_eq!(out[1], 1007.0);
    assert_eq!(out[2], 3.0);
    assert_eq!(out[3], 1.5);
    assert_eq!(out[4], 7.0);
    assert_eq!(out[5], -1.0);
    assert_eq!(out[6], 4007.0);
}

#[test]
fn copy_series_and_rates_copy_selected_fields_in_rates_order() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    datetime times[];
    double closes[];
    long ticks[];
    int spreads[];
    long reals[];
    int n = CopySeries(_Symbol, _Period, 0, 3,
        COPY_RATES_CLOSE | COPY_RATES_TIME | COPY_RATES_VOLUME_TICK | COPY_RATES_VOLUME_REAL | COPY_RATES_SPREAD,
        times, closes, ticks, spreads, reals);
    Out[0] = n;
    Out[1] = n > 0 ? closes[0] : -1.0;
    Out[2] = n > 0 ? (double)times[0] : -1.0;
    Out[3] = n > 0 ? (double)ticks[0] : -1.0;
    Out[4] = n > 0 ? (double)reals[0] : -1.0;
    Out[5] = n > 0 ? (double)spreads[0] : -1.0;
    Out[6] = n > 0 ? closes[2] : -1.0;
    Out[7] = n > 0 ? (double)times[2] : -1.0;
    double rv[];
    int rn = CopyRealVolume(_Symbol, _Period, 0, 1, rv);
    Out[8] = rn;
    Out[9] = rn > 0 ? rv[0] : -1.0;
    Out[10] = (double)iRealVolume(_Symbol, _Period, 0);
    Out[11] = (double)iVolume(_Symbol, _Period, 0);
    MqlRates rates[];
    int rn2 = CopyRates(_Symbol, _Period, 0, 1, rates);
    Out[12] = rn2;
    Out[13] = rn2 > 0 ? (double)rates[0].spread : -1.0;
    Out[14] = rn2 > 0 ? (double)rates[0].real_volume : -1.0;
    Out[15] = rn2 > 0 ? (double)rates[0].tick_volume : -1.0;
    Out[16] = rn2 > 0 ? (double)rates[0].time : -1.0;
    double missing[];
    Out[17] = CopySeries("MISSING", _Period, 0, 3, COPY_RATES_CLOSE, missing);
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(25));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 3.0);
    assert_eq!(out[1], 23.0);
    assert_eq!(out[2], 1_700_000_000.0 + 22.0 * 3600.0);
    assert_eq!(out[3], 122.0);
    assert_eq!(out[4], 222.0);
    assert_eq!(out[5], 2.0);
    assert_eq!(out[6], 25.0);
    assert_eq!(out[7], 1_700_000_000.0 + 24.0 * 3600.0);
    assert_eq!(out[8], 1.0);
    assert_eq!(out[9], 224.0);
    assert_eq!(out[10], 224.0);
    assert_eq!(out[11], 124.0);
    assert_eq!(out[12], 1.0);
    assert_eq!(out[13], 2.0);
    assert_eq!(out[14], 224.0);
    assert_eq!(out[15], 124.0);
    assert_eq!(out[16], 1_700_000_000.0 + 24.0 * 3600.0);
    assert_eq!(out[17], -1.0);
}

#[test]
fn icustom_runs_nested_indicator_from_host_source() {
    let csv = include_str!("../oracle/measurements/indicator_sma_eurusd_h1.csv");
    let mut lines = csv.lines();
    let _ = lines.next();
    let mut bars = Vec::new();
    let mut expected = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 9 {
            continue;
        }
        bars.push(Bar {
            time: fields[0].parse().unwrap(),
            open: fields[1].parse().unwrap(),
            high: fields[2].parse().unwrap(),
            low: fields[3].parse().unwrap(),
            close: fields[4].parse().unwrap(),
            tick_volume: fields[5].parse().unwrap(),
            real_volume: fields[6].parse().unwrap(),
            spread: fields[7].parse().unwrap(),
        });
        expected.push(fields[8].parse::<f64>().unwrap());
    }
    let host = CsvHost {
        symbol: "EURUSD".to_owned(),
        period: 16385,
        digits: 5,
        point: 0.00001,
        bars,
        clock: FixedHost::default(),
    };
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int handle = iCustom("EURUSD", PERIOD_H1, "SmaSample", 14);
    if(handle == INVALID_HANDLE)
    {
        Out[0] = -1.0;
        return rates_total;
    }
    double vals[];
    int n = CopyBuffer(handle, 0, 0, 150, vals);
    Out[0] = n;
    for(int i = 0; i < n && i + 1 < rates_total; i++)
        Out[i + 1] = vals[i];
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 150.0);
    for j in 0..150usize {
        let got = out[j + 1];
        let want = expected[50 + j];
        assert!((got - want).abs() < 1e-6, "j {j}: ours {got} mt5 {want}");
    }
    // Unknown custom indicator fails cleanly.
    let bad_source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int handle = iCustom("EURUSD", PERIOD_H1, "MissingIndicator");
    Out[0] = (double)handle;
    Out[1] = (double)GetLastError();
    return rates_total;
}
"#;
    let parsed = parse(bad_source, &ParseOptions::default());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    assert_eq!(result.buffers[0].values[0], -1.0);
    assert_eq!(result.buffers[0].values[1], 4802.0);
}

#[test]
fn oracle_builtin_indicators_match_mt5_on_fixture() {
    let csv = include_str!("../oracle/measurements/builtin_eurusd_h1.csv");
    let mut lines = csv.lines();
    let header = lines.next().unwrap_or("");
    assert!(header.contains("bars=200"));
    let mut bars = Vec::new();
    let mut columns: Vec<[f64; 32]> = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 32 {
            continue;
        }
        let values: Vec<f64> = fields.iter().map(|v| v.parse::<f64>().unwrap()).collect();
        let row: [f64; 32] = values.try_into().unwrap();
        bars.push(Bar {
            time: row[0] as i64,
            open: row[1],
            high: row[2],
            low: row[3],
            close: row[4],
            tick_volume: row[5] as i64,
            real_volume: row[6] as i64,
            spread: row[7] as i32,
        });
        columns.push(row);
    }
    assert_eq!(bars.len(), 200);
    let host = CsvHost {
        symbol: "EURUSD".to_owned(),
        period: 16385,
        digits: 5,
        point: 0.00001,
        bars,
        clock: FixedHost::default(),
    };
    let source = include_str!("../oracle/indicators/BuiltinHandles.mq5");
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    assert_eq!(result.buffers.len(), 24);

    let check_range = |buffer: usize, column: usize, from: usize, to: usize, tol: f64| {
        let values = &result.buffers[buffer].values;
        for index in from..to {
            let got = values[index];
            let want = columns[index][column];
            assert!(
                (got - want).abs() <= tol,
                "buffer {buffer} col {column} bar {index}: ours {got} mt5 {want} diff {}",
                (got - want).abs()
            );
        }
    };
    // Exact deterministic formulas (after their warm-up bars).
    check_range(0, 8, 13, 200, 1e-7); // SMA
    check_range(3, 11, 13, 200, 1e-7); // LWMA
    check_range(5, 13, 20, 200, 1e-7); // ATR (SMA)
    check_range(6, 14, 25, 200, 1e-7); // StdDev
    check_range(7, 15, 14, 200, 1e-7); // Momentum
    check_range(8, 16, 20, 200, 1e-6); // CCI
    // A finite host history leaves its first bar uncalculated for iVolumes; this 200-bar
    // fixture is a slice of MT5 history, so compare from the second host bar.
    check_range(10, 28, 1, 200, 1e-6); // Volumes
    check_range(13, 17, 25, 200, 1e-7); // Bands middle
    check_range(14, 18, 25, 200, 1e-7); // Bands upper
    check_range(15, 19, 25, 200, 1e-7); // Bands lower
    // Recursive averages depend on older MT5 history before our 200-bar window; at the
    // trailing bars the difference has decayed below the tolerances below.
    check_range(1, 9, 150, 200, 1e-5); // EMA
    check_range(2, 10, 150, 200, 1e-5); // SMMA
    check_range(4, 12, 180, 200, 1e-4); // RSI
    check_range(11, 20, 100, 200, 1e-5); // MACD main
    check_range(12, 21, 180, 200, 1e-4); // MACD signal
    // Stochastic uses smoothed numerator/denominator; ADX uses EMA of DM/TR ratios.
    check_range(16, 22, 20, 200, 1e-6); // Stochastic main
    check_range(17, 23, 20, 200, 1e-6); // Stochastic signal
    check_range(18, 24, 150, 200, 1e-4); // ADX main
    check_range(19, 25, 150, 200, 1e-4); // ADX +DI
    check_range(20, 26, 150, 200, 1e-4); // ADX -DI
    // SAR starts from the host's first bar with MT5's short-history initialization; on this
    // 200-bar slice its state finishes synchronizing with MT5's older history at bar 50. The
    // deeper-history fixture in tests/indicator_warmup.rs matches from the first window bar.
    check_range(21, 29, 50, 200, 1e-7); // SAR
    check_range(22, 30, 13, 200, 1e-7); // WPR
    check_range(23, 31, 14, 200, 1e-7); // DeMarker
    // OBV is cumulative from full MT5 history; differences between adjacent bars match.
    let obv = &result.buffers[9].values;
    for index in 1..200 {
        let ours_delta = obv[index] - obv[index - 1];
        let mt5_delta = columns[index][27] - columns[index - 1][27];
        assert!(
            (ours_delta - mt5_delta).abs() < 1e-6,
            "OBV delta bar {index}: ours {ours_delta} mt5 {mt5_delta}"
        );
    }
}

#[test]
fn second_calculation_keeps_earlier_buffer_values() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return 0; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    for(int i = prev_calculated > 0 ? prev_calculated - 1 : 0; i < rates_total; i++)
        Out[i] = close[i];
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok());
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(3));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let first = interp.run_on_calculate(0).unwrap();
    assert_eq!(first.buffers[0].values, vec![1.0, 2.0, 3.0]);
    let second = interp.run_on_calculate(first.return_value).unwrap();
    assert_eq!(second.buffers[0].values, vec![1.0, 2.0, 3.0]);
    assert_eq!(second.return_value, 3);
}

#[test]
fn builtin_handle_recalculates_when_host_series_changes() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int Handle = INVALID_HANDLE;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    Handle = iMA(_Symbol, _Period, 2, 0, MODE_SMA, PRICE_CLOSE);
    return Handle == INVALID_HANDLE ? INIT_FAILED : INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double values[];
    int copied = CopyBuffer(Handle, 0, 0, 2, values);
    Out[0] = (double)copied;
    Out[1] = copied > 0 ? values[0] : -1.0;
    Out[2] = copied > 1 ? values[1] : -1.0;
    Out[3] = (double)BarsCalculated(Handle);
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut old_bars = make_bars(4);
    old_bars[0].close = 10.0;
    old_bars[1].close = 10.0;
    old_bars[2].close = 20.0;
    old_bars[3].close = 20.0;
    let mut new_bars = make_bars(5);
    new_bars[0].close = 10.0;
    new_bars[1].close = 10.0;
    new_bars[2].close = 20.0;
    new_bars[3].close = 20.0;
    new_bars[4].close = 30.0;
    let mut interp = Interpreter::new_owned(
        lowered,
        Box::new(TestHost::new(old_bars)),
        Limits::default(),
    );
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let first = interp.run_on_calculate(0).unwrap();
    assert_eq!(first.buffers[0].values[0], 2.0);
    assert_eq!(first.buffers[0].values[1], 15.0);
    assert_eq!(first.buffers[0].values[2], 20.0);
    assert_eq!(first.buffers[0].values[3], 4.0);

    assert!(interp.set_host(Box::new(TestHost::new(new_bars))));
    let second = interp.run_on_calculate(4).unwrap();
    assert_eq!(second.buffers[0].values[0], 2.0);
    assert_eq!(second.buffers[0].values[1], 20.0);
    assert_eq!(second.buffers[0].values[2], 25.0);
    assert_eq!(second.buffers[0].values[3], 5.0);
}

#[test]
fn indicator_handle_as_applied_price_resolves_the_dependency() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int base = iMA(_Symbol, _Period, 2, 0, MODE_SMA, PRICE_CLOSE);
    int chained = iMA(_Symbol, _Period, 2, 0, MODE_SMA, base);
    double values[];
    int copied = CopyBuffer(chained, 0, 0, 3, values);
    Out[0] = (double)copied;
    Out[1] = copied > 0 ? values[0] : -1.0;
    Out[2] = copied > 1 ? values[1] : -1.0;
    Out[3] = copied > 2 ? values[2] : -1.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut bars = make_bars(6);
    for (index, bar) in bars.iter_mut().take(6).enumerate() {
        bar.close = (index as f64 + 1.0) * 10.0;
    }
    let host = TestHost::new(bars);
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    // Base SMA2: [0, 15, 25, 35, 45, 55]; chained SMA2: [0, 7.5, 20, 30, 40, 50].
    assert_eq!(&out[..4], &[3.0, 30.0, 40.0, 50.0]);
}

#[test]
fn array_is_series_is_separate_from_index_direction() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    Out[0] = ArrayIsSeries(close) ? 1.0 : 0.0;
    Out[1] = ArrayGetAsSeries(close) ? 1.0 : 0.0;
    ArraySetAsSeries(close, true);
    Out[2] = ArrayIsSeries(close) ? 1.0 : 0.0;
    Out[3] = ArrayGetAsSeries(close) ? 1.0 : 0.0;
    double local[];
    ArraySetAsSeries(local, true);
    Out[4] = ArrayIsSeries(local) ? 1.0 : 0.0;
    Out[5] = ArrayGetAsSeries(local) ? 1.0 : 0.0;
    Out[6] = ArrayIsSeries(Out) ? 1.0 : 0.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(10));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(&out[..7], &[1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0]);
}

#[test]
fn invalid_event_handler_signatures_fail_checking() {
    let parsed = parse(
        "double OnCalculate() { return 7; }",
        &ParseOptions::default(),
    );
    let checked = parsed.check();
    assert!(!checked.is_ok());
    assert!(
        checked
            .errors()
            .any(|error| error.code == degenview_mql::Code::InvalidEventHandler),
        "{:?}",
        checked.diagnostics
    );
    let parsed = parse(
        "int OnCalculate(const int rates_total)`",
        &ParseOptions::default(),
    );
    let checked = parsed.check();
    assert!(!checked.is_ok());
    assert!(
        checked
            .errors()
            .any(|error| error.code == degenview_mql::Code::InvalidEventHandler),
        "{:?}",
        checked.diagnostics
    );
}

#[test]
fn nested_icustom_propagates_the_shared_instruction_budget() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int handle = iCustom(_Symbol, _Period, "Loop");
    double values[];
    CopyBuffer(handle, 0, 0, 1, values);
    Out[0] = (double)handle;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(2));
    let limits = Limits {
        max_instructions: 500,
        ..Limits::default()
    };
    let mut interp = Interpreter::new(lowered, &host, limits);
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let error = interp.run_on_calculate(0).unwrap_err();
    assert_eq!(error.code.id(), "MQL4008");
}
fn calculate(interp: &mut Interpreter<'_>, bars: Vec<Bar>) -> Vec<f64> {
    assert!(interp.set_host(Box::new(TestHost::new(bars))));
    let result = interp.run_on_calculate(0).expect("OnCalculate");
    result.buffers[0].values.clone()
}

fn owned(source: &str, limits: Limits, bars: Vec<Bar>) -> Interpreter<'static> {
    let parsed = parse(source, &ParseOptions::default());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    Interpreter::new_owned(
        lower(checked.program),
        Box::new(TestHost::new(bars)),
        limits,
    )
}

const HANDLE_FROM_ON_INIT: &str = r#"
#property indicator_chart_window
#property indicator_buffers 2
#property indicator_plots 2
double Average[];
double Handles[];
int first;
int OnInit()
{
    SetIndexBuffer(0, Average, INDICATOR_DATA);
    SetIndexBuffer(1, Handles, INDICATOR_DATA);
    first = iMA(_Symbol, _Period, 3, 0, MODE_SMA, PRICE_CLOSE);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double latest[];
    if(CopyBuffer(first, 0, 0, 1, latest) == 1) Average[rates_total - 1] = latest[0];
    Handles[rates_total - 1] = iMA(_Symbol, _Period, 3, 0, MODE_SMA, PRICE_CLOSE) - first;
    return rates_total;
}
"#;

#[test]
fn a_handle_follows_the_bars_and_is_reused() {
    let mut interp = owned(HANDLE_FROM_ON_INIT, Limits::default(), make_bars(5));
    assert_eq!(interp.run_on_init().expect("OnInit"), 0);
    // make_bars closes at i + 1, so the SMA of the last three is count - 1.
    assert_eq!(calculate(&mut interp, make_bars(5)).last(), Some(&4.0));
    assert_eq!(calculate(&mut interp, make_bars(8)).last(), Some(&7.0));
    let mut moved = make_bars(8);
    moved[7].close = 14.0;
    assert_eq!(calculate(&mut interp, moved).last(), Some(&9.0));
    let handles = interp.run_on_calculate(0).expect("OnCalculate").buffers[1]
        .values
        .clone();
    assert_eq!(handles.last(), Some(&0.0), "iMA made a second handle");
}

#[test]
fn the_instruction_budget_bounds_one_call_not_the_scripts_life() {
    let limits = Limits {
        max_instructions: 1_000,
        ..Limits::default()
    };
    let mut interp = owned(HANDLE_FROM_ON_INIT, limits, make_bars(5));
    assert_eq!(interp.run_on_init().expect("OnInit"), 0);
    for tick in 0..500 {
        assert!(interp.run_on_calculate(0).is_ok(), "tick {tick}");
    }
}

#[test]
fn an_indicator_that_opens_itself_fails_instead_of_recursing() {
    struct Selfish(TestHost);
    impl Host for Selfish {
        fn now_ms(&self) -> i64 {
            self.0.now_ms()
        }
        fn symbol(&self) -> &str {
            self.0.symbol()
        }
        fn period(&self) -> i32 {
            self.0.period()
        }
        fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
            self.0.bars(symbol, period)
        }
        fn custom_indicator_source(&self, _name: &str) -> Option<&str> {
            Some(SELF_OPENING)
        }
    }
    const SELF_OPENING: &str = r#"
#property indicator_chart_window
int OnInit() { return iCustom(_Symbol, _Period, "Me") == INVALID_HANDLE ? INIT_FAILED : INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const int begin, const double &price[]) { return rates_total; }
"#;
    let parsed = parse(SELF_OPENING, &ParseOptions::default());
    let checked = parsed.check();
    let host = Selfish(TestHost::new(make_bars(3)));
    let mut interp = Interpreter::new(lower(checked.program), &host, Limits::default());
    assert_eq!(interp.run_on_init().expect("OnInit"), 1);
}

#[test]
fn an_icustom_handle_follows_the_bars() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Latest[];
int saved;
int OnInit()
{
    SetIndexBuffer(0, Latest, INDICATOR_DATA);
    saved = iCustom(_Symbol, _Period, "Included");
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double values[];
    if(CopyBuffer(saved, 0, 0, 1, values) == 1) Latest[rates_total - 1] = values[0];
    return rates_total;
}
"#;
    let mut interp = owned(source, Limits::default(), make_bars(5));
    assert_eq!(interp.run_on_init().expect("OnInit"), 0);
    assert_eq!(calculate(&mut interp, make_bars(5)).last(), Some(&15.0));
    assert_eq!(calculate(&mut interp, make_bars(8)).last(), Some(&24.0));
}

#[test]
fn icustom_keeps_child_instance_state_and_prev_calculated() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int handle = INVALID_HANDLE;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    handle = iCustom(_Symbol, _Period, "Counter");
    return handle == INVALID_HANDLE ? INIT_FAILED : INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double values[];
    int copied = CopyBuffer(handle, 0, 0, 1, values);
    Out[rates_total - 1] = copied == 1 ? values[0] : -1.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new_owned(
        lowered,
        Box::new(TestHost::new(make_bars(5))),
        Limits::default(),
    );
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let first = interp.run_on_calculate(0).unwrap();
    assert_eq!(first.buffers[0].values[4], 1000.0);
    assert!(interp.set_host(Box::new(TestHost::new(make_bars(6)))));
    let second = interp.run_on_calculate(first.return_value).unwrap();
    assert_eq!(second.buffers[0].values[5], 2005.0);
    assert!(interp.set_host(Box::new(TestHost::new(make_bars(7)))));
    let third = interp.run_on_calculate(second.return_value).unwrap();
    assert_eq!(third.buffers[0].values[6], 3006.0);
}

#[test]
fn failed_handle_refresh_does_not_serve_stale_buffers() {
    struct EmptyHost(TestHost);
    impl Host for EmptyHost {
        fn now_ms(&self) -> i64 {
            self.0.now_ms()
        }
        fn symbol(&self) -> &str {
            self.0.symbol()
        }
        fn period(&self) -> i32 {
            self.0.period()
        }
        fn digits(&self) -> i32 {
            self.0.digits()
        }
        fn point(&self) -> f64 {
            self.0.point()
        }
        fn bars(&self, _symbol: &str, _period: i32) -> Option<&[Bar]> {
            None
        }
    }
    let source = r#"
int handle = INVALID_HANDLE;
int Probe()
{
    if(handle == INVALID_HANDLE)
        handle = iMA(_Symbol, _Period, 2, 0, MODE_SMA, PRICE_CLOSE);
    double values[];
    return CopyBuffer(handle, 0, 0, 1, values);
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new_owned(
        lowered,
        Box::new(TestHost::new(make_bars(5))),
        Limits::default(),
    );
    assert_eq!(interp.run("Probe", Vec::new()).unwrap().as_i64(), Some(1));
    assert!(interp.set_host(Box::new(EmptyHost(TestHost::new(Vec::new())))));
    assert_eq!(interp.run("Probe", Vec::new()).unwrap().as_i64(), Some(-1));
}

#[test]
fn nested_icustom_work_shares_the_parent_instruction_budget() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Latest[];
int saved;
int OnInit()
{
    SetIndexBuffer(0, Latest, INDICATOR_DATA);
    saved = iCustom(_Symbol, _Period, "Included");
    return saved == INVALID_HANDLE ? INIT_FAILED : INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double values[];
    if(CopyBuffer(saved, 0, 0, 1, values) == 1) Latest[rates_total - 1] = values[0];
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut measure = Interpreter::new_owned(
        lowered.clone(),
        Box::new(TestHost::new(make_bars(5))),
        Limits::default(),
    );
    assert_eq!(measure.run_on_init().unwrap(), 0);
    let _ = measure.run_on_calculate(0).unwrap();
    let total_steps = measure.steps();
    assert!(total_steps > 5);
    let limits = Limits {
        max_instructions: total_steps - 1,
        ..Limits::default()
    };
    let mut interp = Interpreter::new_owned(lowered, Box::new(TestHost::new(make_bars(5))), limits);
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let error = interp.run_on_calculate(0).unwrap_err();
    assert_eq!(error.code.id(), "MQL4008");
}

#[test]
fn prepended_history_resets_the_child_prev_calculated() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int handle = INVALID_HANDLE;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    handle = iCustom(_Symbol, _Period, "History");
    return handle == INVALID_HANDLE ? INIT_FAILED : INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double values[];
    int copied = CopyBuffer(handle, 0, 0, 1, values);
    Out[rates_total - 1] = copied == 1 ? values[0] : -1.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new_owned(
        lowered,
        Box::new(TestHost::new(make_bars(4))),
        Limits::default(),
    );
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let first = interp.run_on_calculate(0).unwrap();
    assert_eq!(first.buffers[0].values[3], 0.0);

    assert!(interp.set_host(Box::new(TestHost::new(make_bars(5)))));
    let second = interp.run_on_calculate(first.return_value).unwrap();
    assert_eq!(second.buffers[0].values[4], 1.0);

    let mut prepended = make_bars(6);
    let base = 1_700_000_000;
    for (index, bar) in prepended.iter_mut().enumerate() {
        bar.time = base - 3_600 + index as i64 * 3_600;
    }
    assert!(interp.set_host(Box::new(TestHost::new(prepended))));
    let third = interp.run_on_calculate(second.return_value).unwrap();
    assert_eq!(
        third.buffers[0].values[5], 0.0,
        "prepended history must reset the child's prev_calculated"
    );
}

/// A chart whose window can slide, with a custom indicator and an optional M5 series.
struct WindowHost {
    bars: Vec<Bar>,
    five_minutes: Option<Vec<Bar>>,
    custom: &'static str,
}

impl Host for WindowHost {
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
        match (symbol, period) {
            ("TEST", 16385) => Some(&self.bars),
            ("TEST", 5) => self.five_minutes.as_deref(),
            _ => None,
        }
    }
    fn custom_indicator_source(&self, _name: &str) -> Option<&str> {
        Some(self.custom)
    }
}

fn window(from: usize, count: usize, custom: &'static str) -> Box<WindowHost> {
    Box::new(WindowHost {
        bars: make_bars(from + count).split_off(from),
        five_minutes: None,
        custom,
    })
}

fn on_window(source: &str, limits: Limits, host: Box<WindowHost>) -> Interpreter<'static> {
    let parsed = parse(source, &ParseOptions::default());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let mut interp = Interpreter::new_owned(lower(checked.program), host, limits);
    assert_eq!(interp.run_on_init().expect("OnInit"), 0);
    interp
}

/// Marks the one bar closing at 8 and writes nothing else.
const MARKER: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Mark[];
void OnInit() { SetIndexBuffer(0, Mark, INDICATOR_DATA); }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    for(int i = prev_calculated > 0 ? prev_calculated - 1 : 0; i < rates_total; i++)
        if(close[i] == 8) Mark[i] = close[i];
    return rates_total;
}
"#;

fn marked(values: &[f64]) -> Vec<usize> {
    (0..values.len()).filter(|i| values[*i] != 0.0).collect()
}

#[test]
fn buffer_values_stay_with_their_bars_when_the_history_moves() {
    let mut interp = on_window(MARKER, Limits::default(), window(1, 9, ""));
    let mut previous = 0;
    for (from, at) in [(1, 6), (2, 5), (3, 4), (0, 7)] {
        assert!(interp.set_host(window(from, 9, "")));
        let result = interp.run_on_calculate(previous).expect("OnCalculate");
        previous = result.return_value;
        assert_eq!(marked(&result.buffers[0].values), [at], "from {from}");
    }
}

#[test]
fn a_custom_indicator_that_is_not_ready_says_so() {
    const WAITING: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
void OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); }
int OnCalculate(const int rates_total, const int prev_calculated, const int begin, const double &price[])
{
    return 0;
}
"#;
    const ASK: &str = r#"
#property indicator_chart_window
#property indicator_buffers 2
#property indicator_plots 2
double Calculated[], Copied[];
int saved, other;
void OnInit()
{
    SetIndexBuffer(0, Calculated, INDICATOR_DATA);
    SetIndexBuffer(1, Copied, INDICATOR_DATA);
    saved = iCustom(_Symbol, _Period, "Waiting");
    other = iCustom(_Symbol, PERIOD_H4, "Waiting");
}
int OnCalculate(const int rates_total, const int prev_calculated, const int begin, const double &price[])
{
    double values[];
    Calculated[0] = BarsCalculated(saved);
    Copied[0] = CopyBuffer(saved, 0, 0, 1, values);
    Calculated[1] = BarsCalculated(other);
    Copied[1] = CopyBuffer(other, 0, 0, 1, values);
    return rates_total;
}
"#;
    let mut interp = on_window(ASK, Limits::default(), window(0, 5, WAITING));
    let result = interp.run_on_calculate(0).expect("OnCalculate");
    assert_eq!(result.buffers[0].values[..2], [0.0, -1.0]);
    assert_eq!(result.buffers[1].values[..2], [-1.0, -1.0]);
}

#[test]
fn a_handle_made_before_its_bars_arrive_fills_later() {
    const EARLY: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Latest[];
int minutes;
void OnInit()
{
    SetIndexBuffer(0, Latest, INDICATOR_DATA);
    minutes = iMA(_Symbol, PERIOD_M5, 1, 0, MODE_SMA, PRICE_CLOSE);
}
int OnCalculate(const int rates_total, const int prev_calculated, const int begin, const double &price[])
{
    double values[];
    Latest[rates_total - 1] = CopyBuffer(minutes, 0, 0, 1, values) == 1 ? values[0] : -1;
    return rates_total;
}
"#;
    let mut interp = on_window(EARLY, Limits::default(), window(0, 5, ""));
    let before = interp.run_on_calculate(0).expect("OnCalculate");
    assert_eq!(before.buffers[0].values[4], -1.0);
    let mut host = window(0, 5, "");
    host.five_minutes = Some(make_bars(3));
    assert!(interp.set_host(host));
    let after = interp.run_on_calculate(0).expect("OnCalculate");
    assert_eq!(after.buffers[0].values[4], 3.0);
}

#[test]
fn the_price_history_is_not_the_scripts_memory() {
    let limits = Limits {
        max_memory_bytes: 1024 * 1024,
        ..Limits::default()
    };
    let mut interp = on_window(MARKER, limits, window(0, 10_000, ""));
    assert!(interp.run_on_calculate(0).is_ok());
}

#[test]
fn closed_bar_correction_resets_the_child_prev_calculated() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int handle = INVALID_HANDLE;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    handle = iCustom(_Symbol, _Period, "History");
    return handle == INVALID_HANDLE ? INIT_FAILED : INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double values[];
    int copied = CopyBuffer(handle, 0, 0, 1, values);
    Out[rates_total - 1] = copied == 1 ? values[0] : -1.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new_owned(
        lowered,
        Box::new(TestHost::new(make_bars(5))),
        Limits::default(),
    );
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let first = interp.run_on_calculate(0).unwrap();
    assert_eq!(first.buffers[0].values[4], 0.0);
    let mut corrected = make_bars(5);
    corrected[2].close += 0.5;
    assert!(interp.set_host(Box::new(TestHost::new(corrected))));
    let second = interp.run_on_calculate(first.return_value).unwrap();
    assert_eq!(
        second.buffers[0].values[4], 0.0,
        "a corrected closed bar must reset the child's prev_calculated"
    );
}

#[test]
fn copybuffer_reads_values_shifted_into_the_future() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int handle = iMA(_Symbol, _Period, 2, 1, MODE_SMA, PRICE_CLOSE);
    double future[];
    double history[];
    int n = CopyBuffer(handle, 0, -1, 1, future);
    int m = CopyBuffer(handle, 0, 0, 1, history);
    Out[0] = (double)n;
    Out[1] = n == 1 ? future[0] : -1.0;
    Out[2] = (double)m;
    Out[3] = m == 1 ? history[0] : -1.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = TestHost::new(make_bars(5));
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    let out = &result.buffers[0].values;
    assert_eq!(out[0], 1.0);
    assert_eq!(out[1], 4.5);
    assert_eq!(out[2], 1.0);
    assert_eq!(out[3], 3.5);
}

#[test]
fn rolling_window_keeps_its_retained_cursor_and_buffer_alignment() {
    const ROLLING: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Mark[];
void OnInit() { SetIndexBuffer(0, Mark, INDICATOR_DATA); }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    for(int i = prev_calculated > 0 ? prev_calculated - 1 : 0; i < rates_total; i++)
        if(close[i] == 8) Mark[i] = close[i];
    return prev_calculated;
}
"#;
    let mut interp = on_window(ROLLING, Limits::default(), window(1, 9, ""));
    let first = interp.run_on_calculate(0).expect("first calculate");
    assert_eq!(first.return_value, 0);
    assert_eq!(marked(&first.buffers[0].values), [6]);
    for (from, at) in [(2, 5), (3, 4)] {
        assert!(interp.set_host(window(from, 9, "")));
        let result = interp
            .run_on_calculate(9)
            .unwrap_or_else(|error| panic!("from {from}: {error:?}"));
        assert_eq!(result.return_value, 8, "from {from}");
        assert_eq!(marked(&result.buffers[0].values), [at], "from {from}");
    }
}

#[test]
fn switching_history_revision_availability_resets_once_then_baselines() {
    struct RevisionHost {
        inner: TestHost,
        revision: Option<u64>,
    }
    impl Host for RevisionHost {
        fn now_ms(&self) -> i64 {
            self.inner.now_ms()
        }
        fn symbol(&self) -> &str {
            self.inner.symbol()
        }
        fn period(&self) -> i32 {
            self.inner.period()
        }
        fn digits(&self) -> i32 {
            self.inner.digits()
        }
        fn point(&self) -> f64 {
            self.inner.point()
        }
        fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
            self.inner.bars(symbol, period)
        }
        fn custom_indicator_source(&self, name: &str) -> Option<&str> {
            self.inner.custom_indicator_source(name)
        }
        fn history_revision(&self, _symbol: &str, _period: i32) -> Option<u64> {
            self.revision
        }
    }
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int handle = INVALID_HANDLE;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    handle = iCustom(_Symbol, _Period, "History");
    return handle == INVALID_HANDLE ? INIT_FAILED : INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double values[];
    int copied = CopyBuffer(handle, 0, 0, 1, values);
    Out[rates_total - 1] = copied == 1 ? values[0] : -1.0;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = RevisionHost {
        inner: TestHost::new(make_bars(5)),
        revision: Some(1),
    };
    let mut interp = Interpreter::new_owned(lowered, Box::new(host), Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let first = interp.run_on_calculate(0).unwrap();
    assert_eq!(first.buffers[0].values[4], 0.0);
    assert!(interp.set_host(Box::new(RevisionHost {
        inner: TestHost::new(make_bars(5)),
        revision: Some(1),
    })));
    let second = interp.run_on_calculate(first.return_value).unwrap();
    assert_eq!(second.buffers[0].values[4], 1.0);

    let mut corrected = make_bars(5);
    corrected[2].close += 0.5;
    assert!(interp.set_host(Box::new(RevisionHost {
        inner: TestHost::new(corrected.clone()),
        revision: None,
    })));
    let third = interp.run_on_calculate(second.return_value).unwrap();
    assert_eq!(
        third.buffers[0].values[4], 0.0,
        "dropping the revision must reset once and establish a fallback baseline"
    );

    assert!(interp.set_host(Box::new(RevisionHost {
        inner: TestHost::new(corrected.clone()),
        revision: Some(2),
    })));
    let fourth = interp.run_on_calculate(third.return_value).unwrap();
    assert_eq!(fourth.buffers[0].values[4], 0.0);

    assert!(interp.set_host(Box::new(RevisionHost {
        inner: TestHost::new(corrected),
        revision: Some(2),
    })));
    let fifth = interp.run_on_calculate(fourth.return_value).unwrap();
    assert_eq!(fifth.buffers[0].values[4], 1.0);
}

#[test]
fn an_average_of_a_custom_indicator_that_is_not_ready_yet_is_kept() {
    const LATE: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
void OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); }
int OnCalculate(const int rates_total, const int prev_calculated, const int begin, const double &price[])
{
    if(rates_total < 6) return 0;
    for(int i = 0; i < rates_total; i++) Out[i] = price[i];
    return rates_total;
}
"#;
    const ASK: &str = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Latest[];
int saved, average;
void OnInit()
{
    SetIndexBuffer(0, Latest, INDICATOR_DATA);
    saved = iCustom(_Symbol, _Period, "Late");
    average = iMA(_Symbol, _Period, 2, 0, MODE_SMA, saved);
}
int OnCalculate(const int rates_total, const int prev_calculated, const int begin, const double &price[])
{
    double values[];
    Latest[rates_total - 1] = CopyBuffer(average, 0, 0, 1, values) == 1 ? values[0] : -1;
    return rates_total;
}
"#;
    let mut interp = on_window(ASK, Limits::default(), window(0, 5, LATE));
    let early = interp.run_on_calculate(0).expect("OnCalculate");
    assert_eq!(early.buffers[0].values[4], -1.0);
    assert!(interp.set_host(window(0, 6, LATE)));
    let ready = interp.run_on_calculate(5).expect("OnCalculate");
    assert_eq!(ready.buffers[0].values[5], 5.5);
}

#[test]
fn bars_a_shifted_input_cannot_reach_are_not_averaged_as_zero_prices() {
    const ASK: &str = r#"
#property indicator_chart_window
#property indicator_buffers 3
#property indicator_plots 3
double A[], B[], C[];
void OnInit()
{
    SetIndexBuffer(0, A, INDICATOR_DATA);
    SetIndexBuffer(1, B, INDICATOR_DATA);
    SetIndexBuffer(2, C, INDICATOR_DATA);
}
int OnCalculate(const int rates_total, const int prev_calculated, const int begin, const double &price[])
{
    int shifted = iMA(_Symbol, _Period, 1, -1, MODE_SMA, PRICE_CLOSE);
    int average = iMA(_Symbol, _Period, 2, 0, MODE_SMA, shifted);
    double values[];
    CopyBuffer(average, 0, 0, 3, values);
    A[0] = values[0];
    B[0] = values[1];
    C[0] = values[2];
    return rates_total;
}
"#;
    let mut interp = on_window(ASK, Limits::default(), window(0, 5, ""));
    let result = interp.run_on_calculate(0).expect("OnCalculate");
    let last: Vec<f64> = result.buffers.iter().map(|b| b.values[0]).collect();
    assert_eq!(last, [3.5, 4.5, 0.0]);
}
