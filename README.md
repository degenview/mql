# degenview-mql

A clean-room MQL5 indicator engine for [DegenView](https://github.com/degenview/degenview).
It runs MetaTrader's MQL5 custom indicators in DegenView with the values and drawings MT5
produces, inside a bounded interpreter that never touches the user's disk, network or broker
account.

Pure Rust: no UI, no database, no network, no ambient clock. The application supplies bars,
symbols, timeframes and a clock through a host trait and receives neutral outputs (plots, chart
objects, alerts, log lines).

## Status

Stages 1–2 — front end and semantic analysis: preprocessor, lexer, parser, diagnostics with
recovery, pretty printer, symbol catalogue; separate span-keyed scope resolution; type checker
with implicit conversions, overloads, templates, references and `const`, class access and
operator overloading, function pointers, arrays and initializers, enums, constant folding and
approximate struct layouts. Fuzz/property tests cover the parser and checker; MetaEditor
compile-conformance covers syntax and semantic accept/reject. The remaining engine stages
(interpreter, indicator host, app integration, oracle/corpus, hardening) land as stacked pull
requests; see `docs/design.md` §15 and §4 for the supported/refused matrix.

Not yet published to crates.io; publication happens only when the maintainer says so.

## Supported subset

Stages 1–2 provide parsing, scope resolution and type checking only: no execution yet. What is
accepted and refused now, with every construct and its reason, is in
[docs/design.md](docs/design.md):

- **Stages 1–2 (done):** preprocessor (`#define` object/function macros with `##`, `#undef`,
  `#ifdef`/`#ifndef`/`#else`/`#endif`, `#include` through a host file resolver with source
  maps, `#property`; `#import`/`#resource`/`#pragma` and `#if`/`#elif` refused with named
  diagnostics), hand-written lexer, recursive-descent/Pratt parser with spans on every node,
  arena AST, error recovery yielding multiple diagnostics and a usable partial tree, pretty
  printer, stable diagnostic codes, symbol catalogue for the editor; span-keyed scope
  resolution (locals shadowing globals, parameters, class members/`this`, namespaces, enum
  constants), type checker (implicit conversions including measured string/number warnings,
  overload resolution, templates with explicit or deduced arguments, references/`const`,
  class inheritance/access/operator overloads, function pointers, arrays/initializers, enums,
  constant folding, approximate struct layouts).
- **Stage 3–4 (planned):** bounded interpreter for the MQL5 type
  system and core builtins; indicator host (`OnInit`/`OnCalculate`/`OnDeinit`, buffers,
  `DRAW_*`, `PlotIndex*`, series functions, built-in indicator handles and `iCustom`).
- **Stage 5 (planned):** chart objects mapped to DegenView drawings and app integration.
- **Stage 8 (separate effort):** Expert Advisors and MQL4.

Sandbox refusals (`#import`, file I/O, network, resources, blocking/system calls, trading in
indicators) and their diagnostic families are listed in `docs/design.md` §13. Features a script
uses but this engine does not support fail with a named diagnostic at compile or run time —
never silently.

## Known differences

[Known differences](docs/known-differences.md) lists measured places where MT5 behaves
differently from this engine (or where our subset intentionally differs), with date, MT5
build and the script that measured it.

## Oracle

MT5 is the oracle. The harness and its original helper scripts (`ExportBars.mq5`,
`DumpBuffers.mq5`, `DumpObjects.mq5`, `PlotStyle.mq5`, `Shot.mq5`) live in `oracle/` and run on
the Windows VM with MetaTrader 5 and MetaEditor. MT5-measured expectations are checked in as
fixtures so CI runs the regression without MT5. Details: [docs/design.md](docs/design.md) §12.
Corpus scripts in `corpus/` are original code; community scripts are never committed — they are
cached outside git and pointed to by `MQL_CORPUS_DIR`.

The compile-conformance harness is `oracle/metaeditor-conformance.sh` (MetaEditor 5.0.0.6416
on the Windows VM): it runs `/compile` over the four `conformance/` corpus folders (48 scripts),
checks in the UTF-8 logs and `conformance/metaeditor.json`, and `cargo test` compares
MetaEditor's accept/reject and error/warning lines with the front end and checker. Measured
MetaEditor CLI facts (quoting, `/s`, UTF-16 logs, exit code 1 = success) are in
`oracle/README.md`.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo deny check
```

Dependencies come from crates.io only; workflows pin every action to a commit; the crate denies
`unsafe`, `unwrap`, `expect`, panics, indexing and ignored results outside tests.

See [AGENTS.md](AGENTS.md) for the engineering rules and [SECURITY.md](SECURITY.md) for the
security model.

## License

GPL-3.0-only. See [LICENSE](LICENSE).
