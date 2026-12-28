//! Array edge cases pinned from the original MT5 build 6416 probes under oracle/.

use degenview_mql::{FixedHost, Interpreter, Limits, ParseOptions, Value, lower, parse};

fn run_value(source: &str, function: &str) -> Result<Value, String> {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let host = FixedHost::default();
    let mut interpreter = Interpreter::new(lowered, &host, Limits::default());
    interpreter
        .run(function, Vec::new())
        .map_err(|error| error.code.id().to_owned())
}

fn run_text(source: &str, function: &str) -> String {
    match run_value(source, function) {
        Ok(Value::String(text)) => text,
        other => panic!("expected string, got {other:?}"),
    }
}

#[test]
fn array_fill_validates_ranges_and_keeps_void_signature() {
    let source = r#"
string Fill()
{
    int fixed[5] = {0, 0, 0, 0, 0};
    ResetLastError();
    ArrayFill(fixed, 1, 3, 7);
    string out = IntegerToString(GetLastError());
    for(int i = 0; i < 5; i++) out += "|" + IntegerToString(fixed[i]);
    int dyn[];
    ArrayResize(dyn, 5);
    for(int i = 0; i < 5; i++) dyn[i] = i;
    ResetLastError();
    ArrayFill(dyn, 0, 5, 9);
    out += "|" + IntegerToString(GetLastError());
    for(int i = 0; i < 5; i++) out += "|" + IntegerToString(dyn[i]);
    ArrayFill(fixed, 1, 0, 8);
    ArrayFill(fixed, 5, 0, 8);
    int empty[];
    ArrayFill(empty, 0, 0, 8);
    out += "|" + IntegerToString(fixed[0]) + "|" + IntegerToString(fixed[5 - 1]) + "|" + IntegerToString(ArraySize(empty));
    return out;
}
int TooLong()
{
    int a[5] = {1, 2, 3, 4, 5};
    ArrayFill(a, 3, 10, 8);
    return a[0];
}
"#;
    assert_eq!(run_text(source, "Fill"), "0|0|7|7|7|0|0|9|9|9|9|9|0|0|0");
    assert_eq!(run_value(source, "TooLong"), Err("MQL4002".to_owned()));
}

#[test]
fn array_remove_matches_dynamic_static_and_error_cases() {
    let source = r#"
string Dump(const int &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + IntegerToString(a[i]);
    return "[" + out + "]";
}
string Remove()
{
    int d[];
    ArrayResize(d, 5);
    for(int i = 0; i < 5; i++) d[i] = i + 1;
    ResetLastError();
    bool r = ArrayRemove(d, 1, 2);
    string out = (r ? "1" : "0") + Dump(d) + IntegerToString(ArraySize(d)) + ":" + IntegerToString(GetLastError());
    int fixed[5] = {1, 2, 3, 4, 5};
    ResetLastError();
    r = ArrayRemove(fixed, 1, 2);
    out += "|" + (r ? "1" : "0") + Dump(fixed) + IntegerToString(ArraySize(fixed)) + ":" + IntegerToString(GetLastError());
    int fixed_default[5] = {1, 2, 3, 4, 5};
    ResetLastError();
    r = ArrayRemove(fixed_default, 1);
    out += "|" + (r ? "1" : "0") + Dump(fixed_default) + IntegerToString(GetLastError());
    int d2[];
    ArrayResize(d2, 5);
    for(int i = 0; i < 5; i++) d2[i] = i + 1;
    ResetLastError();
    r = ArrayRemove(d2, 1);
    out += "|" + (r ? "1" : "0") + Dump(d2) + IntegerToString(ArraySize(d2)) + ":" + IntegerToString(GetLastError());
    int d3[];
    ArrayResize(d3, 3);
    for(int i = 0; i < 3; i++) d3[i] = i + 1;
    ResetLastError();
    r = ArrayRemove(d3, 0, 3);
    out += "|" + (r ? "1" : "0") + Dump(d3) + IntegerToString(ArraySize(d3)) + ":" + IntegerToString(GetLastError());
    int d4[];
    ArrayResize(d4, 5);
    for(int i = 0; i < 5; i++) d4[i] = i + 1;
    ResetLastError();
    r = ArrayRemove(d4, 1, 0);
    out += "|" + (r ? "1" : "0") + Dump(d4) + IntegerToString(GetLastError());
    int neg = -1;
    ResetLastError();
    r = ArrayRemove(d4, 1, neg);
    out += "|" + (r ? "1" : "0") + Dump(d4) + IntegerToString(ArraySize(d4)) + ":" + IntegerToString(GetLastError());
    int d5[];
    ArrayResize(d5, 3);
    for(int i = 0; i < 3; i++) d5[i] = i + 1;
    ResetLastError();
    r = ArrayRemove(d5, 3, 1);
    out += "|" + (r ? "1" : "0") + Dump(d5) + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayRemove(d5, 5, 1);
    out += "|" + (r ? "1" : "0") + Dump(d5) + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayRemove(d5, 1, 10);
    out += "|" + (r ? "1" : "0") + Dump(d5) + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayRemove(d5, -1, 1);
    out += "|" + (r ? "1" : "0") + Dump(d5) + IntegerToString(GetLastError());
    int empty[];
    ResetLastError();
    r = ArrayRemove(empty, 0, 1);
    out += "|" + (r ? "1" : "0") + Dump(empty) + IntegerToString(GetLastError());
    return out;
}
int TooLong()
{
    int a[];
    ArrayResize(a, 2);
    ArrayRemove(a, 3, 1);
    return 0;
}
"#;
    assert_eq!(
        run_text(source, "Remove"),
        "1[1,4,5]3:0|1[1,4,5,4,5]5:0|1[1,2,3,4,5]0|1[1]1:0|1[]0:0|1[1,2,3,4,5]0|1[1]1:0|0[1,2,3]5052|0[1,2,3]5052|0[1,2,3]4003|0[1,2,3]5052|0[]5052"
    );
    assert_eq!(run_value(source, "TooLong"), Ok(Value::Int(0)));
}

#[test]
fn array_reverse_matches_defaults_subranges_and_errors() {
    let source = r#"
string Dump(const int &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + IntegerToString(a[i]);
    return "[" + out + "]";
}
string Reverse()
{
    int d[];
    ArrayResize(d, 5);
    for(int i = 0; i < 5; i++) d[i] = i + 1;
    ResetLastError();
    bool r = ArrayReverse(d);
    string out = (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    int fixed[5] = {1, 2, 3, 4, 5};
    ResetLastError();
    r = ArrayReverse(fixed);
    out += "|" + (r ? "1" : "0") + Dump(fixed) + ":" + IntegerToString(GetLastError());
    for(int i = 0; i < 5; i++) d[i] = i + 1;
    ResetLastError();
    r = ArrayReverse(d, 1);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    for(int i = 0; i < 5; i++) d[i] = i + 1;
    ResetLastError();
    r = ArrayReverse(d, 1, 3);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    for(int i = 0; i < 5; i++) d[i] = i + 1;
    ResetLastError();
    r = ArrayReverse(d, 1, 0);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    int neg = -1;
    ResetLastError();
    r = ArrayReverse(d, 1, neg);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    for(int i = 0; i < 5; i++) d[i] = i + 1;
    ResetLastError();
    r = ArrayReverse(d, 5);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayReverse(d, 7, 2);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayReverse(d, 2, 10);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayReverse(d, neg, 2);
    out += "|" + (r ? "1" : "0") + Dump(d) + ":" + IntegerToString(GetLastError());
    int empty[];
    ResetLastError();
    r = ArrayReverse(empty);
    out += "|" + (r ? "1" : "0") + Dump(empty) + ":" + IntegerToString(GetLastError());
    return out;
}
"#;
    assert_eq!(
        run_text(source, "Reverse"),
        "1[5,4,3,2,1]:0|1[5,4,3,2,1]:0|1[1,5,4,3,2]:0|1[1,4,3,2,5]:0|0[1,2,3,4,5]:4003|1[1,5,4,3,2]:0|0[1,2,3,4,5]:5052|0[1,2,3,4,5]:5052|0[1,2,3,4,5]:4003|0[1,2,3,4,5]:5052|0[]:5052"
    );
}

#[test]
fn array_swap_only_swaps_dynamic_arrays_and_preserves_series_flags() {
    let source = r#"
string DumpI(const int &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + IntegerToString(a[i]);
    return "[" + out + "]";
}
string DumpS(const string &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + a[i];
    return "[" + out + "]";
}
string Swap()
{
    int a[];
    int b[];
    ArrayResize(a, 3); a[0] = 1; a[1] = 2; a[2] = 3;
    ArrayResize(b, 2); b[0] = 2; b[1] = 3;
    ResetLastError();
    bool r = ArraySwap(a, b);
    string out = (r ? "1" : "0") + DumpI(a) + IntegerToString(ArraySize(a)) + DumpI(b) + IntegerToString(ArraySize(b)) + ":" + IntegerToString(GetLastError());
    out += "|" + (ArrayIsDynamic(a) ? "1" : "0") + (ArrayIsDynamic(b) ? "1" : "0");
    int fixed[3] = {1, 2, 3};
    int c[];
    ArrayResize(c, 2); c[0] = 2; c[1] = 4;
    ResetLastError();
    r = ArraySwap(fixed, c);
    out += "|" + (r ? "1" : "0") + DumpI(fixed) + DumpI(c) + ":" + IntegerToString(GetLastError());
    ResetLastError();
    r = ArraySwap(a, a);
    out += "|" + (r ? "1" : "0") + DumpI(a) + ":" + IntegerToString(GetLastError());
    string s1[];
    string s2[];
    ArrayResize(s1, 2); s1[0] = "b"; s1[1] = "a";
    ArrayResize(s2, 3); s2[0] = "c"; s2[1] = "d"; s2[2] = "e";
    ResetLastError();
    r = ArraySwap(s1, s2);
    out += "|" + (r ? "1" : "0") + DumpS(s1) + DumpS(s2) + ":" + IntegerToString(GetLastError());
    int x[];
    int y[];
    ArrayResize(x, 2); x[0] = 2; x[1] = 3;
    ArrayResize(y, 3); y[0] = 1; y[1] = 2; y[2] = 3;
    ArraySetAsSeries(x, true);
    ArraySetAsSeries(y, false);
    ResetLastError();
    r = ArraySwap(x, y);
    out += "|" + (r ? "1" : "0") + (ArrayGetAsSeries(x) ? "1" : "0") + (ArrayGetAsSeries(y) ? "1" : "0") + DumpI(x) + DumpI(y);
    return out;
}
"#;
    assert_eq!(
        run_text(source, "Swap"),
        "1[2,3]2[1,2,3]3:0|11|0[1,2,3][2,4]:4006|1[2,3]:0|1[c,d,e][b,a]:0|110[3,2,1][2,3]"
    );
}

#[test]
fn array_insert_copies_a_source_slice_with_measured_defaults_and_errors() {
    let source = r#"
string Dump(const int &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + IntegerToString(a[i]);
    return "[" + out + "]";
}
string Insert()
{
    int src[2] = {2, 3};
    int d[];
    ArrayResize(d, 3); d[0] = 1; d[1] = 4; d[2] = 7;
    ResetLastError();
    bool r = ArrayInsert(d, src, 1, 0, 2);
    string out = (r ? "1" : "0") + Dump(d) + IntegerToString(ArraySize(d)) + ":" + IntegerToString(GetLastError());
    int d2[];
    ArrayResize(d2, 3); d2[0] = 1; d2[1] = 4; d2[2] = 7;
    ResetLastError();
    r = ArrayInsert(d2, src, 1);
    out += "|" + (r ? "1" : "0") + Dump(d2) + IntegerToString(ArraySize(d2)) + ":" + IntegerToString(GetLastError());
    int d3[];
    ArrayResize(d3, 3); d3[0] = 1; d3[1] = 4; d3[2] = 7;
    ResetLastError();
    r = ArrayInsert(d3, src, 1, 1);
    out += "|" + (r ? "1" : "0") + Dump(d3) + IntegerToString(ArraySize(d3)) + ":" + IntegerToString(GetLastError());
    int d4[];
    ArrayResize(d4, 3); d4[0] = 1; d4[1] = 4; d4[2] = 7;
    ResetLastError();
    r = ArrayInsert(d4, src, 3, 0, 2);
    out += "|" + (r ? "1" : "0") + Dump(d4) + IntegerToString(ArraySize(d4)) + ":" + IntegerToString(GetLastError());
    int fixed[5] = {1, 4, 7, 0, 0};
    ResetLastError();
    r = ArrayInsert(fixed, src, 1, 0, 2);
    out += "|" + (r ? "1" : "0") + Dump(fixed) + IntegerToString(ArraySize(fixed)) + ":" + IntegerToString(GetLastError());
    int overflow[2] = {1, 4};
    ResetLastError();
    r = ArrayInsert(overflow, src, 1, 0, 2);
    out += "|" + (r ? "1" : "0") + Dump(overflow) + ":" + IntegerToString(GetLastError());
    int clipped[3] = {1, 4, 7};
    ResetLastError();
    r = ArrayInsert(clipped, src, 1, 0, 2);
    out += "|" + (r ? "1" : "0") + Dump(clipped) + ":" + IntegerToString(GetLastError());
    int d5[];
    ArrayResize(d5, 3); d5[0] = 1; d5[1] = 4; d5[2] = 7;
    ResetLastError();
    r = ArrayInsert(d5, src, 1, 0, 0);
    out += "|" + (r ? "1" : "0") + Dump(d5) + ":" + IntegerToString(GetLastError());
    int d6[];
    ArrayResize(d6, 3); d6[0] = 1; d6[1] = 4; d6[2] = 7;
    ResetLastError();
    r = ArrayInsert(d6, src, 1, 2, 1);
    out += "|" + (r ? "1" : "0") + Dump(d6) + ":" + IntegerToString(GetLastError());
    int d7[];
    ArrayResize(d7, 3); d7[0] = 1; d7[1] = 4; d7[2] = 7;
    ResetLastError();
    r = ArrayInsert(d7, src, 1, 2, 0);
    out += "|" + (r ? "1" : "0") + Dump(d7) + ":" + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayInsert(d7, src, 1, 4, 1);
    out += "|" + (r ? "1" : "0") + Dump(d7) + ":" + IntegerToString(GetLastError());
    ResetLastError();
    r = ArrayInsert(d7, src, 1, 0, 10);
    out += "|" + (r ? "1" : "0") + Dump(d7) + ":" + IntegerToString(GetLastError());
    int neg = -1;
    ResetLastError();
    r = ArrayInsert(d7, src, 1, 0, neg);
    out += "|" + (r ? "1" : "0") + Dump(d7) + IntegerToString(ArraySize(d7)) + ":" + IntegerToString(GetLastError());
    int d8[];
    ArrayResize(d8, 3); d8[0] = 1; d8[1] = 4; d8[2] = 7;
    ResetLastError();
    r = ArrayInsert(d8, src, neg, 0, 1);
    out += "|" + (r ? "1" : "0") + Dump(d8) + ":" + IntegerToString(GetLastError());
    int d9[];
    ArrayResize(d9, 3); d9[0] = 1; d9[1] = 2; d9[2] = 3;
    ResetLastError();
    r = ArrayInsert(d9, d9, 1, 0, 2);
    out += "|" + (r ? "1" : "0") + Dump(d9) + ":" + IntegerToString(GetLastError());
    int d10[];
    ResetLastError();
    r = ArrayInsert(d10, src, 0);
    out += "|" + (r ? "1" : "0") + Dump(d10) + IntegerToString(ArraySize(d10)) + ":" + IntegerToString(GetLastError());
    int empty[];
    int d11[];
    ArrayResize(d11, 3); d11[0] = 1; d11[1] = 4; d11[2] = 7;
    ResetLastError();
    r = ArrayInsert(d11, empty, 1, 0, 0);
    out += "|" + (r ? "1" : "0") + Dump(d11) + ":" + IntegerToString(GetLastError());
    int d12[];
    ArrayResize(d12, 3); d12[0] = 1; d12[1] = 4; d12[2] = 7;
    ResetLastError();
    r = ArrayInsert(d12, src, 6, 0, 1);
    out += "|" + (r ? "1" : "0") + Dump(d12) + ":" + IntegerToString(GetLastError());
    return out;
}
"#;
    assert_eq!(
        run_text(source, "Insert"),
        concat!(
            "1[1,2,3,4,7]5:0|1[1,2,3,4,7]5:0|1[1,3,4,7]4:0|1[1,4,7,2,3]5:0|",
            "1[1,2,3,4,7]5:0|0[1,4]:5052|1[1,2,3]:0|1[1,4,7]:0|",
            "0[1,4,7]:5052|1[1,4,7]:0|0[1,4,7]:5052|0[1,4,7]:5052|",
            "1[1,2,3,4,7]5:0|0[1,4,7]:5052|0[1,2,3]:4006|1[2,3]2:0|",
            "1[1,4,7]:0|0[1,4,7]:5052"
        )
    );
}

#[test]
fn array_sort_and_bsearch_follow_measured_ordering_and_nearest_miss() {
    let source = r#"
string DumpI(const int &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + IntegerToString(a[i]);
    return "[" + out + "]";
}
string DumpD(const double &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + DoubleToString(a[i], 4);
    return "[" + out + "]";
}
string DumpS(const string &a[])
{
    string out = "";
    for(int i = 0; i < ArraySize(a); i++) out += (i > 0 ? "," : "") + a[i];
    return "[" + out + "]";
}
string Search()
{
    int a[] = {1, 2, 2, 2, 3, 5};
    string out = IntegerToString(ArrayBsearch(a, 2)) + "|" + IntegerToString(ArrayBsearch(a, 3))
        + "|" + IntegerToString(ArrayBsearch(a, 0)) + "|" + IntegerToString(ArrayBsearch(a, 6));
    int all[] = {2, 2, 2};
    out += "|" + IntegerToString(ArrayBsearch(all, 2));
    int single[] = {7};
    out += "|" + IntegerToString(ArrayBsearch(single, 7)) + IntegerToString(ArrayBsearch(single, 1)) + IntegerToString(ArrayBsearch(single, 9));
    int empty[];
    out += "|" + IntegerToString(ArrayBsearch(empty, 1));
    double d[] = {-2.5, 0.0, 1.5, 3.0};
    double q[] = {-4.0, -2.5, -1.0, 0.0, 0.5, 1.5, 2.0, 2.5, 3.0, 4.0};
    for(int i = 0; i < ArraySize(q); i++) out += "|" + IntegerToString(ArrayBsearch(d, q[i]));
    int ints[] = {10, 20, 30};
    int qi[] = {5, 10, 15, 20, 25, 30, 35};
    for(int i = 0; i < ArraySize(qi); i++) out += "|" + IntegerToString(ArrayBsearch(ints, qi[i]));
    return out;
}
string Sort()
{
    int nums[] = {3, -1, 2, 2, 0};
    ResetLastError();
    bool r1 = ArraySort(nums);
    double d[] = {1.5, -2.0, 0.0, 10.5, -0.0};
    ResetLastError();
    bool r2 = ArraySort(d);
    string txt[] = {"b", "A", "a"};
    ResetLastError();
    bool r3 = ArraySort(txt);
    return (r1 ? "1" : "0") + DumpI(nums) + "|" + (r2 ? "1" : "0") + DumpD(d)
        + "|" + (r3 ? "1" : "0") + IntegerToString(GetLastError()) + DumpS(txt);
}
"#;
    assert_eq!(
        run_text(source, "Search"),
        "1|4|0|5|0|000|-1|0|0|1|1|1|2|2|3|3|3|0|0|0|1|2|2|2"
    );
    assert_eq!(
        run_text(source, "Sort"),
        "1[-1,0,2,2,3]|1[-2.0000,0.0000,-0.0000,1.5000,10.5000]|05054[b,A,a]"
    );
}

#[test]
fn array_sources_reject_measured_invalid_signatures_and_types() {
    let invalid_sources = [
        "int a[]; ArrayBsearch(a, 1, 0);",
        "int a[]; ArrayBsearch(a, 1, 0, 1);",
        "int a[]; ArrayRemove(a);",
        "int a[]; int b[]; ArrayInsert(a, b);",
        "int a[]; ArraySwap(a);",
        "int a[]; ArrayFill(a, 0, 1);",
        "int a[]; ArrayReverse(a, 0, 1, 2);",
        "string s[] = {\"a\"}; ArrayBsearch(s, \"a\");",
        "int a[]; string s[] = {\"a\"}; ArraySwap(a, s);",
        "int a[]; string s[] = {\"a\"}; ArrayInsert(a, s, 0, 0, 1);",
    ];
    for snippet in invalid_sources {
        let source = format!("void Bad() {{ {snippet} }}");
        let parsed = parse(&source, &ParseOptions::default());
        assert!(
            parsed.diagnostics.is_empty(),
            "{snippet}: {}",
            parsed.render_diagnostics()
        );
        let checked = parsed.check();
        assert!(
            !checked.is_ok(),
            "{snippet} should be rejected by the checker"
        );
    }
}
