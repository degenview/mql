use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use degenview_mql::{ParseOptions, parse};

fn collect_mq5(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read conformance dir") {
        let entry = entry.expect("entry");
        let path = entry.path();
        if path.is_dir() {
            collect_mq5(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "mq5") {
            out.push(path);
        }
    }
}

fn parse_file(path: &Path) -> degenview_mql::ParseResult {
    let source = fs::read_to_string(path).expect("read script");
    let name = path
        .strip_prefix(Path::new(env!("CARGO_MANIFEST_DIR")))
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    parse(
        &source,
        &ParseOptions {
            root_name: &name,
            ..ParseOptions::default()
        },
    )
}

#[test]
fn conformance_valid_scripts_have_no_parser_errors() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/valid");
    let mut files = Vec::new();
    collect_mq5(&dir, &mut files);
    files.sort();
    assert!(!files.is_empty());
    for path in files {
        let result = parse_file(&path);
        assert!(
            result.is_ok(),
            "{}: parser rejected valid script:\n{}",
            path.display(),
            result.render_diagnostics()
        );
    }
}

#[test]
fn conformance_invalid_scripts_are_rejected_by_parser() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/invalid");
    let mut files = Vec::new();
    collect_mq5(&dir, &mut files);
    files.sort();
    assert!(!files.is_empty());
    for path in files {
        let result = parse_file(&path);
        assert!(
            !result.is_ok(),
            "{}: parser accepted invalid script",
            path.display()
        );
    }
}

#[test]
fn metaeditor_agrees_with_parser_accept_reject() {
    let expected_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/metaeditor.json");
    if !expected_path.exists() {
        eprintln!("conformance/metaeditor.json not generated yet; run the oracle script");
        return;
    }
    let text = fs::read_to_string(&expected_path).expect("read metaeditor results");
    let value: serde_json::Value = serde_json::from_str(&text).expect("parse metaeditor results");
    let entries = value
        .get("files")
        .and_then(|files| files.as_array())
        .expect("files array");
    let mut seen: BTreeMap<String, bool> = BTreeMap::new();
    for entry in entries {
        let path = entry.get("path").and_then(|v| v.as_str()).expect("path");
        let accept = entry
            .get("accept")
            .and_then(|v| v.as_bool())
            .expect("accept bool");
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("conformance")
            .join(path);
        let result = parse_file(&file);
        assert!(result.is_ok() || result.errors().count() > 0, "{}", path);
        assert_eq!(
            result.is_ok(),
            accept,
            "{}: MetaEditor accept={accept}, parser diagnostics:\n{}",
            path,
            result.render_diagnostics()
        );
        assert_eq!(
            result.is_ok(),
            path.starts_with("valid/"),
            "{}: corpus folder disagrees with MetaEditor",
            path
        );
        seen.insert(path.to_owned(), accept);
    }
    let total = {
        let mut files = Vec::new();
        collect_mq5(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance"),
            &mut files,
        );
        files.len()
    };
    assert_eq!(
        seen.len(),
        total,
        "every conformance file must have a result"
    );
}
