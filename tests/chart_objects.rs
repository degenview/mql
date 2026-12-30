//! Stage 5 chart-object and chart-property neutral state tests.

use std::collections::BTreeMap;

use degenview_mql::Diagnostic;
use degenview_mql::runtime::{Bar, ChartMetrics, ChartObject, Host, RuntimeOutput};
use degenview_mql::{Interpreter, Limits, ParseOptions, Value, lower, parse};

static CHART_BARS: [Bar; 3] = [
    Bar {
        time: 1000,
        open: 0.0,
        high: 0.0,
        low: 0.0,
        close: 0.0,
        tick_volume: 0,
        real_volume: 0,
        spread: 0,
    },
    Bar {
        time: 2000,
        open: 0.0,
        high: 0.0,
        low: 0.0,
        close: 0.0,
        tick_volume: 0,
        real_volume: 0,
        spread: 0,
    },
    Bar {
        time: 3000,
        open: 0.0,
        high: 0.0,
        low: 0.0,
        close: 0.0,
        tick_volume: 0,
        real_volume: 0,
        spread: 0,
    },
];

struct ChartHost;

impl Host for ChartHost {
    fn now_ms(&self) -> i64 {
        1_798_000_000_000
    }
    fn chart_id(&self) -> i64 {
        123
    }
    fn symbol(&self) -> &str {
        "EURUSD"
    }
    fn period(&self) -> i32 {
        16385
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        if symbol == "EURUSD" && (period == 16385 || period == 0) {
            Some(&CHART_BARS)
        } else {
            None
        }
    }
}

struct MeasuredChartHost {
    program_name: &'static str,
}

impl Host for MeasuredChartHost {
    fn now_ms(&self) -> i64 {
        1_798_000_000_000
    }
    fn chart_id(&self) -> i64 {
        123
    }
    fn symbol(&self) -> &str {
        "EURUSD"
    }
    fn period(&self) -> i32 {
        16385
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        if symbol == "EURUSD" && (period == 16385 || period == 0) {
            Some(&CHART_BARS)
        } else {
            None
        }
    }
    fn chart_metrics(&self) -> ChartMetrics {
        ChartMetrics {
            windows_total: 1,
            visible_bars: 52,
            first_visible_bar: 51,
            width_in_bars: 53,
            width_in_pixels: 846,
            height_in_pixels: 499,
            window_y_distance: 0,
            window_handle: 5_114_074,
            price_min: 1.0593,
            price_max: 1.0694,
            shift_size: 20.66115702,
            program_name: self.program_name.to_owned(),
        }
    }
}

fn run_with_host<H: Host>(
    source: &str,
    function: &str,
    host: &H,
) -> (
    Value,
    Vec<RuntimeOutput>,
    Vec<ChartObject>,
    degenview_mql::runtime::ChartState,
) {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interp = Interpreter::new(lowered, host, Limits::default());
    let value = interp
        .run(function, vec![])
        .unwrap_or_else(|error| panic!("{}: {}", error.code.id(), error.message));
    let outputs = interp.take_outputs();
    let objects = interp.chart_objects().to_vec();
    let state = interp.chart_state().clone();
    (value, outputs, objects, state)
}

fn run(
    source: &str,
    function: &str,
) -> (
    Value,
    Vec<RuntimeOutput>,
    Vec<ChartObject>,
    degenview_mql::runtime::ChartState,
) {
    run_with_host(source, function, &ChartHost)
}

#[test]
fn object_lifecycle_properties_and_chart_functions() {
    let source = r#"
int Objects()
{
    long chart = ChartID();
    bool ok1 = ObjectCreate(chart, "Trend", OBJ_TREND, 0, 1000, 1.2, 2000, 1.3);
    bool okdup = ObjectCreate(chart, "Trend", OBJ_TREND, 0, 1000, 1.2, 2000, 1.3);
    bool ok2 = ObjectCreate("HLine", OBJ_HLINE, 0, 0, 1.5);
    ObjectSetInteger(chart, "Trend", OBJPROP_COLOR, 255);
    ObjectSetInteger(chart, "Trend", OBJPROP_WIDTH, 2);
    ObjectSetDouble(chart, "Trend", OBJPROP_PRICE, 0, 1.25);
    ObjectSetString(chart, "Trend", OBJPROP_TEXT, "hello");
    int col = (int)ObjectGetInteger(chart, "Trend", OBJPROP_COLOR);
    int width = (int)ObjectGetInteger(chart, "Trend", OBJPROP_WIDTH);
    double price = ObjectGetDouble(chart, "Trend", OBJPROP_PRICE, 0);
    string text = ObjectGetString(chart, "Trend", OBJPROP_TEXT);
    int found = ObjectFind(chart, "Trend");
    int total = ObjectsTotal(chart, -1);
    string first = ObjectName(chart, 0);
    bool moved = ObjectMove(chart, "Trend", 1, 3000, 1.7);
    datetime tmid = ObjectGetTimeByValue(chart, "Trend", 1.45);
    double vmid = ObjectGetValueByTime(chart, "Trend", 2000);
    ChartSetInteger(chart, CHART_SHOW, 1);
    ChartSetDouble(chart, CHART_POINTS_PER_BAR, 4.0);
    ChartSetString(chart, CHART_COMMENT, "cfg");
    int ci = (int)ChartGetInteger(chart, CHART_SHOW);
    double cd = ChartGetDouble(chart, CHART_POINTS_PER_BAR);
    string cs = ChartGetString(chart, CHART_COMMENT);
    ChartRedraw(chart);
    int deleted = 0;
    if(ObjectDelete(chart, "HLine")) deleted = 1;
    int total2 = ObjectsTotal(chart, -1);
    int removed = ObjectsDeleteAll(chart, "T");
    int total3 = ObjectsTotal(chart, -1);
    if(!ok1 || !okdup || !ok2 || col != 255 || width != 2 || found != 0 || total != 2 || first != "HLine" || !moved || tmid != 2000 || ci != 1 || cd != 4.0 || cs != "cfg" || deleted != 1 || total2 != 1 || removed != 1 || total3 != 0)
        return -1;
    return ((int)(price * 100.0) * 1000 + (int)(vmid * 100.0)) * 100 + (int)StringLen(text);
}
"#;
    let (value, outputs, objects, state) = run(source, "Objects");
    // price 1.25 -> 125; setting OBJPROP_PRICE 0 moved the anchor to 1.25, so
    // the point at 2000 between (1000,1.25) and (3000,1.7) is 1.475 -> 147;
    // text length 5 => ((125*1000+147)*100+5)=12_514_705.
    assert_eq!(value, Value::Int(12_514_705));
    assert!(objects.is_empty());
    assert_eq!(state.chart_integers.get(&(123, 46, 0)), Some(&1));
    assert_eq!(state.chart_doubles.get(&(123, 11, 0)), Some(&4.0));
    assert_eq!(
        state.chart_strings.get(&(123, 20, 0)).map(String::as_str),
        Some("cfg")
    );
    assert_eq!(state.redraws, 1);
    assert!(
        outputs
            .iter()
            .any(|output| matches!(output, RuntimeOutput::ChartRedraw))
    );
    assert!(outputs.iter().any(
        |output| matches!(output, RuntimeOutput::ChartObjectDeleted(name) if name == "Trend")
    ));
}

#[test]
fn chart_window_queries_and_measured_constants() {
    let source = r#"
int ChartQueries()
{
    long first = ChartFirst();
    long next = ChartNext(first);
    int windows = (int)ChartGetInteger(first, CHART_WINDOWS_TOTAL);
    ChartSetInteger(0, CHART_COLOR_BACKGROUND, clrBlack);
    ObjectCreate(0, "Box", OBJ_RECTANGLE, 0, 1000, 1.2, 2000, 1.3);
    ObjectSetInteger(0, "Box", OBJPROP_FILL, true);
    int fill = (int)ObjectGetInteger(0, "Box", OBJPROP_FILL);
    int measured = (int)CHART_PRICE_MIN == 108 && (int)CHART_PRICE_MAX == 109
                && (int)CHART_SHOW_ASK_LINE == 14 && (int)CHART_SHOW_BID_LINE == 13
                && (int)OBJ_ARROW_LEFT_PRICE == 29 && (int)OBJ_ARROW_RIGHT_PRICE == 30;
    return (first == ChartID() ? 1 : 0) + (next == -1 ? 2 : 0) + windows * 4
         + fill * 8 + measured * 16;
}
"#;
    let (value, _, _, state) = run(source, "ChartQueries");
    assert_eq!(value, Value::Int(31));
    assert_eq!(state.chart_integers.get(&(123, 21, 0)), Some(&0));
}

#[test]
fn objects_total_and_name_filter_by_type_with_optional_window() {
    let source = r#"
int Filter()
{
    long chart = ChartID();
    ObjectCreate(chart, "Trend", OBJ_TREND, 0, 1000, 1.2, 2000, 1.3);
    ObjectCreate(chart, "Arrow", OBJ_ARROW, 0, 1000, 1.2);
    int all = ObjectsTotal(chart, -1, -1);
    int trends = ObjectsTotal(chart, -1, OBJ_TREND);
    int arrows = ObjectsTotal(chart, -1, OBJ_ARROW);
    string trend_name = ObjectName(chart, 0, -1, OBJ_TREND);
    string arrow_name = ObjectName(chart, 0, -1, OBJ_ARROW);
    if(all == 2 && trends == 1 && arrows == 1 && trend_name == "Trend" && arrow_name == "Arrow") return 7;
    return 0;
}
"#;
    let (value, _, _, _) = run(source, "Filter");
    assert_eq!(value, Value::Int(7));
}

#[test]
fn object_properties_are_stored_and_modifiable() {
    let source = r#"
void Setup()
{
    ObjectCreate(0, "Fibo", OBJ_FIBO, 0, 1000, 1.1, 2000, 1.4);
    ObjectSetInteger(0, "Fibo", OBJPROP_LEVELCOLOR, 0, 111);
    ObjectSetInteger(0, "Fibo", OBJPROP_LEVELCOLOR, 1, 222);
    ObjectSetInteger(0, "Fibo", OBJPROP_LEVELWIDTH, 1, 3);
    ObjectSetDouble(0, "Fibo", OBJPROP_LEVELVALUE, 1, 1.25);
    ObjectSetString(0, "Fibo", OBJPROP_LEVELTEXT, 0, "level0");
    ObjectSetString(0, "Fibo", OBJPROP_LEVELTEXT, 1, "level1");
}
"#;
    let (_, _, objects, _) = run(source, "Setup");
    assert_eq!(objects.len(), 1);
    let object = &objects[0];
    assert_eq!(object.name, "Fibo");
    assert_eq!(object.chart_id, 123);
    assert_eq!(object.object_type, 12);
    assert_eq!(object.points, vec![(1000, 1.1), (2000, 1.4)]);
    assert_eq!(object.integer_property(201, 0), Some(111));
    assert_eq!(object.integer_property(201, 1), Some(222));
    assert_eq!(object.integer_property(203, 1), Some(3));
    assert_eq!(object.double_property(204, 1), Some(1.25));
    assert_eq!(object.string_property(205, 0), Some("level0"));
    assert_eq!(object.string_property(205, 1), Some("level1"));
}

#[test]
fn invalid_names_duplicates_and_missing_objects_match_measured_codes() {
    let source = r#"
int Validate()
{
    long cid = ChartID();
    string empty = "";
    ResetLastError();
    bool a = ObjectCreate(cid, empty, OBJ_HLINE, 0, 0, 1.0);
    int e1 = GetLastError();
    string longName = "1234567890123456789012345678901234567890123456789012345678901234";
    ResetLastError();
    bool b = ObjectCreate(cid, longName, OBJ_HLINE, 0, 0, 1.0);
    int e2 = GetLastError();
    ResetLastError();
    bool c = ObjectCreate(cid, "Good", OBJ_HLINE, 0, 0, 1.0);
    int e3 = GetLastError();
    ResetLastError();
    bool d = ObjectCreate(cid, "Good", OBJ_HLINE, 0, 0, 2.0);
    int e4 = GetLastError();
    ResetLastError();
    bool e = ObjectDelete(cid, "Missing");
    int e5 = GetLastError();
    ResetLastError();
    bool f = ObjectMove(cid, "Missing", 0, 1, 2.0);
    int e6 = GetLastError();
    ResetLastError();
    bool g = ObjectSetInteger(cid, "Missing", OBJPROP_WIDTH, 1);
    int e7 = GetLastError();
    ResetLastError();
    int h = ObjectFind(cid, "Missing");
    int e8 = GetLastError();
    ResetLastError();
    bool del = ObjectDelete(cid, "Good");
    int total = ObjectsTotal(cid, -1);
    if(a || e1 != 5040 || !b || e2 != 0 || !c || e3 != 0 || !d || e4 != 0 || !e || e5 != 0 || !f || e6 != 0 || !g || e7 != 0 || h != -1 || e8 != 4202 || !del || total != 1)
        return -1;
    return 1;
}
"#;
    let (value, _, objects, _) = run(source, "Validate");
    assert_eq!(value, Value::Int(1));
    assert_eq!(objects.len(), 1);
    assert_eq!(
        objects[0].name,
        "123456789012345678901234567890123456789012345678901234567890123"
    );
}

#[test]
fn unmapped_objects_and_properties_emit_named_warnings_with_fallback() {
    let source = r#"
void Build()
{
    ObjectCreate(123, "Mapped", OBJ_TREND, 0, 1000, 1.2, 2000, 1.3);
    ObjectCreate(123, "Unmapped", OBJ_BUTTON, 0, 0, 1.0);
    ObjectSetInteger(123, "Unmapped", 9999, 7);
    int value = (int)ObjectGetInteger(123, "Unmapped", 9999);
    ObjectSetInteger(123, "Unmapped", OBJPROP_WIDTH, 2);
}
"#;
    let (_, outputs, objects, _) = run(source, "Build");
    assert_eq!(objects.len(), 2);
    assert_eq!(objects[1].name, "Unmapped");
    assert_eq!(objects[1].object_type, 103);
    assert_eq!(objects[1].integer_property(9999, 0), Some(7));
    assert_eq!(objects[1].integer_property(2, 0), Some(2));
    let warnings: Vec<&Diagnostic> = outputs
        .iter()
        .filter_map(|output| match output {
            RuntimeOutput::Warning(diagnostic) => Some(diagnostic),
            _ => None,
        })
        .collect();
    assert_eq!(warnings.len(), 3);
    assert!(
        warnings
            .iter()
            .all(|warning| warning.code.id().starts_with("MQL7"))
    );
    assert!(warnings[0].message.contains("OBJ_BUTTON"));
    assert!(warnings[1].message.contains("OBJPROP_OTHER"));
    assert!(warnings[2].message.contains("OBJPROP_OTHER"));
    assert!(
        outputs
            .iter()
            .any(|output| matches!(output, RuntimeOutput::Warning(_)))
    );
}

fn probe_harness(probe: &str, marker: &str) -> String {
    let source = probe.replace("int g_file = INVALID_HANDLE;", "string g_out = \"\";");
    let source = source.replace(
        "void W(const string key, const string value) { FileWriteString(g_file, key + \"=\" + value + \"\\r\\n\"); }",
        "void W(const string key, const string value) { g_out += key + \"=\" + value + \"\\n\"; }",
    );
    let mut source = source
        .lines()
        .filter(|line| {
            !line.contains("FileOpen(")
                && !line.contains("FileClose(")
                && !line.contains("INVALID_HANDLE")
        })
        .collect::<Vec<_>>()
        .join("\n");
    source = source.replace("void OnStart()\n{", "string Run()\n{");
    source = source.replace(&format!("Print(\"{marker}\");"), "return g_out;");
    source.push('\n');
    source
}

fn run_probe_with_host<H: Host>(probe: &str, marker: &str, host: &H) -> String {
    let mut source = probe_harness(probe, marker);
    // The fixture source spells this cast directly; parenthesize the negative operand so the
    // compact test harness parses it unambiguously.
    source = source.replace("(ENUM_OBJECT)-1", "(ENUM_OBJECT)(-1)");
    let (value, _, _, _) = run_with_host(&source, "Run", host);
    match value {
        Value::String(text) => text,
        other => panic!("expected probe text, got {other:?}"),
    }
}

fn run_probe(probe: &str, marker: &str) -> String {
    run_probe_with_host(probe, marker, &ChartHost)
}

fn probe_lines(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

fn probe_field(value: &str, key: &str) -> Option<String> {
    value.split(',').find_map(|part| {
        let (name, field) = part.split_once('=')?;
        (name == key).then(|| field.to_owned())
    })
}

#[test]
fn property_applicability_matrix_matches_metaeditor() {
    let actual = probe_lines(&run_probe(
        include_str!("../oracle/probes/ChartPropertyApplicabilityProbe2.mq5"),
        "CHART_PROPERTY_PROBE2_DONE",
    ));
    let expected = probe_lines(include_str!(
        "../oracle/measurements/chart_property_probe2.txt"
    ));
    for (key, value) in &expected {
        if key.starts_with("const.") || key.starts_with("create.") || key.starts_with("settype.") {
            assert_eq!(actual.get(key), Some(value), "{key}");
        } else if key.starts_with("A.") {
            if key.ends_with(".14") {
                // 14 was only a candidate id in the probe; OBJPROP_ARROWCODE is 1008
                // and is exercised by ChartPropertyApplicabilityProbe3.
                continue;
            }
            let got = actual.get(key).unwrap_or_else(|| panic!("missing {key}"));
            for field in ["e", "v"] {
                assert_eq!(
                    probe_field(got, field).as_deref(),
                    probe_field(value, field).as_deref(),
                    "{key}.{field}: {got} vs {value}"
                );
            }
        }
    }

    let arrows = probe_lines(&run_probe(
        include_str!("../oracle/probes/ChartPropertyApplicabilityProbe3.mq5"),
        "CHART_PROPERTY_PROBE3_DONE",
    ));
    let expected_arrows = probe_lines(include_str!(
        "../oracle/measurements/chart_property_probe3.txt"
    ));
    for (key, value) in &expected_arrows {
        let got = arrows.get(key).unwrap_or_else(|| panic!("missing {key}"));
        for field in ["g", "e", "s", "se", "g2", "e2"] {
            assert_eq!(
                probe_field(got, field).as_deref(),
                probe_field(value, field).as_deref(),
                "{key}.{field}: {got} vs {value}"
            );
        }
    }
}

fn assert_probe_fields_match(
    actual_text: &str,
    expected_text: &str,
    fields: &[&str],
    skip: impl Fn(&str) -> bool,
) {
    let actual = probe_lines(actual_text);
    let expected = probe_lines(expected_text);
    for (key, value) in &expected {
        if skip(key) {
            continue;
        }
        let got = actual.get(key).unwrap_or_else(|| panic!("missing {key}"));
        if fields.is_empty() {
            assert_eq!(got, value, "{key}");
        } else {
            for field in fields {
                assert_eq!(
                    probe_field(got, field).as_deref(),
                    probe_field(value, field).as_deref(),
                    "{key}.{field}: {got} vs {value}"
                );
            }
        }
    }
}

#[test]
fn object_property_defaults_and_modifiers_match_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/ChartObjectDefaultsProbe.mq5"),
        "CHART_OBJECT_DEFAULTS_PROBE_DONE",
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/chart_object_defaults_probe.txt"),
        &[],
        |_| false,
    );
}

#[test]
fn object_property_sets_and_anchor_updates_match_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/ChartObjectSetProbe.mq5"),
        "CHART_OBJECT_SET_PROBE_DONE",
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/chart_object_set_probe.txt"),
        &[],
        |_| false,
    );
}

#[test]
fn extended_object_property_defaults_match_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/ChartObjectExtendedPropProbe.mq5"),
        "CHART_OBJECT_EXTENDED_PROBE_DONE",
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/chart_object_extended_probe.txt"),
        &[],
        |_| false,
    );
}

#[test]
fn level_count_and_invalid_modifier_behavior_match_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/ChartObjectLevelsProbe.mq5"),
        "CHART_OBJECT_LEVELS_PROBE_DONE",
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/chart_object_levels_probe.txt"),
        &[],
        |_| false,
    );
}

#[test]
fn object_lifecycle_errors_match_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/ObjectLifecycleErrorsProbe.mq5"),
        "OBJECT_LIFECYCLE_PROBE_DONE",
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/object_lifecycle_probe.txt"),
        &[],
        |_| false,
    );

    let followup = run_probe(
        include_str!("../oracle/probes/ObjectLifecycleFollowupProbe.mq5"),
        "OBJECT_LIFECYCLE_FOLLOWUP_DONE",
    );
    assert_probe_fields_match(
        &followup,
        include_str!("../oracle/measurements/object_lifecycle_followup_probe.txt"),
        &[],
        |_| false,
    );

    let names = run_probe(
        include_str!("../oracle/probes/ObjectNameOrderProbe.mq5"),
        "OBJECT_NAME_ORDER_PROBE_DONE",
    );
    assert_probe_fields_match(
        &names,
        include_str!("../oracle/measurements/object_name_order_probe.txt"),
        &[],
        |_| false,
    );
}

#[test]
fn chart_property_defaults_match_metaeditor() {
    let host = MeasuredChartHost {
        program_name: "ChartPropertyDefaultsProbe",
    };
    let actual = run_probe_with_host(
        include_str!("../oracle/probes/ChartPropertyDefaultsProbe.mq5"),
        "CHART_PROPERTY_DEFAULTS_PROBE_DONE",
        &host,
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/chart_property_defaults_probe.txt"),
        &[],
        |key| key == "GI1.110",
    );
}

#[test]
fn chart_property_setters_and_boundaries_match_metaeditor() {
    let host = MeasuredChartHost {
        program_name: "ChartPropertyTargetedProbe",
    };
    let actual = run_probe_with_host(
        include_str!("../oracle/probes/ChartPropertyTargetedProbe.mq5"),
        "CHART_PROPERTY_TARGETED_PROBE_DONE",
        &host,
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/chart_property_targeted_probe.txt"),
        &[],
        |key| {
            matches!(
                key,
                "SI.5"
                    | "SD.3"
                    | "SDI.3"
                    | "SDI.8"
                    | "SDI.9"
                    | "RO.57.after"
                    | "B.118.before"
                    | "B.118.set"
                    | "B.118.after"
            )
        },
    );
}

#[test]
fn extra_chart_constants_and_comment_scale_match_metaeditor() {
    let actual = run_probe(
        include_str!("../oracle/probes/ChartExtraConstantsProbe.mq5"),
        "CHART_EXTRA_CONSTANTS_PROBE_DONE",
    );
    assert_probe_fields_match(
        &actual,
        include_str!("../oracle/measurements/chart_extra_constants_probe.txt"),
        &[],
        |_| false,
    );
}

#[test]
fn inapplicable_property_getters_and_readonly_type_set_use_measured_errors() {
    let source = r#"
int Check()
{
    ObjectCreate(0, "AL", OBJ_ARROWED_LINE, 0, 1000, 1.0, 2000, 1.1);
    ResetLastError();
    double d = ObjectGetDouble(0, "AL", OBJPROP_ANGLE);
    int e1 = GetLastError();
    ResetLastError();
    string s = ObjectGetString(0, "AL", OBJPROP_ANGLE);
    int e2 = GetLastError();
    ResetLastError();
    long i = ObjectGetInteger(0, "AL", OBJPROP_ANGLE);
    int e3 = GetLastError();
    ResetLastError();
    bool set = ObjectSetInteger(0, "AL", OBJPROP_TYPE, 0, OBJ_TREND);
    int e4 = GetLastError();
    if(d == 0.0 && s == "" && i == 0 && e1 == 4203 && e2 == 4203 && e3 == 4203 && !set && e4 == 4003)
        return 1;
    return 0;
}
"#;
    let (value, _, objects, _) = run(source, "Check");
    assert_eq!(value, Value::Int(1));
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].integer_property(7, 0), None);
}

#[test]
fn extended_object_properties_are_supported_without_warnings() {
    let source = r#"
int Check()
{
    if(!ObjectCreate(0, "Bitmap", OBJ_BITMAP, 0, 0, 0.0)) return 0;
    if(!ObjectCreate(0, "Wave", OBJ_ELLIOTWAVE5, 0, 1000, 1.0, 2000, 1.1)) return 0;
    if(!ObjectCreate(0, "Arc", OBJ_FIBOARC, 0, 1000, 1.0, 2000, 1.1)) return 0;
    if(!ObjectCreate(0, "Chart", OBJ_CHART, 0, 0, 0.0)) return 0;
    if(!ObjectCreate(0, "Gann", OBJ_GANNLINE, 0, 1000, 1.0, 2000, 1.1)) return 0;
    if(!ObjectCreate(0, "Edit", OBJ_EDIT, 0, 0, 0.0)) return 0;
    if(ObjectGetInteger(0, "Edit", OBJPROP_ALIGN) != 1) return 0;
    if(ObjectGetInteger(0, "Chart", OBJPROP_PERIOD) != 16385) return 0;
    bool ok = ObjectSetInteger(0, "Bitmap", OBJPROP_XOFFSET, 0, 12)
        && ObjectSetInteger(0, "Bitmap", OBJPROP_YOFFSET, 0, 34)
        && ObjectSetInteger(0, "Edit", OBJPROP_ALIGN, 0, 2)
        && ObjectSetInteger(0, "Chart", OBJPROP_PERIOD, 0, 16388)
        && ObjectSetInteger(0, "Wave", OBJPROP_DRAWLINES, 0, 1)
        && ObjectSetDouble(0, "Gann", OBJPROP_SCALE, 0, 1.25)
        && ObjectSetDouble(0, "Chart", OBJPROP_DATE_SCALE, 0, 0.5)
        && ObjectSetDouble(0, "Chart", OBJPROP_PRICE_SCALE, 0, 0.75)
        && ObjectSetInteger(0, "Arc", OBJPROP_ELLIPSE, 0, 1);
    if(!ok) return 0;
    if(ObjectGetInteger(0, "Bitmap", OBJPROP_XOFFSET) != 12) return 0;
    if(ObjectGetInteger(0, "Bitmap", OBJPROP_YOFFSET) != 34) return 0;
    if(ObjectGetInteger(0, "Edit", OBJPROP_ALIGN) != 2) return 0;
    if(ObjectGetInteger(0, "Chart", OBJPROP_PERIOD) != 16388) return 0;
    if(ObjectGetInteger(0, "Wave", OBJPROP_DRAWLINES) != 1) return 0;
    if(ObjectGetInteger(0, "Arc", OBJPROP_ELLIPSE) != 1) return 0;
    if(ObjectGetDouble(0, "Gann", OBJPROP_SCALE) != 1.25) return 0;
    if(ObjectGetDouble(0, "Chart", OBJPROP_DATE_SCALE) != 0.5) return 0;
    if(ObjectGetDouble(0, "Chart", OBJPROP_PRICE_SCALE) != 0.75) return 0;
    return 1;
}
"#;
    let (value, outputs, objects, _) = run(source, "Check");
    assert_eq!(value, Value::Int(1));
    assert!(
        !outputs.iter().any(|output| match output {
            RuntimeOutput::Warning(diagnostic) => diagnostic.message.contains("object property"),
            _ => false,
        }),
        "extended properties should not warn"
    );
    let bitmap = objects
        .iter()
        .find(|object| object.name == "Bitmap")
        .expect("bitmap object");
    assert_eq!(bitmap.integer_property(1033, 0), Some(12));
    assert_eq!(bitmap.integer_property(1034, 0), Some(34));
}
