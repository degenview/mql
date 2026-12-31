# degenview-mql

A clean-room MQL5 indicator engine for [DegenView](https://github.com/degenview/degenview).
It runs MetaTrader's MQL5 custom indicators in DegenView with the values and drawings MT5
produces, inside a bounded interpreter that never touches the user's disk, network or broker
account.

Pure Rust: no UI, no database, no network, no ambient clock. The application supplies bars,
symbols, timeframes and a clock through a host trait and receives neutral outputs (plots, chart
objects, alerts, log lines).

## Status

Stages 1–3 — front end, semantic analysis and interpreter core: preprocessor, lexer, parser,
diagnostics with recovery, pretty printer, symbol catalogue; separate span-keyed scope
resolution; type checker with implicit conversions, overloads, templates, references and
`const`, class access and operator overloading, function pointers, arrays and initializers,
enums, constant folding and approximate struct layouts; lowering to bound call/field targets
and a bounded deterministic interpreter (`Value`, arrays with series flag, structs, class
instances by handle with `new`/`delete` checks, function pointers, references, globals/static
locals, virtual dispatch, runtime limits and `MQL4xxx` diagnostics) with the stage 3 math,
string, conversion, array, date/time and Print/Alert/Comment built-ins. Fuzz/property tests
cover parsing, checking and lowering; MetaEditor compile-conformance covers syntax and semantic
accept/reject; original runtime probes on MetaTrader 5 build 6416 pinned numeric, formatting,
string, colour, array and date/time edges in `tests/oracle_runtime.rs` (measurements and probes
under `oracle/`). Stages 4–7 add the indicator host, chart objects, app-facing inputs/runtime state, the packed
oracle/corpus corpus and hardening. The crate is published to crates.io as `degenview-mql`;
DegenView pins the published version. See `docs/design.md` §15 and §4 for the supported/refused
matrix.

## Supported subset

Stages 1–3 provide preprocessing, parsing, scope resolution/type checking and a bounded
interpreter for the core MQL5 language. What is accepted and refused now, with every construct
and its reason, is in [docs/design.md](docs/design.md):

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
- **Stage 3 (done):** lowering and bounded interpreter core (`Interpreter`, `value`,
  `builtins`, `host`): numeric types and conversions, strings, colors, datetimes, arrays,
  structs, automatic class objects/references, function pointers, `new`/`delete`, references, overload
  calls, constructors and initializer lists, operator overloads, virtual method dispatch,
  globals/static locals, `GetLastError`/`ResetLastError`/`SetUserError`, limits (`MQL4008`
  instructions, `MQL4009` call depth), runtime errors (`MQL4001`–`MQL4011`), and the stage 3
  built-in families (math, string, conversion, array, date/time, Print/PrintFormat/Comment/
  Alert), with measured terminal oracle coverage for numeric/formatting/string/colour/array/
  date-time edges (`tests/oracle_runtime.rs`, `tests/timezone.rs`, `tests/array_extras.rs`,
  `tests/string_time.rs`, `tests/string_to_color.rs`, `tests/indicator_warmup.rs`,
  `tests/warnings.rs`, `tests/diagnostic_columns.rs`, `tests/format_mismatch.rs`, `tests/utf16_strings.rs`,
  `oracle/measurements/`);
  `Host::time_zone()` supplies local/DST/trade-server offsets and `Host::last_server_time_secs()`
  the stale server tick while calendar conversions remain wall-clock epoch fields.
- **Stage 4 (done):** indicator metadata extraction from
  `#property indicator_*`, host-supplied bars/symbol properties (`Host`), buffers and plots
  (`SetIndexBuffer`, `PlotIndexSet*`/`PlotIndexGetInteger`, `IndicatorSet*`), `OnInit`/
  `OnCalculate` (both signatures)/`OnDeinit` lifecycle (`Interpreter::run_on_init`,
  `run_on_calculate`, `run_on_deinit`, `IndicatorResult`/`IndicatorBuffer`; buffer values persist
  across incremental calls), declared input metadata (`IndicatorMetadata::input_definitions` with
  kinds, defaults, titles and groups), owned-host interpreters for worker threads, series/copy/symbol
  builtins (`Bars`, `SeriesInfoInteger`, `Copy*`, `iTime/Open/High/Low/Close`, `iBars`,
  `iBarShift`, `iHighest/iLowest`, `Symbol*`, `Digits`, `Period`, `Point`), and initial built-in
  indicator handles (`iMA`, `iRSI`, `iATR`, `iMACD`, `iBands`, `iStochastic`, `iADX`, `iCCI`,
  `iStdDev`, `iMomentum`, `iOBV`, `iVolumes`, `iSAR`, `CopyBuffer`, `BarsCalculated`,
  `IndicatorRelease`), plus `OnTimer`/`OnChartEvent` dispatch (`OnTimer`, `OnChartEvent`,
  `EventChartCustom` queue), date-range `CopyBuffer`, buffer resize protection,
  `SeriesInfoInteger`'s value and optional output overloads, and nested `iCustom` execution from
  host-supplied MQL source and include files. Indicator handles own their calculation
  specification and refresh at the first read of each entry, never serving failed refreshes;
  `iCustom` handles keep a persistent child instance and reset its cursor on history rewrites,
  including closed-bar corrections covered by `Host::history_revision` or closed-bar
  fingerprints, while rolling windows retain their retained-bar cursor; applied-price
  indicator handles resolve dependencies. `CopyBuffer` reads borrow the host history, support
  forward-shifted negative offsets, binary-search datetime starts and reserve the exact
  selected range once for both charging and copying; `PrintFormat` enforces its output
  allowance while formatting and queued outputs count against the instance memory cap.
  Event handler signatures are checked (`MQL3034`). Per-call
  instruction/deadline budgets and the per-instance memory cap are shared with native work and
  nested `iCustom` runs. The original `SmaSample` indicator matches
  MetaTrader 5 buffers on exported EURUSD H1 and GBPUSD H4 fixtures
  (`oracle/measurements/indicator_sma_*.csv`), and the built-in indicator handles are pinned to
  an exported MT5 EURUSD H1 fixture (`oracle/measurements/builtin_eurusd_h1.csv`) in
  `tests/indicator.rs`; short-history warm-up and `EMPTY_VALUE` bars are pinned to custom-symbol
  MT5 fixtures in `tests/indicator_warmup.rs`, including MACD's SMA signal and `iSAR`'s
  short-history initialization; `CopySeries` copies the selected `MqlRates` fields in struct order.
- **Stage 5 (done):** neutral chart-object state
  (`ObjectCreate`, `ObjectDelete`, `ObjectFind`, `ObjectName`, `ObjectsTotal`,
  `ObjectsDeleteAll`, `ObjectMove`, `ObjectSet/GetInteger/Double/String`,
  `ObjectGetTimeByValue`/`ObjectGetValueByTime`), chart properties and redraws
  (`ChartID`, `ChartRedraw`, `ChartWindowFind`, `ChartIndicatorsTotal/Name/Get/Add/Delete`,
  `ChartGet/SetInteger/Double/String`), exposed through
  `Interpreter::chart_objects()`/`chart_state()` and chart output events; unmapped
  object types/properties emit named `MQL7xxx` warning outputs with a neutral fallback.
  Object interpolation follows the measured bar-grid contract (channels, Fibo/Gann line 0,
  rays, raw endpoint times and 4101/4204/4205 last errors pinned in `tests/chart_interpolation.rs`);
  `OBJ_REGRESSION`/`OBJ_STDDEVCHANNEL` three-line fits, `OBJ_TRENDBYANGLE`/`OBJ_ARROWED_LINE`
  geometry and angle properties are pinned in `tests/chart_lines.rs` from `ChartLinesProbe.mq5`. DegenView
  maps the neutral state to its drawings and runs the crate in its Studio, chart host, MCP tools
  and iCloud sync; paired MT5-vs-DegenView EURUSD H1 screenshots are in `oracle/screenshots/`
  (2026-12-24).
- **Stages 6–7 (done):** oracle fixtures, corpus and hardening tests cover the original
  indicators and builtins, bounds, fuzzing and deterministic stress runs. Community scripts stay
  out of git: set `MQL_CORPUS_DIR` to scan them and `MQL_CORPUS_REPORT` to write a JSON report.
- **Debugger and profiler (after stage 7):** `degenview_mql::debug` and
  `degenview_mql::profile` provide engine-native source debugging and statement-level profiling:
  validated breakpoints/conditions/logpoints/hit rules, stepping, call stack, variables and
  expansion, read-only watches and console evaluation, runtime-error stops, log capture, region
  timing and per-line/function reports. See [docs/debugger.md](docs/debugger.md) and
  [docs/profiler.md](docs/profiler.md).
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

The stage 3 runtime probes and measured outputs live in `oracle/probes/` and
`oracle/measurements/`; `oracle/README.md` lists what each probe measured on build 6416.
Corpus scripts, fixture coverage and the current corpus report are in
[`corpus/README.md`](corpus/README.md); Stage 7 hardening covers named bounds errors, memory and
instruction limits and a deterministic 500-bar indicator stress run (`tests/hardening.rs`). Set `MQL_CORPUS_DIR` to a folder of community `.mq5`
scripts to run the env-gated parse/check/lower scan (`tests/community_corpus.rs`); community
sources are never committed.

The compile-conformance harness is `oracle/metaeditor-conformance.sh` (MetaEditor 5.0.0.6416
on the Windows VM): it runs `/compile` over the four `conformance/` corpus folders (48 scripts),
checks in the UTF-8 logs and `conformance/metaeditor.json`, and `cargo test` compares
MetaEditor's accept/reject and semantic error/warning locations (line and column) with the
front end and checker. Measured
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
