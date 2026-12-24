# Corpus and reports

Original scripts and indicators used by the clean-room MQL5 engine tests. Community scripts are
never committed; set `MQL_CORPUS_DIR=/path/to/scripts` to make the env-gated test
`community_corpus_env_scans_without_panics` parse, check, lower and run indicator entry points for
every `.mq5` under that folder with `Limits::SMALL` (any panic fails the suite). Set
`MQL_CORPUS_REPORT=/path/report.json` to write parse/check/lower/run rates and error-code
histograms.

## Report (2026-12-24)

| Suite | Result |
| --- | --- |
| `corpus/valid/*.mq5` (original) | 4/4 parse + check + lower; indicators run in `tests/corpus_run.rs` |
| Community indicator sample, outside git (26 `.mq5`, five categories) | 26/26 parse, 26/26 check, 26/26 run `OnInit`/`OnCalculate` with default limits; details below |
| MetaEditor compile conformance (48 scripts) | accept/reject, semantic first-error lines and warning lines agree (`tests/conformance.rs`) |
| Stage 3 runtime oracle fixtures | 6/6 test groups pass (`tests/oracle_runtime.rs`) |
| Stage 4 indicator fixtures | EURUSD H1 (200 bars) and GBPUSD H4 (150 bars) original `SmaSample` match MT5; built-in indicator handle fixture matches MT5 for MA/RSI/ATR/StdDev/Momentum/CCI/Bands/MACD/Stochastic/ADX/OBV/Volumes (`tests/indicator.rs`) |
| Stage 5 neutral chart state | 4/4 tests (`tests/chart_objects.rs`) |
| Fuzz/property smoke | parse/check/lower never panics on arbitrary/token-soup/structured mutations (`tests/fuzz.rs`) |
| Stage 7 hardening | 4/4 bounds, memory/instruction limits and deterministic 500-bar indicator run (`tests/hardening.rs`) |

The 2026-12-24 community scan downloaded 22 public EarnForex MQL5 indicator repositories
(Apache-2.0, URLs and source paths recorded in the outside-git cache index) plus the four public
indicators used for visual QA (SuperTrend, Williams Fractals, Traders Dynamic Index,
MA-Candlesticks), covering moving averages, oscillators, volatility/channels, price action and
chart-object/label indicators. Six of the EarnForex files were UTF-16LE with a BOM and were decoded
to UTF-8 for the scan; three others had UTF-8 BOMs. Findings fixed in engine 0.1.7: UTF-8 BOM
skipping, `D'dd.mm.yyyy'` date literals, `TimeCurrent(MqlDateTime&)`, three-argument
`IndicatorSetDouble`, `ObjectsTotal`/`ObjectName` optional window/type arguments, missing ADX /
object / chart / colour constants, `clrNONE`, recognized-but-runtime-unsupported sound and chart
helpers, and built-in `iWPR` / `iDeMarker` handles.

MetaEditor 5.0.0.6416 compiled 24 of the 26 cleanly; one references an `#property icon` file
not present in its repository and one uses `Period` as an input name, which MetaEditor rejects and
our engine accepts. Known gaps and untested behaviours are in `../docs/known-differences.md`. The
test suite runs without MetaTrader; oracle fixtures live under `../oracle/measurements/`.
