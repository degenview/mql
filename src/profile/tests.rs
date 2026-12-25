use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{Completeness, ProfileConfig, ProfileSession};
use crate::ParseOptions;
use crate::runtime::host::{Bar, Host};

struct TestHost {
    bars: Vec<Bar>,
}

impl Host for TestHost {
    fn now_ms(&self) -> i64 {
        1_700_000_000_000
    }
    fn symbol(&self) -> &str {
        "TEST"
    }
    fn period(&self) -> i32 {
        16385
    }
    fn digits(&self) -> i32 {
        2
    }
    fn point(&self) -> f64 {
        0.01
    }
    fn bars(&self, _symbol: &str, _period: i32) -> Option<&[Bar]> {
        Some(&self.bars)
    }
}

const SOURCE: &str = r#"#property indicator_chart_window
#property indicator_buffers 1
double Out[];
int square(int x)
{
    return x * x;
}
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int total = 0;
    for (int i = 0; i < 20; i++)
    {
        total += square(i);
    }
    Out[0] = total;
    return rates_total;
}
"#;

fn bars(count: usize) -> Vec<Bar> {
    (0..count)
        .map(|index| Bar {
            time: 1_700_000_000 + index as i64 * 3600,
            open: 100.0,
            high: 101.0,
            low: 99.0,
            close: 100.0 + index as f64,
            tick_volume: 10,
            real_volume: 0,
            spread: 1,
        })
        .collect()
}

#[test]
fn a_profile_measures_lines_functions_and_loops() {
    let host = TestHost { bars: bars(40) };
    let mut config = ProfileConfig::compile(SOURCE, &ParseOptions::default(), Box::new(host), 40)
        .expect("compiles");
    config.clock = super::monotonic();
    let mut session = ProfileSession::start(config, Arc::new(|| {})).expect("starts");
    let deadline = Instant::now() + Duration::from_secs(10);
    let outcome = loop {
        if let Some(outcome) = session.poll() {
            break outcome;
        }
        assert!(Instant::now() < deadline, "profile timed out");
        std::thread::sleep(Duration::from_millis(5));
    };
    let report = outcome.result.expect("report");
    assert_eq!(report.completeness, Completeness::Complete);
    assert_eq!(report.summary.bars, 40);
    assert!(report.summary.total_ns > 0);
    let lines = report.lines();
    let loop_line = lines
        .iter()
        .find(|line| line.line == 13)
        .expect("loop line");
    assert!(loop_line.executions >= 1);
    let body_line = lines
        .iter()
        .find(|line| line.line == 18)
        .expect("body line");
    assert_eq!(body_line.executions, 20);
    let inner = lines
        .iter()
        .find(|line| line.line == 6)
        .expect("function body");
    assert!(inner.executions >= 20, "{inner:?}");
    assert!(report.hottest_lines(10).len() >= 3);
    assert!(report.hottest_function().is_some());
}

#[test]
fn a_script_that_fails_after_its_loop_is_a_partial_failed_profile() {
    let source = r#"#property indicator_chart_window
#property indicator_buffers 1
double Out[];
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int total = 0;
    for (int i = 0; i < 20; i++)
        total += i;
    int zero = rates_total - rates_total;
    int boom = total / zero;
    Out[0] = boom;
    return rates_total;
}
"#;
    let host = TestHost { bars: bars(40) };
    let config = ProfileConfig::compile(source, &ParseOptions::default(), Box::new(host), 40)
        .expect("compiles");
    let mut session = ProfileSession::start(config, Arc::new(|| {})).expect("starts");
    let deadline = Instant::now() + Duration::from_secs(10);
    let outcome = loop {
        if let Some(outcome) = session.poll() {
            break outcome;
        }
        assert!(Instant::now() < deadline, "profile timed out");
        std::thread::sleep(Duration::from_millis(5));
    };
    let report = outcome.result.expect("partial report");
    assert!(matches!(
        report.completeness,
        super::Completeness::Partial(super::Interruption::Failed(_))
    ));
    assert!(report.lines().iter().any(|line| line.line == 13));
}

#[test]
fn input_overrides_reach_the_profile_run() {
    let source = r#"#property indicator_chart_window
#property indicator_buffers 1
double Out[];
input int Divisor = 1;
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int zero = rates_total - rates_total;
    if (Divisor == 0)
        Out[0] = zero / zero;
    else
        Out[0] = rates_total / Divisor;
    return rates_total;
}
"#;
    let host = TestHost { bars: bars(10) };
    let mut config = ProfileConfig::compile(source, &ParseOptions::default(), Box::new(host), 10)
        .expect("compiles");
    config.inputs = vec![("Divisor".to_owned(), crate::debug::DebugInput::Int(0))];
    let mut session = ProfileSession::start(config, Arc::new(|| {})).expect("starts");
    let deadline = Instant::now() + Duration::from_secs(10);
    let outcome = loop {
        if let Some(outcome) = session.poll() {
            break outcome;
        }
        assert!(Instant::now() < deadline, "profile timed out");
        std::thread::sleep(Duration::from_millis(5));
    };
    let report = outcome.result.expect("report");
    assert!(
        matches!(
            report.completeness,
            super::Completeness::Partial(super::Interruption::Failed(_))
        ),
        "{:?}",
        report.completeness
    );
}
