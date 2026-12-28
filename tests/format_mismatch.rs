//! `PrintFormat`/`StringFormat` mismatched argument types measured on MetaTrader 5 build 6416.

use degenview_mql::{
    Code, FixedHost, Interpreter, Limits, ParseOptions, RuntimeOutput, Value, lower, parse,
};

fn run_text(source: &str, function: &str) -> String {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = FixedHost::new(1_798_000_000_000);
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    match interpreter.run(function, vec![]) {
        Ok(Value::String(text)) => text,
        other => panic!("expected string result, got {other:?}"),
    }
}

fn printed_lines(source: &str, function: &str) -> Vec<String> {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = FixedHost::new(1_798_000_000_000);
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    let result = interpreter.run(function, vec![]);
    assert!(result.is_ok(), "{result:?}");
    interpreter
        .take_outputs()
        .into_iter()
        .filter_map(|output| match output {
            RuntimeOutput::Print(line) => Some(line),
            _ => None,
        })
        .collect()
}

#[test]
fn mismatched_format_types_match_mt5_measurements() {
    let source = r#"
string Run()
{
   int iv = 42;
   int ineg = -42;
   uint uv = 4000000000;
   long lv = 1234567890123;
   ulong ulv = 18000000000000000000;
   bool bt = true;
   bool bf = false;
   double dv = 1.5;
   double dint = 42.0;
   double d01 = 0.1;
   double dthird = 1.0 / 3.0;
   double dneg = -1.5;
   float f01 = 0.1;
   float fneg = -1.5;
   string stext = "abc";
   color cv = clrRed;
   datetime tv = D'2026.01.02 03:04:05';
   string out = "";
   out += "d.int=" + StringFormat("[%d]", iv) + "\n";
   out += "d.neg=" + StringFormat("[%d]", ineg) + "\n";
   out += "d.uint=" + StringFormat("[%d]", uv) + "\n";
   out += "d.ulong=" + StringFormat("[%d]", ulv) + "\n";
   out += "d.long=" + StringFormat("[%d]", lv) + "\n";
   out += "d.double=" + StringFormat("[%d]", dv) + "\n";
   out += "d.dint=" + StringFormat("[%d]", dint) + "\n";
   out += "d.d01=" + StringFormat("[%d]", d01) + "\n";
   out += "d.d01.u=" + StringFormat("[%u]", d01) + "\n";
   out += "d.d01.x=" + StringFormat("[%x]", d01) + "\n";
   out += "d.d01.o=" + StringFormat("[%o]", d01) + "\n";
   out += "d.dthird=" + StringFormat("[%d]", dthird) + "\n";
   out += "d.dthird.x=" + StringFormat("[%x]", dthird) + "\n";
   out += "d.dneg=" + StringFormat("[%d]", dneg) + "\n";
   out += "d.dneg.x=" + StringFormat("[%x]", dneg) + "\n";
   out += "d.f01=" + StringFormat("[%d]", f01) + "\n";
   out += "d.f01.x=" + StringFormat("[%x]", f01) + "\n";
   out += "d.fneg=" + StringFormat("[%d]", fneg) + "\n";
   out += "d.fneg.x=" + StringFormat("[%x]", fneg) + "\n";
   out += "d.bool_true=" + StringFormat("[%d]", bt) + "\n";
   out += "d.bool_false=" + StringFormat("[%d]", bf) + "\n";
   out += "d.color=" + StringFormat("[%d]", cv) + "\n";
   out += "d.datetime=" + StringFormat("[%d]", tv) + "\n";
   out += "ld.int=" + StringFormat("[%ld]", iv) + "\n";
   out += "ld.d01=" + StringFormat("[%ld]", d01) + "\n";
   out += "ll.d01.d=" + StringFormat("[%lld]", d01) + "\n";
   out += "ll.d01.u=" + StringFormat("[%llu]", d01) + "\n";
   out += "ll.d01.x=" + StringFormat("[%llx]", d01) + "\n";
   out += "ll.dneg.d=" + StringFormat("[%lld]", dneg) + "\n";
   out += "ll.dneg.u=" + StringFormat("[%llu]", dneg) + "\n";
   out += "ll.dneg.x=" + StringFormat("[%llx]", dneg) + "\n";
   out += "ll.f01.d=" + StringFormat("[%lld]", f01) + "\n";
   out += "ll.f01.x=" + StringFormat("[%llx]", f01) + "\n";
   out += "ll.lit.d=" + StringFormat("[%lld]", 0.1) + "\n";
   out += "f.double=" + StringFormat("[%f]", dv) + "\n";
   out += "f.int=" + StringFormat("[%f]", iv) + "\n";
   out += "f.uint=" + StringFormat("[%f]", uv) + "\n";
   out += "f.long=" + StringFormat("[%f]", lv) + "\n";
   out += "f.ulong=" + StringFormat("[%f]", ulv) + "\n";
   out += "f.float=" + StringFormat("[%f]", f01) + "\n";
   out += "f.bool_true=" + StringFormat("[%f]", bt) + "\n";
   out += "f.bool_false=" + StringFormat("[%f]", bf) + "\n";
   out += "f.color=" + StringFormat("[%f]", cv) + "\n";
   out += "f.datetime=" + StringFormat("[%f]", tv) + "\n";
   out += "f.str_num=" + StringFormat("[%f]", "123") + "\n";
   out += "f.str_float=" + StringFormat("[%f]", "1.5") + "\n";
   out += "e.int=" + StringFormat("[%e]", iv) + "\n";
   out += "e.double=" + StringFormat("[%e]", dv) + "\n";
   out += "g.int=" + StringFormat("[%g]", iv) + "\n";
   out += "g.bool=" + StringFormat("[%g]", bt) + "\n";
   out += "g.color=" + StringFormat("[%g]", cv) + "\n";
   out += "c.int.len=" + (string)StringLen(StringFormat("%c", 65)) + "\n";
   out += "c.int.code=" + (string)StringGetCharacter(StringFormat("%c", 65), 0) + "\n";
   out += "c.long.len=" + (string)StringLen(StringFormat("%c", lv)) + "\n";
   out += "c.long.code=" + (string)StringGetCharacter(StringFormat("%c", lv), 0) + "\n";
   out += "c.double65.len=" + (string)StringLen(StringFormat("%c", 65.0)) + "\n";
   out += "c.double65.code=" + (string)StringGetCharacter(StringFormat("%c", 65.0), 0) + "\n";
   out += "c.double01.len=" + (string)StringLen(StringFormat("%c", d01)) + "\n";
   out += "c.double01.code=" + (string)StringGetCharacter(StringFormat("%c", d01), 0) + "\n";
   out += "c.float65.len=" + (string)StringLen(StringFormat("%c", (float)65.0)) + "\n";
   out += "c.float65.code=" + (string)StringGetCharacter(StringFormat("%c", (float)65.0), 0) + "\n";
   out += "c.bool_true.len=" + (string)StringLen(StringFormat("%c", bt)) + "\n";
   out += "c.bool_true.code=" + (string)StringGetCharacter(StringFormat("%c", bt), 0) + "\n";
   out += "c.bool_false.len=" + (string)StringLen(StringFormat("%c", bf)) + "\n";
   out += "c.bool_false.code=" + (string)StringGetCharacter(StringFormat("%c", bf), 0) + "\n";
   out += "c.color.len=" + (string)StringLen(StringFormat("%c", cv)) + "\n";
   out += "c.color.code=" + (string)StringGetCharacter(StringFormat("%c", cv), 0) + "\n";
   out += "c.datetime.len=" + (string)StringLen(StringFormat("%c", tv)) + "\n";
   out += "c.datetime.code=" + (string)StringGetCharacter(StringFormat("%c", tv), 0) + "\n";
   out += "c.ulong.len=" + (string)StringLen(StringFormat("%c", ulv)) + "\n";
   out += "c.ulong.code=" + (string)StringGetCharacter(StringFormat("%c", ulv), 0) + "\n";
   out += "c.negative.len=" + (string)StringLen(StringFormat("%c", -1)) + "\n";
   out += "c.negative.code=" + (string)StringGetCharacter(StringFormat("%c", -1), 0) + "\n";
   out += "s.string=" + StringFormat("[%s]", stext) + "\n";
   out += "s.int=" + StringFormat("[%s]", iv) + "\n";
   out += "s.uint=" + StringFormat("[%s]", uv) + "\n";
   out += "s.long=" + StringFormat("[%s]", lv) + "\n";
   out += "s.ulong=" + StringFormat("[%s]", ulv) + "\n";
   out += "s.double=" + StringFormat("[%s]", dv) + "\n";
   out += "s.float=" + StringFormat("[%s]", f01) + "\n";
   out += "s.bool=" + StringFormat("[%s]", bt) + "\n";
   out += "s.color=" + StringFormat("[%s]", cv) + "\n";
   out += "s.datetime=" + StringFormat("[%s]", tv) + "\n";
   out += "p.int=" + StringFormat("[%p]", iv) + "\n";
   out += "p.double=" + StringFormat("[%p]", dv) + "\n";
   out += "p.bool=" + StringFormat("[%p]", bt) + "\n";
   out += "p.color=" + StringFormat("[%p]", cv) + "\n";
   out += "p.datetime=" + StringFormat("[%p]", tv) + "\n";
   out += "p.negative=" + StringFormat("[%p]", -1) + "\n";
   out += "missing.d=" + StringFormat("[%d][%d]", 1) + "\n";
   return out;
}
"#;
    assert_eq!(
        run_text(source, "Run"),
        include_str!("../oracle/measurements/format_mismatch_probe.txt")
    );
}

#[test]
fn format_string_argument_uses_consistent_pointer_surrogate() {
    let source = r#"
void Run()
{
    string s = "A";
    PrintFormat("%p|%llx|%d|%u|%x|%d|%f",
        s, s, s, s, s, StringGetCharacter(StringFormat("%c", s), 0), s);
    PrintFormat("%e|%g", s, s);
}
"#;
    let lines = printed_lines(source, "Run");
    let parts: Vec<&str> = lines[0].split('|').collect();
    assert_eq!(parts.len(), 7);
    assert_eq!(parts[0].len(), 16);
    let pointer = u64::from_str_radix(parts[0], 16).expect("hex pointer");
    assert_eq!(
        pointer >> 47,
        0,
        "surrogate should stay in user-pointer range"
    );
    assert_eq!(parts[1], format!("{pointer:x}"));
    assert_eq!(parts[2], (pointer as u32 as i32).to_string());
    assert_eq!(parts[3], (pointer as u32).to_string());
    assert_eq!(parts[4], format!("{:x}", pointer as u32));
    assert_eq!(parts[5], ((pointer & 0xFFFF) as u32).to_string());
    assert_eq!(parts[6], "0.000000");

    let exp: Vec<&str> = lines[1].split('|').collect();
    assert_eq!(exp.len(), 2);
    assert!(
        exp[0].ends_with("e-311") || exp[0].ends_with("e-310"),
        "{:?}",
        exp[0]
    );
    assert_ne!(exp[0], "0.000000e+00");
    assert!(exp[1].contains("e-31"), "{:?}", exp[1]);
}

#[test]
fn print_format_shares_mismatch_formatting_with_string_format() {
    let source = r#"
void Run()
{
    double d01 = 0.1;
    int iv = 42;
    string stext = "abc";
    PrintFormat("FMTMISMATCH:d.d01=%d|u.d01=%u|x.d01=%x|ll.d01=%lld|f.d01=%f|f.int=%f|f.str=%f|c.d01=%c|s.int=%s",
        d01, d01, d01, d01, d01, iv, stext, d01, iv);
}
"#;
    let lines = printed_lines(source, "Run");
    assert_eq!(
        lines,
        vec![
            "FMTMISMATCH:d.d01=-1717986918|u.d01=2576980378|x.d01=9999999a|ll.d01=4591870180066957722|f.d01=0.100000|f.int=42.000000|f.str=0.000000|c.d01=\u{999A}|s.int=(non-string passed)"
        ]
    );
}

#[test]
fn format_functions_reject_non_simple_arguments_like_metaeditor() {
    let source = include_str!("../oracle/probes/FormatArgTypesProbe.mq5");
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    let mut actual: Vec<(u32, u32)> = checked
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error() && diagnostic.code == Code::TypeMismatch)
        .filter_map(|diagnostic| {
            let (line, column) = parsed.source_map.line_col(diagnostic.span)?;
            Some((line, column))
        })
        .collect();
    let mut expected: Vec<(u32, u32)> =
        include_str!("../oracle/measurements/format_arg_types_probe.txt")
            .lines()
            .filter_map(|line| {
                let (_, values) = line.strip_prefix("error.")?.split_once('=')?;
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
    assert_eq!(
        checked
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .count(),
        expected.len()
    );
}
