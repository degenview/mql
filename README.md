# degenview-mql

A clean-room MQL5 indicator engine for [DegenView](https://github.com/degenview/degenview).
It runs MetaTrader's MQL5 custom indicators in DegenView with the values and drawings MT5
produces, inside a bounded interpreter that never touches the user's disk, network or broker
account.

Pure Rust: no UI, no database, no network, no ambient clock. The application supplies bars,
symbols, timeframes and a clock through a host trait and receives neutral outputs (plots, chart
objects, alerts, log lines).

## Status

Stage 0 — repository, CI and [design](docs/design.md). The engine stages (front end, scopes and
type checker, interpreter, indicator host, app integration, oracle/corpus, hardening) land as
stacked pull requests; see `docs/design.md` §15 for the stage list and §4 for the exact
supported/refused matrix.

Not yet published to crates.io; publication happens only when the maintainer says so.

## Supported subset

The current stage supports nothing yet at run time. The planned subset, with every supported,
refused and later construct and its reason, is in [docs/design.md](docs/design.md):

- **Stage 1–2:** preprocessor (`#define`, `#ifdef`/`#ifndef`/`#else`/`#endif`, `#include`,
  `#property`; `#import`/`#resource` refused with named diagnostics), lexer, parser with error
  recovery, scopes and spans, type checker.
- **Stage 3–4:** bounded interpreter for the MQL5 type system and core builtins; indicator
  host (`OnInit`/`OnCalculate`/`OnDeinit`, buffers, `DRAW_*`, `PlotIndex*`, series functions,
  built-in indicator handles and `iCustom`).
- **Stage 5:** chart objects mapped to DegenView drawings and app integration.
- **Stage 8 (separate effort):** Expert Advisors and MQL4.

Sandbox refusals (`#import`, file I/O, network, resources, blocking/system calls, trading in
indicators) and their diagnostic families are listed in `docs/design.md` §13. Features a script
uses but this engine does not support fail with a named diagnostic at compile or run time —
never silently.

## Known differences

[Known differences](docs/known-differences.md) lists measured places where MT5 behaves
differently from this engine (or where our subset intentionally differs). It is empty in stage
0; entries are added with the date, MT5 build, symbol and timeframe of the measurement.

## Oracle

MT5 is the oracle. The harness and its original helper scripts (`ExportBars.mq5`,
`DumpBuffers.mq5`, `DumpObjects.mq5`, `PlotStyle.mq5`, `Shot.mq5`) live in `oracle/` and run on
the Windows VM with MetaTrader 5 and MetaEditor. MT5-measured expectations are checked in as
fixtures so CI runs the regression without MT5. Details: [docs/design.md](docs/design.md) §12.
Corpus scripts in `corpus/` are original code; community scripts are never committed — they are
cached outside git and pointed to by `MQL_CORPUS_DIR`.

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
