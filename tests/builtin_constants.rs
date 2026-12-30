//! Measured MQL5 built-in constant values (`BuiltinsConstantsProbe.mq5`, build 6416).

use degenview_mql::check::builtins::builtin_values;
use degenview_mql::check::const_eval::ConstValue;

#[test]
fn builtin_constant_probe_values_match_mt5() {
    let fixture = include_str!("../oracle/measurements/builtins_constants_probe.txt");
    let values = builtin_values();
    let map: std::collections::HashMap<_, _> = values
        .iter()
        .map(|(name, _, value)| (*name, value))
        .collect();
    let mut mismatches = Vec::new();
    let mut checked = 0usize;
    for line in fixture.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name == "local" {
            continue;
        }
        let expected: i128 = value.parse().expect("integer fixture value");
        checked += 1;
        match map.get(name) {
            Some(ConstValue::Int(actual)) if *actual == expected => {}
            Some(other) => mismatches.push(format!("{name}: ours {other:?} mt5 {expected}")),
            None => mismatches.push(format!("{name}: missing, mt5 {expected}")),
        }
    }
    assert!(checked > 200, "fixture should list the measured constants");
    assert!(
        mismatches.is_empty(),
        "builtin constant mismatches:\n{}",
        mismatches.join("\n")
    );
    for (name, expected) in [("VOLUME_TICK", 0i128), ("VOLUME_REAL", 1i128)] {
        match map.get(name) {
            Some(ConstValue::Int(actual)) if *actual == expected => {}
            Some(other) => panic!("{name}: ours {other:?} mt5 {expected}"),
            None => panic!("{name}: missing, mt5 {expected}"),
        }
    }
}
