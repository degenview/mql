//! Stage 7 hardening: bounds, memory/instruction limits and deterministic stress cases.

use std::fs;
use std::path::Path;

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

struct StressHost {
    bars: Vec<Bar>,
}

impl Host for StressHost {
    fn now_ms(&self) -> i64 {
        1_798_000_000_000
    }
    fn symbol(&self) -> &str {
        "EURUSD"
    }
    fn period(&self) -> i32 {
        16385
    }
    fn digits(&self) -> i32 {
        5
    }
    fn point(&self) -> f64 {
        0.00001
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        if symbol == "EURUSD" && period == 16385 {
            Some(&self.bars)
        } else {
            None
        }
    }
}

fn run(source: &str, function: &str, limits: Limits) -> Result<Value, String> {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = StressHost { bars: Vec::new() };
    let mut interp = Interpreter::new(lowered, &host, limits);
    interp
        .run(function, Vec::new())
        .map_err(|error| error.code.id().to_owned())
}

#[test]
fn out_of_bounds_array_is_named_error() {
    let source = "int Bad() { int values[2] = {1, 2}; return values[2]; }";
    assert_eq!(
        run(source, "Bad", Limits::default()),
        Err("MQL4002".to_owned())
    );
}

#[test]
fn small_memory_limit_refuses_large_array_and_strings() {
    let source = r#"
int Grow()
{
    int values[];
    int r = ArrayResize(values, 1000000);
    if(r != -1 || GetLastError() != 4004)
        return -1;
    return ArraySize(values);
}
bool BigString()
{
    string s = "abc";
    return StringFill(s, 'x');
}
"#;
    let limits = Limits::SMALL;
    assert_eq!(run(source, "Grow", limits.clone()), Ok(Value::Int(0)));
    // `StringFill` keeps the existing length, so use `StringInit` for allocation growth.
    let source = "bool BigString() { string s = \"abc\"; return StringInit(s, 2000000, 'x'); }";
    assert_eq!(run(source, "BigString", limits), Ok(Value::Bool(false)));
}

#[test]
fn instruction_limit_stops_long_loop_cleanly() {
    let source = "int Spin() { int i = 0; while(i < 1000000) i++; return i; }";
    let limits = Limits {
        max_instructions: 2_000,
        ..Limits::default()
    };
    assert_eq!(run(source, "Spin", limits), Err("MQL4008".to_owned()));
}

#[test]
fn indicator_average_is_deterministic_and_bounded_on_large_history() {
    let source = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/valid/indicator_average.mq5"),
    )
    .unwrap();
    let parsed = parse(&source, &ParseOptions::default());
    let checked = parsed.check();
    assert!(checked.is_ok());
    let lowered = lower(checked.program);
    let bars: Vec<Bar> = (0..500)
        .map(|i| {
            let price = 1.0 + i as f64 * 0.0001;
            Bar {
                time: 1_700_000_000 + i as i64 * 3600,
                open: price,
                high: price + 0.0002,
                low: price - 0.0002,
                close: price + 0.0001,
                tick_volume: 100,
                real_volume: 0,
                spread: 1,
            }
        })
        .collect();
    let host = StressHost { bars };
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    assert_eq!(result.return_value, 500);
    let last = result.buffers[0].values[499];
    assert!(last.is_finite());
    let second = interp.run_on_calculate(500).unwrap();
    assert_eq!(second.return_value, 500);
    assert_eq!(second.buffers[0].values[499], last);
}

#[test]
fn memory_limit_applies_to_the_whole_instance() {
    let source = r#"
int TwoArrays()
{
    double first[];
    double second[];
    if(ArrayResize(first, 20000) != 20000)
        return -1;
    int second_result = ArrayResize(second, 20000);
    if(second_result != -1)
        return 99;
    return GetLastError();
}
int TwoStrings()
{
    string first = "";
    string second = "";
    if(!StringInit(first, 600000, 'x'))
        return -1;
    if(StringInit(second, 600000, 'x'))
        return 99;
    return GetLastError();
}
"#;
    let limits = Limits {
        max_memory_bytes: 1 << 20,
        ..Limits::default()
    };
    assert_eq!(
        run(source, "TwoArrays", limits.clone()),
        Ok(Value::Int(4004))
    );
    assert_eq!(run(source, "TwoStrings", limits), Ok(Value::Int(4004)));
}

#[test]
fn instruction_budget_is_per_on_calculate_call() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    int sum = 0;
    sum += rates_total;
    Out[0] = (double)sum;
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = StressHost {
        bars: vec![Bar {
            time: 1_700_000_000,
            open: 1.0,
            high: 1.0,
            low: 1.0,
            close: 1.0,
            tick_volume: 1,
            real_volume: 0,
            spread: 1,
        }],
    };
    let limits = Limits {
        max_instructions: 120,
        ..Limits::default()
    };
    let mut interp = Interpreter::new(lowered, &host, limits);
    assert_eq!(interp.run_on_init().unwrap(), 0);
    for _ in 0..20 {
        let result = interp.run_on_calculate(0).unwrap();
        assert_eq!(result.return_value, 1);
        assert_eq!(result.buffers[0].values[0], 1.0);
    }
}

#[test]
fn deadline_stops_a_long_running_script() {
    use std::cell::Cell;
    struct DeadlineHost {
        calls: Cell<i64>,
    }
    impl Host for DeadlineHost {
        fn now_ms(&self) -> i64 {
            0
        }
        fn tick_ms(&self) -> i64 {
            let next = self.calls.get() + 1;
            self.calls.set(next);
            next
        }
    }
    let source = "int Spin() { int i = 0; while(i >= 0) i++; return i; }";
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(checked.is_ok());
    let lowered = lower(checked.program);
    let host = DeadlineHost {
        calls: Cell::new(0),
    };
    let limits = Limits {
        deadline_seconds: 0.005,
        max_instructions: 10_000_000,
        ..Limits::default()
    };
    let mut interp = Interpreter::new(lowered, &host, limits);
    let error = interp.run("Spin", Vec::new()).unwrap_err();
    assert_eq!(error.code.id(), "MQL4008");
}

#[test]
fn array_loop_is_linear_enough_for_large_histories() {
    let source = r#"
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Out[];
int OnInit() { SetIndexBuffer(0, Out, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
    double work[];
    ArrayResize(work, rates_total);
    for(int i = 0; i < rates_total; i++)
        work[i] = close[i] * 2.0;
    for(int i = 0; i < rates_total; i++)
        Out[i] = work[i];
    return rates_total;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    assert!(parsed.diagnostics.is_empty());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let bars: Vec<Bar> = (0..16000)
        .map(|i| Bar {
            time: 1_700_000_000 + i * 3600,
            open: 1.0,
            high: 1.0,
            low: 1.0,
            close: i as f64,
            tick_volume: 1,
            real_volume: 0,
            spread: 1,
        })
        .collect();
    let host = StressHost { bars };
    let mut interp = Interpreter::new(lowered, &host, Limits::default());
    assert_eq!(interp.run_on_init().unwrap(), 0);
    let result = interp.run_on_calculate(0).unwrap();
    assert_eq!(result.buffers[0].values[15999], 31998.0);
}

#[test]
fn queued_output_is_bounded_by_the_memory_limit() {
    let source = r#"
int Spam()
{
    for(int i = 0; i < 100; i++)
        Print("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    return 0;
}
"#;
    let limits = Limits {
        max_memory_bytes: 2_048,
        ..Limits::default()
    };
    assert_eq!(run(source, "Spam", limits), Err("MQL4008".to_owned()));
}

#[test]
fn pointers_cost_nothing_and_objects_are_given_back() {
    let source = r#"
class Node
{
public:
    Node *next;
    Node *previous;
    double values[];
};
Node *shared;
int Cycle()
{
    Node *a = new Node, *b = new Node;
    a.next = b;
    b.previous = a;
    a.previous = a;
    delete a;
    delete b;
    return 0;
}
int Deleted()
{
    Node *p = new Node;
    ArrayResize(p.values, 1000);
    Node *q = p;
    delete p;
    return 0;
}
int Shrunk()
{
    if(shared == NULL) shared = new Node;
    ArrayResize(shared.values, 2000);
    Node *p = shared;
    ArrayResize(shared.values, 0);
    return 0;
}
int Shared()
{
    Node *manager = new Node;
    ArrayResize(manager.values, 2000);
    Node *all[200];
    for(int i = 0; i < 200; i++) all[i] = manager;
    delete manager;
    return 0;
}
int Dropped()
{
    Node local;
    ArrayResize(local.values, 2000);
    return 0;
}
"#;
    let parsed = parse(source, &ParseOptions::default());
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let host = StressHost { bars: Vec::new() };
    let limits = Limits {
        max_memory_bytes: 1024 * 1024,
        ..Limits::default()
    };
    let mut interp = Interpreter::new(lower(checked.program), &host, limits);
    for function in ["Cycle", "Deleted", "Shrunk", "Shared", "Dropped"] {
        for call in 0..300 {
            let result = interp.run(function, Vec::new());
            assert!(result.is_ok(), "{function} call {call}: {result:?}");
        }
    }
}

#[test]
fn printformat_stops_before_allocating_over_the_output_allowance() {
    let source = r#"
int Huge()
{
    PrintFormat("%1000000000d", 1);
    return 0;
}
"#;
    let limits = Limits {
        max_memory_bytes: 2_048,
        ..Limits::default()
    };
    assert_eq!(run(source, "Huge", limits), Err("MQL4008".to_owned()));
}

#[test]
fn a_huge_format_precision_is_an_error_not_a_panic() {
    for kind in ["f", "e", "g", "E"] {
        let source = format!("int Run() {{ PrintFormat(\"%.70000{kind}\", 1.5); return 1; }}");
        assert_eq!(
            run(&source, "Run", Limits::default()),
            Err("MQL4008".to_owned()),
            "{kind}"
        );
    }
}

#[test]
fn integer_literals_wider_than_int_keep_their_value() {
    let source = r#"
long Negative() { long a = -1234567890123; return a; }
long Sum() { return 3000000000 + 3000000000; }
"#;
    let limits = Limits::default();
    assert_eq!(
        run(source, "Negative", limits.clone()),
        Ok(Value::Int(-1_234_567_890_123))
    );
    assert_eq!(run(source, "Sum", limits), Ok(Value::Int(6_000_000_000)));
}

#[test]
fn a_string_reached_through_a_returned_pointer_can_be_trimmed() {
    let source = r#"
class C { public: string s; };
C *object;
C *Get() { return object; }
string Run() { object = new C; object.s = "  a"; Get().s.TrimLeft(); return object.s; }
"#;
    assert_eq!(
        run(source, "Run", Limits::default()),
        Ok(Value::String("a".to_owned()))
    );
}

#[test]
fn absurd_date_parts_do_not_panic() {
    let source = r#"
int Run()
{
    StringToTime("9999999999999999.1.1");
    StringToTime("999999999999999999:00");
    StringToTime("2026.1.9223372036854775807");
    StringToTime("2026.9223372036854775807.1 9:9223372036854775807:9223372036854775807");
    return 1;
}
"#;
    assert_eq!(run(source, "Run", Limits::default()), Ok(Value::Int(1)));
}

#[test]
fn day_of_year_counts_from_zero() {
    let source = r#"
int Run()
{
    MqlDateTime parts;
    TimeToStruct(D'2026.12.27', parts);
    return parts.day_of_year;
}
"#;
    assert_eq!(run(source, "Run", Limits::default()), Ok(Value::Int(360)));
}

#[test]
fn time_functions_only_fill_a_date_struct() {
    for name in ["TimeCurrent", "TimeLocal", "TimeGMT", "TimeTradeServer"] {
        let source = format!("void Run() {{ int x = 5; {name}(x); }}");
        let checked = parse(&source, &ParseOptions::default()).check();
        assert!(!checked.is_ok(), "{name}");
    }
}
