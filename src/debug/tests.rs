use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::runtime::host::{Bar, Host};
use crate::{ParseOptions, lower, parse};

struct TestHost {
    bars: Vec<Bar>,
}

impl TestHost {
    fn new(count: usize) -> Self {
        Self {
            bars: (0..count)
                .map(|index| Bar {
                    time: 1_700_000_000 + index as i64 * 3600,
                    open: 100.0 + index as f64,
                    high: 101.0 + index as f64,
                    low: 99.0 + index as f64,
                    close: 100.5 + index as f64,
                    tick_volume: 10,
                    real_volume: 0,
                    spread: 1,
                })
                .collect(),
        }
    }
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
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int total = 0;
    for (int i = 0; i < rates_total; i++)
    {
        total += (int)close[i];
    }
    Print("done ", total);
    return rates_total;
}
"#;

fn start(
    source: &str,
    breakpoints: Vec<BreakpointSpec>,
    watches: Vec<String>,
    entry: bool,
) -> DebugSession {
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let checked = parsed.check();
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut config = DebugConfig::new(
        source,
        lowered,
        parsed.source_map,
        Box::new(TestHost::new(40)),
    );
    config.breakpoints = breakpoints;
    config.watches = watches;
    config.stop_on_entry = entry;
    DebugSession::start(config, Arc::new(|| {})).expect("session starts")
}

fn until_paused(session: &mut DebugSession) -> PausedSnapshot {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let events = session.poll();
        for event in events {
            if let DebugEvent::Paused(snapshot) = event {
                return *snapshot;
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "timed out: {:?}",
            session.state()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn stops_on_a_breakpoint_and_shows_values() {
    let mut spec = BreakpointSpec::line(1, 14);
    spec.condition = Some("i == 3".to_owned());
    let mut session = start(
        SOURCE,
        vec![spec],
        vec!["i + total".to_owned(), "Out".to_owned()],
        false,
    );
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.location.map(|l| l.line), Some(14));
    assert_eq!(snapshot.frame, 0);
    assert_eq!(snapshot.stack.len(), 1);
    assert_eq!(snapshot.stack[0].label, "OnCalculate()");
    let i = snapshot
        .variables
        .iter()
        .flat_map(|g| &g.variables)
        .find(|v| v.name == "i")
        .expect("i");
    assert_eq!(i.value, "3");
    let watch = snapshot
        .watches
        .iter()
        .find(|w| w.text == "i + total")
        .expect("watch");
    match &watch.result {
        Watched::Value(v) => assert_eq!(v.value, "306", "{v:?}"),
        other => panic!("{other:?}"),
    }
    let out = snapshot
        .watches
        .iter()
        .find(|w| w.text == "Out")
        .expect("Out watch");
    match &out.result {
        Watched::Value(v) => {
            assert!(v.expand.is_some());
            assert_eq!(v.value, "size 40");
        }
        other => panic!("{other:?}"),
    }
    // Resume to the end.
    session.command(DebugCommand::Continue).expect("continue");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut outcome = None;
    while std::time::Instant::now() < deadline && outcome.is_none() {
        for event in session.poll() {
            match event {
                DebugEvent::Paused(_) => panic!("stopped again"),
                DebugEvent::Finished { outcome: o, .. } => outcome = Some(o),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(outcome, Some(Outcome::Completed));
}

#[test]
fn an_unconditional_breakpoint_steps_through_the_loop() {
    let mut session = start(SOURCE, vec![BreakpointSpec::line(2, 14)], Vec::new(), false);
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.hits, vec![(2, 1)]);
    let total_value = |s: &PausedSnapshot| {
        s.variables
            .iter()
            .flat_map(|g| &g.variables)
            .find(|v| v.name == "total")
            .map(|v| v.value.clone())
            .unwrap_or_default()
    };
    assert_eq!(total_value(&snapshot), "0");
    session.command(DebugCommand::Continue).unwrap();
    // Allow the thread to stop again.
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.hits, vec![(2, 2)]);
    assert_eq!(total_value(&snapshot), "100");
}

#[test]
fn entry_stepping_walks_statements_and_calls() {
    let source = r#"#property indicator_chart_window
#property indicator_buffers 1
double Out[];
int twice(int value)
{
    int result = value * 2;
    return result;
}
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    int answer = twice(3);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    Out[0] = 1.0;
    return rates_total;
}
"#;
    let mut session = start(source, Vec::new(), Vec::new(), true);
    // First statement is inside OnInit (SetIndexBuffer call line 11).
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.reason, StopReason::Step);
    assert_eq!(snapshot.stop.location.map(|l| l.line), Some(11));
    // Step over keeps moving through OnInit; step into enters twice.
    session.command(DebugCommand::StepOver).unwrap();
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.location.map(|l| l.line), Some(12));
    session.command(DebugCommand::StepInto).unwrap();
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.location.map(|l| l.line), Some(6));
    assert_eq!(snapshot.stack.len(), 2);
    assert_eq!(snapshot.stack[0].label, "twice()");
    assert_eq!(snapshot.stack[1].label, "OnInit()");
    session.command(DebugCommand::StepOut).unwrap();
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.location.map(|l| l.line), Some(13));
    assert_eq!(snapshot.stack.len(), 1);
}

#[test]
fn a_logpoint_writes_and_does_not_stop() {
    let mut source_spec = BreakpointSpec::line(3, 14);
    source_spec.log_message = Some("i={i} close={close[i]}".to_owned());
    let mut session = start(SOURCE, vec![source_spec], Vec::new(), false);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut logs = Vec::new();
    let mut finished = false;
    while std::time::Instant::now() < deadline && !finished {
        for event in session.poll() {
            match event {
                DebugEvent::Logs(batch) => logs.extend(batch),
                DebugEvent::Paused(_) => panic!("logpoint stopped"),
                DebugEvent::Finished { .. } => finished = true,
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(finished);
    let messages: Vec<String> = logs.iter().map(|log| log.message.clone()).collect();
    assert!(
        messages.iter().any(|m| m.contains("i=0 close=")),
        "{messages:?}"
    );
    assert!(
        messages.iter().any(|m| m.starts_with("i=39")),
        "{messages:?}"
    );
}

#[test]
fn the_first_user_struct_and_builtin_structs_keep_their_field_names() {
    let source = r#"#property indicator_chart_window
#property indicator_buffers 1
double Out[];
struct Pair
{
    int left;
    double right;
};
int OnInit()
{
    SetIndexBuffer(0, Out, INDICATOR_DATA);
    return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    Pair pair;
    pair.left = 7;
    pair.right = 2.5;
    MqlDateTime dt;
    TimeCurrent(dt);
    Out[0] = (double)pair.left;
    return rates_total;
}
"#;
    let line = source
        .lines()
        .position(|line| line.trim() == "Out[0] = (double)pair.left;")
        .expect("the breakpoint line")
        + 1;
    let mut session = start(
        source,
        vec![BreakpointSpec::line(1, line)],
        Vec::new(),
        false,
    );
    let snapshot = until_paused(&mut session);
    let variable = |name: &str| {
        snapshot
            .variables
            .iter()
            .flat_map(|group| &group.variables)
            .find(|variable| variable.name == name)
            .unwrap_or_else(|| panic!("{name} is visible"))
    };
    let pair = variable("pair");
    assert_eq!(pair.value, "{ left: 7, right: 2.5 }");
    assert_eq!(pair.type_name, "Pair");
    let reference = pair.expand.clone().expect("Pair expands");
    let token = session
        .request_expand(reference, 0, 10)
        .expect("expand request");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut page = None;
    while std::time::Instant::now() < deadline && page.is_none() {
        for event in session.poll() {
            if let DebugEvent::Expanded { token: got, result } = event
                && got == token
            {
                page = Some(result.expect("expanded page"));
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let page = page.expect("the expansion arrives");
    let names: Vec<&str> = page.items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["left", "right"]);
    assert_eq!(page.items[0].value, "7");
    assert_eq!(page.items[1].value, "2.5");

    let dt = variable("dt");
    assert_eq!(dt.type_name, "MqlDateTime");
    assert!(dt.value.contains("year:"), "{}", dt.value);

    let evaluate = |session: &mut DebugSession, text: &str| {
        let token = session
            .request_evaluate(0, text.to_owned())
            .expect("evaluate request");
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut result = None;
        while std::time::Instant::now() < deadline && result.is_none() {
            for event in session.poll() {
                if let DebugEvent::Evaluated {
                    token: got,
                    result: value,
                } = event
                    && got == token
                {
                    result = Some(value);
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        result.expect("the evaluation arrives")
    };
    let Watched::Value(field) = evaluate(&mut session, "pair.right") else {
        panic!("pair.right evaluates");
    };
    assert_eq!(field.value, "2.5");
    assert_eq!(field.type_name, "double");
    let Watched::Value(sum) = evaluate(&mut session, "(int)pair.left + (int)pair.right") else {
        panic!("the struct arithmetic evaluates");
    };
    assert_eq!(sum.value, "9");
    let Watched::Value(year) = evaluate(&mut session, "dt.year") else {
        panic!("the built-in struct field evaluates");
    };
    assert_eq!(year.value, "2023");
}

#[test]
fn a_runtime_error_stops_at_the_failing_statement_and_cannot_continue() {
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
    int zero = rates_total - rates_total;
    int boom = 10 / zero;
    Out[0] = boom;
    return rates_total;
}
"#;
    let mut session = start(source, Vec::new(), Vec::new(), false);
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.location.map(|l| l.line), Some(12));
    assert!(matches!(snapshot.stop.reason, StopReason::Exception(_)));
    assert!(session.paused_on_error());
    assert!(!session.allows(DebugCommand::Continue));
    assert!(!session.allows(DebugCommand::StepInto));
    // Stop ends the run.
    session.command(DebugCommand::Stop).expect("stop");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut finished = false;
    while std::time::Instant::now() < deadline && !finished {
        for event in session.poll() {
            if matches!(event, DebugEvent::Finished { .. }) {
                finished = true;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(finished);
}

#[test]
fn pause_stops_a_running_script_and_expansion_lists_an_array() {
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
    for (int i = 0; i < 5000000; i++)
    {
        total += i;
        Out[0] = total;
    }
    return rates_total;
}
"#;
    let mut session = start(source, Vec::new(), Vec::new(), false);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline && session.state() != DebugState::Running {
        let _ = session.poll();
        std::thread::sleep(Duration::from_millis(2));
    }
    session.command(DebugCommand::Pause).expect("pause");
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.reason, StopReason::Pause);
    // Expand the buffer through a watch result.
    let class = session
        .request_evaluate(0, "Out".to_owned())
        .expect("evaluate request");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut reference = None;
    while std::time::Instant::now() < deadline && reference.is_none() {
        for event in session.poll() {
            if let DebugEvent::Evaluated { token, result } = event {
                assert_eq!(token, class);
                if let Watched::Value(variable) = result {
                    reference = variable.expand;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let reference = reference.expect("Out is expandable");
    let token = session
        .request_expand(reference, 0, 10)
        .expect("expand request");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut page = None;
    while std::time::Instant::now() < deadline && page.is_none() {
        for event in session.poll() {
            if let DebugEvent::Expanded { token: got, result } = event
                && got == token
            {
                page = Some(result.expect("expanded page"));
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let page = page.expect("page");
    assert_eq!(page.total, 40);
    assert_eq!(page.start, 0);
    assert_eq!(page.items.len(), 10);
    assert_eq!(page.items[0].name, "[0]");
    session.command(DebugCommand::Stop).expect("stop");
}

#[test]
fn a_breakpoint_condition_error_stops_with_a_notice() {
    let mut spec = BreakpointSpec::line(1, 14);
    spec.condition = Some("missing + 1".to_owned());
    let mut session = start(SOURCE, vec![spec], Vec::new(), false);
    let snapshot = until_paused(&mut session);
    assert_eq!(snapshot.stop.location.map(|l| l.line), Some(14));
    assert!(
        snapshot
            .stop
            .notice
            .as_deref()
            .is_some_and(|note| note.contains("could not be evaluated"))
    );
}

#[test]
fn watch_and_condition_reject_effects() {
    assert!(super::parse_expression("i + total").is_ok());
    assert!(super::parse_expression("ArrayResize(Out, 10)").is_err());
    assert!(super::parse_expression("x = 1").is_err());
    assert!(super::parse_expression("Print(i)").is_err());
}
