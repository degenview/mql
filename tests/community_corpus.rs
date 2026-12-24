//! Optional community corpus scan (never downloads or commits community scripts).
//! Set `MQL_CORPUS_DIR` to a folder of `.mq5` files; every file is parsed, checked and lowered
//! with the small limits so panics and runaway diagnostics fail the suite. If
//! `MQL_CORPUS_REPORT` names a path, a JSON report with parse/check/lower/run rates and failure
//! histograms is written there.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use degenview_mql::runtime::{Bar, Host};
use degenview_mql::{Interpreter, Limits, ParseOptions, lower, parse};

#[derive(Default)]
struct Tally {
    files: usize,
    parse_ok: usize,
    check_ok: usize,
    lower_ok: usize,
    indicators: usize,
    run_ok: usize,
    run_failed: usize,
    codes: BTreeMap<String, usize>,
}

struct CorpusHost {
    bars: Vec<Bar>,
}

impl Host for CorpusHost {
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
        (symbol == "EURUSD" && period == 16385).then_some(self.bars.as_slice())
    }
}

fn bars(count: usize) -> Vec<Bar> {
    (0..count)
        .map(|i| {
            let price = 1.05 + i as f64 * 0.0001;
            Bar {
                time: 1_700_000_000 + i as i64 * 3600,
                open: price,
                high: price + 0.0005,
                low: price - 0.0005,
                close: price + 0.0002,
                tick_volume: 100,
                real_volume: 0,
                spread: 2,
            }
        })
        .collect()
}

fn record_codes(diagnostics: &[degenview_mql::Diagnostic], tally: &mut Tally) {
    for diagnostic in diagnostics {
        if diagnostic.is_error() {
            *tally
                .codes
                .entry(diagnostic.code.id().to_owned())
                .or_default() += 1;
        }
    }
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "mq5") {
            files.push(path);
        }
    }
}

fn scan(files: &[PathBuf], tally: &mut Tally) {
    for path in files {
        let Ok(source) = fs::read_to_string(path) else {
            continue;
        };
        tally.files += 1;
        let options = ParseOptions {
            limits: Limits::default(),
            ..ParseOptions::default()
        };
        let parsed = parse(&source, &options);
        record_codes(&parsed.diagnostics, tally);
        assert!(parsed.diagnostics.len() < 2_000, "{path:?}");
        if parsed.is_ok() {
            tally.parse_ok += 1;
        }
        let checked = parsed.check();
        record_codes(&checked.diagnostics, tally);
        assert!(checked.diagnostics.len() < 2_000, "{path:?}");
        if checked.is_ok() {
            tally.check_ok += 1;
        }
        let lowered = lower(checked.program);
        tally.lower_ok += 1;
        if lowered.indicator.on_calculate.is_none() {
            continue;
        }
        tally.indicators += 1;
        let host = CorpusHost { bars: bars(60) };
        let mut interp = Interpreter::new(lowered, &host, Limits::default());
        let initialized = interp
            .run_on_init()
            .map(|code| code == 0)
            .unwrap_or_else(|error| {
                *tally.codes.entry(error.code.id().to_owned()).or_default() += 1;
                false
            });
        if !initialized {
            tally.run_failed += 1;
            continue;
        }
        match interp.run_on_calculate(0) {
            Ok(_) => tally.run_ok += 1,
            Err(error) => {
                tally.run_failed += 1;
                *tally.codes.entry(error.code.id().to_owned()).or_default() += 1;
            }
        }
    }
}

fn report(tally: &Tally) -> String {
    let codes: Vec<String> = tally
        .codes
        .iter()
        .map(|(code, count)| format!("\"{code}\":{count}"))
        .collect();
    format!(
        "{{\"files\":{},\"parse_ok\":{},\"check_ok\":{},\"lower_ok\":{},\"indicators\":{},\"run_ok\":{},\"run_failed\":{},\"codes\":{{{}}}}}",
        tally.files,
        tally.parse_ok,
        tally.check_ok,
        tally.lower_ok,
        tally.indicators,
        tally.run_ok,
        tally.run_failed,
        codes.join(",")
    )
}

#[test]
fn community_corpus_env_scans_without_panics() {
    let Ok(root) = std::env::var("MQL_CORPUS_DIR") else {
        return;
    };
    let path = Path::new(&root);
    assert!(path.is_dir(), "MQL_CORPUS_DIR is not a directory: {root}");
    let mut files = Vec::new();
    collect(path, &mut files);
    assert!(!files.is_empty(), "no .mq5 files found under {root}");
    let mut tally = Tally::default();
    scan(&files, &mut tally);
    let report = report(&tally);
    eprintln!("community corpus: {report}");
    if let Ok(out) = std::env::var("MQL_CORPUS_REPORT") {
        if let Some(parent) = Path::new(&out).parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(&out, format!("{report}\n")).expect("write community corpus report");
    }
}
