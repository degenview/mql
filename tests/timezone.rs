//! Timezone contract: MQL5 wall-clock date/time functions driven by host-supplied offsets.
//! Values and signs are pinned from original probes run on MetaTrader 5 build 6416
//! (oracle/probes/TimezoneProbe.mq5, oracle/measurements/timezone_probe_*.txt).

use degenview_mql::{
    FixedHost, Interpreter, Limits, ParseOptions, TimeZoneOffsets, Value, lower, parse,
};

fn run_text(source: &str, function: &str, host: &FixedHost) -> String {
    let parsed = parse(source, &ParseOptions::default());
    assert!(
        parsed.diagnostics.is_empty(),
        "{}",
        parsed.render_diagnostics()
    );
    let checked = parsed.check();
    assert!(checked.is_ok(), "{:?}", checked.diagnostics);
    let lowered = lower(checked.program);
    let mut interpreter = Interpreter::new(lowered, host, Limits::default());
    let result = interpreter
        .run(function, Vec::new())
        .unwrap_or_else(|error| panic!("{}: {}", error.code.id(), error.message));
    match result {
        Value::String(text) => text,
        other => panic!("expected string result, got {other:?}"),
    }
}

const CLOCKS: &str = r#"
string Clocks()
{
    MqlDateTime local_parts;
    MqlDateTime gmt_parts;
    MqlDateTime server_parts;
    MqlDateTime current_parts;
    datetime local = TimeLocal(local_parts);
    datetime gmt = TimeGMT(gmt_parts);
    datetime server = TimeTradeServer(server_parts);
    datetime current = TimeCurrent(current_parts);
    bool parts_ok = StructToTime(local_parts) == local
        && StructToTime(gmt_parts) == gmt
        && StructToTime(server_parts) == server
        && StructToTime(current_parts) == current;
    int offset = TimeGMTOffset();
    int dst = TimeDaylightSavings();
    return IntegerToString((long)local) + "|"
        + IntegerToString((long)gmt) + "|"
        + IntegerToString((long)server) + "|"
        + IntegerToString((long)current) + "|"
        + IntegerToString(offset) + "|"
        + IntegerToString(dst) + "|"
        + TimeToString(local, 7) + "|"
        + TimeToString(gmt, 7) + "|"
        + TimeToString(server, 7) + "|"
        + TimeToString(current, 7) + "|"
        + (parts_ok ? "1" : "0");
}
string Bare()
{
    return IntegerToString((long)TimeLocal()) + "|"
        + IntegerToString((long)TimeGMT()) + "|"
        + IntegerToString((long)TimeTradeServer()) + "|"
        + IntegerToString((long)TimeCurrent());
}
"#;

fn zone(local: i64, daylight: i64, server: i64) -> TimeZoneOffsets {
    TimeZoneOffsets {
        local_offset_secs: local,
        daylight_savings_secs: daylight,
        server_offset_secs: server,
    }
}

#[test]
fn timezone_offsets_and_optional_structs_match_measured_zones() {
    // New Zealand, 2026-12-27 20:06:34 UTC (local 2026-12-28 09:06:34, DST +1h).
    let new_zealand = FixedHost::new(1_798_401_994_000)
        .with_time_zone(zone(46_800, 3_600, 0))
        .with_last_server_time_secs(1_798_134_423);
    assert_eq!(
        run_text(CLOCKS, "Clocks", &new_zealand),
        "1798448794|1798401994|1798401994|1798134423|-46800|-3600|\
         2026.12.28 09:06:34|2026.12.27 20:06:34|2026.12.27 20:06:34|\
         2026.12.24 17:47:03|1"
    );
    assert_eq!(
        run_text(CLOCKS, "Bare", &new_zealand),
        "1798448794|1798401994|1798401994|1798134423"
    );

    // India, 2026-12-27 20:07:12 UTC (local next day at +05:30, no DST).
    let india = FixedHost::new(1_798_402_032_000).with_time_zone(zone(19_800, 0, 0));
    assert_eq!(
        run_text(CLOCKS, "Clocks", &india),
        "1798421832|1798402032|1798402032|1798402032|-19800|0|\
         2026.12.28 01:37:12|2026.12.27 20:07:12|2026.12.27 20:07:12|\
         2026.12.27 20:07:12|1"
    );

    // Chile, 2026-12-27 20:04:33 UTC (local 17:04:33 at UTC-3, DST +1h).
    let chile = FixedHost::new(1_798_401_873_000).with_time_zone(zone(-10_800, 3_600, 0));
    assert_eq!(
        run_text(CLOCKS, "Clocks", &chile),
        "1798391073|1798401873|1798401873|1798401873|10800|-3600|\
         2026.12.27 17:04:33|2026.12.27 20:04:33|2026.12.27 20:04:33|\
         2026.12.27 20:04:33|1"
    );

    // Romance Standard Time, 2026-12-27 20:07:40 UTC (local +1h, no DST).
    let romance = FixedHost::new(1_798_402_060_000).with_time_zone(zone(3_600, 0, 0));
    assert_eq!(
        run_text(CLOCKS, "Clocks", &romance),
        "1798405660|1798402060|1798402060|1798402060|-3600|0|\
         2026.12.27 21:07:40|2026.12.27 20:07:40|2026.12.27 20:07:40|\
         2026.12.27 20:07:40|1"
    );

    // Local, GMT and trade server zones are independent; a stale last tick overrides only
    // TimeCurrent.
    let server = FixedHost::new(1_798_401_994_000)
        .with_time_zone(zone(3_600, 0, 7_200))
        .with_last_server_time_secs(1_798_134_423);
    assert_eq!(
        run_text(CLOCKS, "Clocks", &server),
        "1798405594|1798401994|1798409194|1798134423|-3600|0|\
         2026.12.27 21:06:34|2026.12.27 20:06:34|2026.12.27 22:06:34|\
         2026.12.24 17:47:03|1"
    );
}

#[test]
fn default_host_stays_utc_and_future_offsets_use_server_time() {
    let utc = FixedHost::new(1_798_401_994_000);
    assert_eq!(
        run_text(CLOCKS, "Clocks", &utc),
        "1798401994|1798401994|1798401994|1798401994|0|0|\
         2026.12.27 20:06:34|2026.12.27 20:06:34|2026.12.27 20:06:34|\
         2026.12.27 20:06:34|1"
    );
    let server = FixedHost::new(1_798_401_994_000).with_time_zone(zone(0, 0, 7_200));
    assert_eq!(
        run_text(CLOCKS, "Bare", &server),
        "1798401994|1798401994|1798409194|1798409194"
    );
}

#[test]
fn string_to_time_day_defaults_follow_the_local_calendar_date() {
    const PARSING: &str = r#"
string Parsing()
{
    return IntegerToString((long)StringToTime("11:30")) + "|"
        + IntegerToString((long)StringToTime("11:30:59")) + "|"
        + IntegerToString((long)StringToTime("not a date")) + "|"
        + IntegerToString((long)StringToTime("2026.12.23 11:30:59")) + "|"
        + IntegerToString((long)StringToTime("2026"));
}
"#;
    // Both zones are on 2026-12-28 locally while UTC is still 2026-12-27.
    let new_zealand = FixedHost::new(1_798_401_994_000).with_time_zone(zone(46_800, 3_600, 0));
    let india = FixedHost::new(1_798_402_032_000).with_time_zone(zone(19_800, 0, 0));
    let measured = "1798457400|1798457459|1798416000|1798025459|1798489560";
    assert_eq!(run_text(PARSING, "Parsing", &new_zealand), measured);
    assert_eq!(run_text(PARSING, "Parsing", &india), measured);

    // Chile and Romance were still on 2026-12-27 locally.
    let chile = FixedHost::new(1_798_401_873_000).with_time_zone(zone(-10_800, 3_600, 0));
    let romance = FixedHost::new(1_798_402_060_000).with_time_zone(zone(3_600, 0, 0));
    let same_day = "1798371000|1798371059|1798329600|1798025459|1798403160";
    assert_eq!(run_text(PARSING, "Parsing", &chile), same_day);
    assert_eq!(run_text(PARSING, "Parsing", &romance), same_day);
}

#[test]
fn calendar_conversions_remain_epoch_fields_in_every_zone() {
    const FIXED: &str = r#"
string Fixed()
{
    MqlDateTime parts;
    datetime stamp = D'2026.12.23 11:30:59';
    TimeToStruct(stamp, parts);
    return TimeToString(stamp, 7) + "|"
        + IntegerToString((long)StructToTime(parts)) + "|"
        + IntegerToString((long)StringToTime("2026.12.23 11:30:59")) + "|"
        + IntegerToString((long)stamp);
}
"#;
    let new_zealand = FixedHost::new(1_798_401_994_000).with_time_zone(zone(46_800, 3_600, 0));
    let chile = FixedHost::new(1_798_401_873_000).with_time_zone(zone(-10_800, 3_600, 0));
    let expected = "2026.12.23 11:30:59|1798025459|1798025459|1798025459";
    assert_eq!(run_text(FIXED, "Fixed", &new_zealand), expected);
    assert_eq!(run_text(FIXED, "Fixed", &chile), expected);
}

#[test]
fn timezone_builtins_are_catalogued() {
    for name in [
        "TimeCurrent",
        "TimeLocal",
        "TimeGMT",
        "TimeTradeServer",
        "TimeGMTOffset",
        "TimeDaylightSavings",
    ] {
        assert!(
            degenview_mql::BUILTIN_FUNCTIONS.contains(&name),
            "{name} missing from catalogue"
        );
    }
}
