# Oracle helpers

Original MQL5 helper scripts and harnesses that run on the Windows VM with MetaTrader 5 /
MetaEditor and measure the behaviour this crate must reproduce. All code here is original;
never copy MetaQuotes examples, documentation or `.mqh` sources into this repository.

## MetaEditor compile conformance (stages 1–2)

`metaeditor-conformance.sh` copies `conformance/valid`, `conformance/invalid`,
`conformance/semantic_valid` and `conformance/semantic_invalid` to the VM
(`C:\dv\mql\conformance`), runs `MetaEditor64.exe /compile` on each file, fetches the logs and
writes `conformance/metaeditor.json` plus UTF-8 log copies under `conformance/logs/`. The corpus
currently has 48 original scripts: 9 valid syntax, 14 invalid syntax, 6 semantic-valid (including
diagnostics/warnings cases) and 19 semantic-invalid. Rust tests check parser accept/reject on the
syntax folders, checker accept/reject on the semantic folders, first-error line/column
agreement for semantic errors, and warning line/column agreement on semantic-valid scripts.
Remaining warning gaps are listed in `docs/known-differences.md`.

Usage (from the repository root):

```sh
./oracle/metaeditor-conformance.sh
```

Defaults: VM `nico@192.168.64.7`, key `~/.ssh/kali_ed25519`, VM folder `C:/dv/mql`, lock file
`C:\dv\VM-LOCK.txt` (override with `MQL_VM_HOST`, `MQL_VM_KEY`, `MQL_VM_DIR`, `MQL_VM_LOCK`).
The script refuses to run while the lock exists, writes its own lock line `mql-conformance |
MetaEditor run | <UTC time>`, works only inside `C:\dv\mql`, and removes the lock on exit.
Never put real broker credentials on the VM; compilation needs no account.

### MetaEditor 5.0.0.6416 on the Windows VM (measured 2026-12-23)

- Path: `C:\Program Files\MetaTrader 5\MetaEditor64.exe` (terminal and tester 5.0.0.6416 beside
  it; portable data folders inside the install directory).
- Command line: `MetaEditor64.exe /compile:"<file.mq5>" /log:"<log path>"`. **Keep the quotes
  around both paths**; unquoted paths launched the GUI instead of compiling. In PowerShell use
  `Start-Process -Wait -PassThru -WindowStyle Hidden` (never `& $exe`, which returns before the
  editor finishes).
- `/s` performs a syntax-only check (no `.ex5` written). A full compile writes `.ex5` next to
  the `.mq5`.
- Logs are UTF-16 LE with BOM and CRLF. A good log ends with
  `Result: 0 errors, 0 warnings, ...`; `/s` logs use lowercase `result`. Diagnostics read
  `file(line,column) : error 149: ...`, `file(line,column) : warning 36: ...`.
- Exit code on build 6416 is counter-intuitive: `1` means success (0 errors, warnings allowed),
  `0` means compile errors or a missing source file (which writes no log). Parse the result
  line rather than trusting the exit code.
- `#if` / `#elif` are not MQL5 preprocessor commands: MetaEditor answers error 109 "invalid
  preprocessor command"; `#ifdef`/`#ifndef`/`#else`/`#endif` work.
- `int x = 0x;` is accepted with warning 36 ("hexadecimal constant is incomplete - 0 assumed")
  and value 0.
- `struct Point` is rejected with error 282 "identifier already used": `Point` is a predefined
  identifier in this build (our conformance script uses `SamplePoint`).
- No demo account or login is required to compile; terminal64.exe was never launched for these
  measurements.

The first compile after the VM idles can take ~10-35 s; later files take ~1-3 s. The conformance
run above recompiled the corpus in under a minute.

Language probes on the same build (2026-12-24) confirmed function-style primitive casts
(`int(x)`, `string(x)`), `(string)` casts from numbers, C math aliases (`pow`, `log`, `log10`,
`exp`, `sqrt`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `fabs`, `fmod`, `floor`,
`ceil`, `round`), two-dimensional arrays with comma indexing (`a[i, j]`) and array-reference
parameters (`double &a[][2]`). `oracle/probes/ChartConstants.mq5` measured the chart/object
constants in `oracle/measurements/chart_constants.txt` on the same build.
`oracle/probes/MathCastsProbe.mq5` measured the C math aliases, `MathArctan2`, primitive
function-style casts and numeric-to-string casting in `oracle/measurements/math_casts.txt`
(2026-12-25); `tests/oracle_runtime.rs` pins every line. `oracle/probes/RefusalConstants.mq5`
measured the file, account, position and deal constants used alongside refused functions in
`oracle/measurements/refusal_constants.txt` (2026-12-25).

`oracle/probes/PrecedenceWarningProbe.mq5`, `EmptyStatementProbe.mq5` and
`BadConditionProbe.mq5` measured MetaEditor warning 80 (operator precedence) and 69 (empty
controlled statement) on build 6416 on 2026-12-28. The fixtures contain every warning line and
column (`oracle/measurements/precedence_warning_probe.txt`, `empty_statement_probe.txt`,
`bad_condition_probe.txt`); `tests/warnings.rs` parses the same probes and compares warning
locations. Warning 80 covers unparenthesized `&&`/`||` changes (at the earlier operator) and
shifts mixed with arithmetic (at each shift); warning 69 covers direct empty `if` bodies
without `else` and recovery after an empty condition.

`oracle/probes/StringConversionProbe.mq5` measured the column of implicit string/number
conversion warnings (build 6416, 2026-12-28): on a string literal the warning starts at the
first character inside the quotes, including empty and escaped literals. The locations are in
`oracle/measurements/string_conversion_probe.txt` and pinned in `tests/diagnostic_columns.rs`.

### Semantic warnings and class-template instantiation (MetaEditor build 6416, 2026-12-30)

Original probes `SemanticWarningsProbe.mq5` through `SemanticWarningsProbe4.mq5`,
`ConversionWarningMatrixProbe.mq5`, `InvalidOperatorWarningsProbe.mq5` and
`TemplateInstantiationProbe.mq5` through `TemplateInstantiationProbe4.mq5` measured
MetaEditor warnings 39 (`expression not boolean`), 43 (`possible loss of data`), 44
(`truncation of constant`), 75 (shift count out of range), 89 (result of expression not used),
93/94 (implicit string/number conversion, including invalid operators and comparisons), 95
(`expression has no effect`), and class-template instantiation validation (unused templates
stay unchecked; concrete instantiations validate fields/method bodies, reports object-by-value
parameters, invalid operators, missing members, wrong arity and direct-initialization
constructors). The measured warning/error lists are in `oracle/measurements/*_probe*.txt`
(e.g. `semantic_warnings_probe*.txt`, `conversion_warning_matrix_probe.txt`,
`invalid_operator_warnings_probe.txt`, `template_instantiation_probe*.txt`) and are pinned in
`tests/warnings.rs`; template runtime construction is covered in `tests/runtime.rs`.

## Runtime probes (stage 3)

The stage 3 runtime oracle ran original `.mq5` probes on the logged-in MetaTrader 5 build 6416
terminal on the same Windows VM on 2026-12-23. Each probe is compiled with MetaEditor, copied to
`MQL5\Scripts`, attached to a chart from the Navigator, and writes `key=value` lines to
`MQL5\Files\numeric_probe.txt`; `Print`/`PrintFormat` lines land in the terminal journal
(`MQL5\logs\YYYYMMDD.log`). The VM lock protocol is the same as above; no orders or account
data are touched. Probe sources are in `oracle/probes/` (plus `oracle/NumericProbe.mq5`), outputs
in `oracle/measurements/` (`probe*.txt` and `journal_print_lines.txt`), and the regression tests
that pin the measured values are in `tests/oracle_runtime.rs`.

What the probes measured (MT5 build 6416):

- **Integer/number conversions:** casts truncate toward zero and wrap to target widths
  (`char(300)=44`, `(short)70000=4464`, `int` overflow wraps to `INT_MIN`), `uint/ulong` casts
  match, `MathRound` rounds ties away from zero.
- **`DoubleToString`:** fixed notation with half-away rounding and up to 16 decimals for
  non-negative digits; negative digits select scientific notation with half-even ties and an
  exponent formatted `e±NN`. `Print`/`%s` default formatting uses fixed notation for decimal
  exponents `[-6,16]`, scientific outside with a compact fixed fallback for values below `1e-6`
  that fit in 9 decimals, and keeps `.0` for integer-valued doubles; `-nan` keeps its sign.
- **`PrintFormat`/`StringFormat`:** C-style `%d/%i/%u/%x/%X/%o/%f/%e/%E/%g/%G/%s/%c`, flags
  `- 0 + space #`, width and precision, including `%g` significant-digit rules and truncating
  `%.Ns` strings. `FormatProbe.mq5`/`FormatProbe2.mq5` (2026-12-27) additionally measured `%p`,
  integer length modifiers (`l/ll/I/I32/I64/h`), NaN/Inf casing/signs/padding (including
  `-nan(ind)` from `MathSqrt(-1)`), `%#g`, unknown-specifier fallback and non-string `%s`.
  `FormatMismatchProbe.mq5` and `FormatArgTypesProbe.mq5` (2026-12-28, build 6416) measured
  mismatched argument types: integer/char specifiers read the raw 64-bit slot (IEEE-754 bits for
  floats, pointer bits for strings), float specifiers convert numeric slots with `ulong` read
  signed, and arrays/structs/objects-by-value/`NULL` fail to compile while class pointers and
  enums compile. Deterministic outputs are in
  `oracle/measurements/format_mismatch_probe.txt`, compile errors in
  `format_arg_types_probe.txt`, and the string-pointer relationship sample in
  `format_pointer_probe.txt` (`FormatPointerProbe.mq5` also captured the `PrintFormat` journal
  line in `format_printformat_probe.txt`). `tests/format_mismatch.rs` pins these results.
- **`NormalizeDouble`:** half-away decimal rounding with an `FLT_EPSILON` tolerance in the scaled
  domain (so `1.005` with 2 digits is `1.01`, while `0.00499999` stays `0` and
  `0.004999999` rounds to `0.01`); negative digits leave the value unchanged; zero drops sign.
- **Strings:** `StringToInteger` saturates at signed 64-bit bounds and accepts only a decimal
  prefix; `StringToDouble` accepts `.5`, `5.`, `1e2`, `0x10`, `nan`/`inf` with sign and
  saturates overflow to `inf`. `StringTrimLeft/Right` mutate the argument and return the removed
  character count, `StringToLower/Upper` mutate in place and return `bool`, `StringFill` fills
  the existing length, `StringSetCharacter` returns `int` `1/0`, `StringCompare` compares
  case-insensitively first and ranks lowercase before uppercase on case tie; measured string
  methods on `string` are `Length`, `Substr`, `Find`, `Replace`, `Split`, `TrimLeft`, `TrimRight`,
  `Init`, `Fill`, `Reserve`, `Compare` (unsupported guessed methods such as `Len`, `ToLower`,
  `Trim`, `Double` were rejected by MetaEditor). Array `.Size()` exists.
- **Colours:** all 140 measured `clr*` names/values and canonical names (aliases `clrCyan` ->
  `clrAqua`, `clrMagenta` -> `clrFuchsia`); `ColorToString` with `true` returns a canonical name
  when one exists, otherwise `R,G,B`; implicit colour-to-string and `Print` use the same.
  `StringToColor` accepts exact case-insensitive `clr*` names without surrounding whitespace.
  `ColorStringProbe.mq5` through `ColorStringProbe4.mq5` (2026-12-28, build 6416) measured the
  full parser: leading comma tokens with no ASCII digit are skipped; the first component scans to
  the first digit and reads a wrapping `0x` hex low byte or decimal saturating at `INT_MAX`; later
  components accept only a raw `0x`/`0X` prefix as hex (leading whitespace disables it), otherwise
  a signed decimal clamped to 32-bit bounds before taking the low byte; decimal prefixes stop at
  the first non-digit and signs are ignored only for the first component. Results are in
  `oracle/measurements/color_string_probe{,2,3,4}.txt` and pinned by `tests/string_to_color.rs`.
- **Arrays:** an array with a size or an initializer list is static (`ArrayIsDynamic=false`);
  only an uninitialized `T name[]` is dynamic. `ArrayResize` fails with `-1` and last error
  `4007` on static arrays and `4011` for a negative size; `ArraySetAsSeries` returns `false` on
  static arrays; `ArrayCopy` never grows static arrays but grows dynamic destinations from the
  requested offset; `ArrayFree` only clears dynamic arrays. `ArrayProbe.mq5` (2026-12-28)
  measured valid static/dynamic `ArrayFill`, `ArrayRemove`, `ArrayReverse`, `ArraySwap`,
  `ArrayInsert`, numeric sorting and search; `ArrayProbe2.mq5` measured invalid ranges/defaults,
  binary-search misses and string-array restrictions. `ArrayFill` is void and rejects a range
  past the array as a runtime out-of-range error (zero count is accepted); `ArrayRemove` and
  `ArrayReverse` default omitted count to `WHOLE_ARRAY`, failing with 5052 for bad start and
  4003 for zero/overlong count, with static remove shifting elements while leaving the fixed
  size and stale tail; `ArraySwap` only swaps two dynamic arrays' contents (preserving each
  array's series flag, otherwise false/4006); `ArrayInsert` copies a source slice
  `(dest, src, dst_index, src_index=0, count=rest)`, rejecting self with 4006 and bad ranges
  with 5052 while keeping static capacity; `ArraySort` returns false/5054 and leaves string
  arrays untouched; `ArrayBsearch` takes two arguments, rejects string arrays at compile time,
  returns the first duplicate on a hit and the nearest element on a miss. Fixtures:
  `oracle/measurements/array_probe*.txt`.
- **Date/time:** `TIME_DATE=1`, `TIME_MINUTES=2`, `TIME_SECONDS=4`; `TimeToString` defaults to
  flags 3 (`YYYY.MM.DD HH:MM`), flags 0 returns the epoch string, and flags compose date/time
  fields. Common `StringToTime` forms (`YYYY.MM.DD`, `YYYY/MM/DD`, `YYYY-MM-DD`, compact
  `YYYYMMDD`, optional `HH[:MM[:SS]]`) parse into wall-clock epoch fields; out-of-range
  month/day normalizes through calendar arithmetic, and time-only or unparseable non-empty input
  uses the local calendar date. `TimezoneProbe.mq5` (2026-12-27) ran under Windows zones Romance
  Standard Time (UTC+1), New Zealand Standard Time (UTC+13 DST), Pacific SA Standard Time
  (UTC-3 DST) and India Standard Time (UTC+5:30): `TimeToString`/`StringToTime`/`TimeToStruct`/
  `StructToTime` stayed wall-clock fields, `TimeLocal` was UTC plus the local offset,
  `TimeGMTOffset` was its negation, `TimeDaylightSavings` was the negated DST part,
  `TimeTradeServer` was current trade-server time (GMT in these probes) while `TimeCurrent` was
  the stale last tick, all four accepted an optional `MqlDateTime&`, and time-only/unparseable
  `StringToTime` used the local date across the UTC date boundary. Results are in
  `oracle/measurements/timezone_probe_*.txt`. `StringTimeProbe.mq5` (2026-12-28, Romance
  Standard Time, build 6416) measured 149 valid, partial and malformed `StringToTime` forms in
  `oracle/measurements/string_time_probe.txt`: overflow hours/minutes/seconds clamp to
  `23:59:59`, month/day clamp to at least 1 before calendar normalization, years clamp to
  1970–3000, `DD.MM` keeps the current local time-of-day, date parsing reads a leading prefix
  and only an immediately whitespace-separated time, and the residual parser quirks are listed
  in `docs/known-differences.md`.
- **Nonexistent names:** MetaEditor rejected `TimeDay`, `TimeDayOfWeek`, `TimeHour`,
  `TimeMinute`, `TimeMonth`, `TimeSeconds`, `TimeYear`, `TimeDayOfYear`,
  `PlotIndexGetDouble` and `PlotIndexGetString` as undeclared identifiers; they were removed
  from the catalogue.

Not measured by these probes (still in `docs/known-differences.md`): allocator-dependent
`StringBufferLen`, extreme `NormalizeDouble` digits beyond the common 0-8 range, and some
terminal-specific fatal runtime cases (see the 2026-12-30 runtime notes).

### UTF-16 strings and chart property applicability (MetaTrader 5 build 6416, 2026-12-30)

Original runtime probes `Utf16StringProbe.mq5` and `Utf16StringProbe2.mq5` measured UTF-16
code-unit string semantics: length/indexing/slicing/find/replace/split/format widths and
precision, surrogate-pair splitting and lone surrogates, embedded NUL/zero behaviours, destination
offset/count rules for `StringToShortArray`/`StringToCharArray` and terminator handling in
`ShortArrayToString`/`CharArrayToString`, CP1252/ANSI char-array bytes, ASCII-only trim set,
simple one-unit case mapping, and negative `StringSubstr` starts. Outputs are in
`oracle/measurements/utf16_string_probe.txt` and `utf16_string_probe2.txt`, pinned by
`tests/utf16_strings.rs`.

Original runtime probes `ChartPropertyApplicabilityProbe2.mq5` and
`ChartPropertyApplicabilityProbe3.mq5` measured the full 40-object-type x property applicability
matrix with `ObjectGetInteger` last errors, object defaults, `OBJPROP_TYPE` read-only set
behaviour, all object/property constant values (notably the measured `OBJPROP_ARROWCODE=1008` and
`OBJPROP_FILL=1031`), and arrow-code applicability/value changes for arrow types. Further probes
measured the remaining defaults and setter rules:

- `ChartObjectDefaultsProbe.mq5` — double/string/integer defaults and modifiers for all 40 object
  types: anchor point capacity and `OBJPROP_TIME`/`PRICE` fallbacks, level counts/values/texts,
  colors, widths/styles, font/font-size, sizes, arrow codes, background/border colors and
  alignment; output `oracle/measurements/chart_object_defaults_probe.txt`.
- `ChartObjectSetProbe.mq5` — `ObjectSetInteger/Double/String` success, last error and read-back
  across all types and properties, including ignored inapplicable sets, fixed arrow codes,
  `OBJPROP_TYPE` 4003 and TIME/PRICE anchor updates; output
  `oracle/measurements/chart_object_set_probe.txt`.
- `ChartObjectExtendedPropProbe.mq5` — applicability/defaults of `OBJPROP_ELLIPSE`, `DRAWLINES`,
  `PERIOD`, `XOFFSET`, `YOFFSET` and `ALIGN` across all types; output
  `oracle/measurements/chart_object_extended_probe.txt`.
- `ChartObjectLevelsProbe.mq5` — `OBJPROP_LEVELS` override changing the valid level-value/text
  range, and ignored out-of-range anchor/level setters; output
  `oracle/measurements/chart_object_levels_probe.txt`.

All four outputs are pinned by `tests/chart_objects.rs` together with the applicability matrix
and property-constant fixtures.

Further build-6416 probes measured object lifecycle/ordering and chart property functions:

- `ObjectLifecycleErrorsProbe.mq5` — object create/delete/find/name/total/delete-all/move/set/get
  error codes and return values, including missing objects, bad chart ids, invalid types/names
  and out-of-range positions; output `oracle/measurements/object_lifecycle_probe.txt`.
- `ObjectLifecycleFollowupProbe.mq5` — duplicate creation updating anchors in place while
  preserving type/properties, subwindow arguments, name lengths and move point indices; output
  `oracle/measurements/object_lifecycle_followup_probe.txt`.
- `ObjectNameOrderProbe.mq5` — 63-character object-name truncation, collision after truncation
  and alphabetical `ObjectName` order; output
  `oracle/measurements/object_name_order_probe.txt`.
- `ChartPropertyDefaultsProbe.mq5` — getter validity and defaults for property ids `0..=130`
  across integer/double/string getters, subwindow modifiers and bad chart ids; output
  `oracle/measurements/chart_property_defaults_probe.txt`.
- `ChartPropertySetProbe.mq5` — broad setter scan across property ids `0..=130` recording
  return values, errors and read-back; output
  `oracle/measurements/chart_property_set_probe.txt` (reference scan; state-dependent geometry
  lines are covered by the targeted probe).
- `ChartPropertyTargetedProbe.mq5` — isolated setter/restore behavior, wrong-kind setters,
  read-only/derived properties and boundary/invalid ids; output
  `oracle/measurements/chart_property_targeted_probe.txt`.
- `ChartExtraConstantsProbe.mq5` — `CHART_COMMENT=20`, `CHART_COLOR_BID=30`,
  `CHART_COLOR_ASK=31`, comment set/get and 3-argument/4-argument `ChartSetInteger(CHART_SCALE)`
  forms; output `oracle/measurements/chart_extra_constants_probe.txt`.

These fixtures are pinned by `tests/chart_objects.rs` (using a host that supplies the measured
chart window metrics and program name for `ChartGet*`).

### Series, symbol-info and indicator-handle errors (MetaTrader 5 build 6416, 2026-12-30)

Original runtime probes measured series/copy/symbol and indicator handle failure behavior:

- `SeriesErrorsProbe.mq5` — `Bars`, `SeriesInfoInteger`, `CopyRates`/`CopyTime`/`CopyOpen`/
  `CopyHigh`/`CopyLow`/`CopyClose`/`CopyTickVolume`/`CopyRealVolume`/`CopySpread`, `CopySeries`,
  `iTime`/`iClose`/`iOpen`/`iHigh`/`iLow`/`iVolume`/`iRealVolume`/`iSpread`, `iBarShift`,
  `iHighest`/`iLowest` and `SymbolInfo*` return values and last errors for missing symbols,
  invalid periods/properties, bad starts/counts and future times; output
  `oracle/measurements/series_errors_probe.txt`.
- `IndicatorHandleErrorsProbe.mq5` — built-in and custom handle creation validation (missing
  symbol, bad period, zero/negative indicator periods, missing custom indicator), invalid and
  released handles, `BarsCalculated`, `CopyBuffer` buffer/start/count failures and
  `IndicatorRelease`; output `oracle/measurements/indicator_handle_errors_probe.txt`.
- `SymbolPropertyProbe.mq5` — valid property ids for `SymbolInfoDouble`/`Integer`/`String` and
  `CopySeries` count/start edge cases; output `oracle/measurements/symbol_property_probe.txt`.

All three fixtures are pinned by `tests/series_errors.rs`.

### Plot properties and buffer-count warnings (MetaTrader 5 build 6416, 2026-12-30)

Original oracle indicators and compile probes measured plot metadata and property behavior:

- `oracle/indicators/PlotPropertiesProbe.mq5` + `oracle/probes/PlotPropertiesProbeRunner.mq5`
  — defaults for all 18 draw types, `PlotIndexGetInteger` errors, property setters and
  `EMPTY_VALUE`; output `oracle/measurements/plot_properties_probe.txt`.
- `PlotPropertiesProbe2.mq5` + `PlotPropertiesProbe2Runner.mq5` — explicit colour lists,
  `PLOT_COLOR_INDEXES`, label/empty setters, draw-type switching and modifier rules; output
  `oracle/measurements/plot_properties_probe2.txt`.
- `PlotPropertiesProbe3.mq5` + `PlotPropertiesProbe3Runner.mq5` — default empty colour list,
  colour-index resizing and arrow-default resets; output
  `oracle/measurements/plot_properties_probe3.txt`.
- `PlotBufferCountProbe1.mq5` .. `PlotBufferCountProbe6.mq5` — MetaEditor warning 48 around
  declared buffer count versus draw-style buffer requirements; output
  `oracle/measurements/plot_buffer_count_probe.txt`.

Pinned by `tests/plot_properties.rs`.

### Indicator `#property` directives and warnings (MetaTrader 5 build 6416, 2026-12-30)

Original compile probes measured which `#property` names MetaEditor accepts, rejects and warns
about, with exact source locations and file-level warning numbers:

- `PropertyDirectivesValidProbe.mq5` — accepted global, indicator scalar and indexed family
  directives; compiles with 0 errors/warnings.
- `PropertyDirectiveErrorsProbe.mq5` — unknown property names (error 288) and invalid indices
  (`indicator_levels`, `indicator_levelvalue`, zero/non-numeric indices, error 290).
- `PropertyWindowMissingProbe.mq5`, `PropertyWindowBothProbe.mq5`, `PropertyNoPlotsProbe.mq5` —
  warning 87 (implicit `indicator_chart_window`), warning 90 (conflicting window property
  skipped at second directive) and warning 50 (no indicator plot defined).
- `PropertyShowLabelsProbe.mq5` — `PLOT_SHOW_LABELS` undeclared (error 256).
- Output summary: `oracle/measurements/property_directives_probe.txt`; pinned by
  `tests/property_directives.rs`.

### Indicator properties and parameters (MetaTrader 5 build 6416, 2026-12-31)

Original runtime and compile probes measured `IndicatorSet*`, `IndicatorParameters` and `MqlParam`:

- `oracle/indicators/IndicatorSetProbe.mq5` + `IndicatorSetRunner.mq5` — setter return/error
  values in `OnInit` and `OnCalculate`, scalar and level properties, two- and three-argument
  forms, negative counts and invalid style/width values; output
  `oracle/measurements/indicator_set_probe.txt`.
- `oracle/indicators/IndicatorLevelsProbe.mq5` + `IndicatorLevelsRunner.mq5` — level-count
  resizing, clearing with zero/negative counts, valid/invalid level indices and flat setters;
  output `oracle/measurements/indicator_levels_probe.txt`.
- `oracle/probes/IndicatorSetScriptProbe.mq5` — `IndicatorSet*` outside an indicator reports
  `false` with last error `4014`; output `oracle/measurements/indicator_set_script_probe.txt`.
- `oracle/probes/IndicatorParametersProbe.mq5` + `oracle/indicators/IndicatorParamsTarget.mq5` —
  `IndicatorParameters` signature, `MqlParam` field values, custom/built-in/invalid/released
  handles, dynamic array resizing and default/pre-set sizes; output
  `oracle/measurements/indicator_parameters_probe.txt`.
- `oracle/probes/IndicatorParametersBuiltinsProbe.mq5` — parameter lists and type ids for every
  supported built-in handle; output `oracle/measurements/indicator_parameters_builtins_probe.txt`.
- `oracle/probes/IndicatorParametersExtraProbe.mq5` + `IndicatorParamsOne.mq5` — input
  overrides, extra `iCustom` arguments (`-1`/`4804` without consuming an id) and static-array
  fill behavior; output `oracle/measurements/indicator_parameters_extra_probe.txt`.
- `oracle/probes/IndicatorParametersTypesProbe.mq5` + `IndicatorParamsTypes.mq5` — remaining
  primitive input type mappings and `TYPE_*` constants; output
  `oracle/measurements/indicator_parameters_types_probe.txt`.
- `oracle/probes/MqlParamLayoutProbe.mq5` — `sizeof(MqlParam)` and its field sizes; output
  `oracle/measurements/mql_param_layout_probe.txt` (MT5's default `integer_value` is
  uninitialized stack data, so the default struct line is not pinned).
- `oracle/probes/IndicatorSetSignatureAcceptedProbe.mq5` and
  `IndicatorSetSignatureRejectedProbe.mq5` — accepted/rejected property setter pairs, arities,
  constant property arguments and `IndicatorParameters` array types; output
  `oracle/measurements/indicator_set_signature_probe.txt`.

All runtime and fixture comparisons are pinned by `tests/indicator_properties.rs`.

### Chart indicators and window lookup (MetaTrader 5 build 6416, 2026-12-31)

Original indicator and script probes measured the chart-indicator API on a live EURUSD H1 chart:

- `oracle/indicators/ChartIndicatorWindow.mq5`, `ChartIndicatorNamed.mq5`,
  `ChartIndicatorNamed2.mq5`, `ChartIndicatorSeparate.mq5`, `ChartIndicatorSepTwo.mq5` —
  compiled custom chart-window/separate-window indicators with default, explicit and duplicate
  short names.
- `oracle/probes/ChartIndicatorsProbe.mq5` — add/duplicate/invalid-handle behavior, subwindow
  creation, wrong symbol/timeframe handles, name/get/delete lookup and duplicate short-name
  deletion order; output `oracle/measurements/chart_indicators_probe.txt`.
- `oracle/probes/ChartIndicatorsProbe2.mq5` — separate-window naming and window teardown,
  `ChartWindowFind`, subwindow/index error codes, and the display-name table for all supported
  built-in handles; output `oracle/measurements/chart_indicators_probe2.txt`.
- `oracle/probes/ChartWindowFindProbe.mq5` — `ChartWindowFind` with zero/two arguments, main vs
  subwindow lookup, wrong chart and missing/wrong names; output
  `oracle/measurements/chart_window_find_probe.txt`.

All three runtime fixtures and the signature checks are pinned by `tests/chart_indicators.rs`.

## Buffers, objects and screenshots (stages 4-5)

Original helpers:

- `oracle/probes/ChartObjectProbe.mq5` — chart-object interpolation across bar grids, a weekend
  gap, channels, Fibo, rays, error codes and a future anchor; measured output is
  `oracle/measurements/chart_object_probe.txt` (EURUSD H1, build 6416, 2026-12-27). It measured
  that `ObjectGetValueByTime`/`ObjectGetTimeByValue` interpolate on whole chart bar positions
  rather than clock seconds: a query inside a bar holds that bar's value, a weekend query maps
  to the last bar before the gap, channel line 1 starts at anchor 2 with line 0's span, Fibo
  line 0 behaves as a line, exact anchor prices return raw anchor times, one-sided trend rays
  extend only their side, and failures return 0 with 4204 (time) or 4205 (value), or 4101 for
  a wrong chart id. Unsupported mapped shapes return those same object errors.
- `oracle/probes/ChartLinesProbe.mq5` — stable regression/standard-deviation channel geometry,
  channel time inversion, unaligned/reversed anchors, trend-by-angle and arrowed lines, angle
  normalisation and future anchors; measured output is
  `oracle/measurements/chart_lines_probe.txt` (EURUSD H1, build 6416, 2026-12-28). It measured
  that channel line 0 is the least-squares fit of closes over the bars containing the anchor
  range, line 1/2 are above/below the fit by the largest close residual (regression) or the
  population standard deviation of closes (standard deviation), reversed anchors expose the
  straight anchor line on ids 0–2, one-bar ranges fail with 4204/4205, and channel time-by-value
  returns bar times clipped to the raw anchor range. Trend-by-angle needs two anchors for a
  queryable line, honours rays, defaults `OBJPROP_ANGLE` to 90 and normalises it modulo 360,
  while arrowed lines ignore rays. Whole-hour future anchors extend on the bar grid; fractional
  future times are quantised through the chart's integer screen x pixels. MT5 also quantises
  channel half-widths to the chart's screen pixel height; the fixture records the probe chart's
  widths and the Rust tests pin the exact price-space statistics (within one screen pixel).
- `oracle/scripts/Shot.mq5` — fixed-size `ChartScreenShot` for paired visual comparison.
- `oracle/indicators/PairedEmas.mq5` — original three-EMA chart-window indicator used for paired
  screenshots; draws Fast/Slow/Trend EMA lines (12/26/50) in Aqua/Orange/Yellow.
- `oracle/scripts/PairedShot.mq5` — attaches `PairedEmas` to the active chart, removes other
  indicators, sets the view to the chart end and writes `MQL5/Files/paired_mt5.png` (1200×700).

### Remaining StringToTime, array-bound, constants and runtime probes (2026-12-30)

All on MetaTrader 5 / MetaEditor build 6416 on the same VM (2026-12-30, Romance Standard Time):

- `StringTimeProbe2.mq5`, `StringTimeProbe3.mq5`, `StringTimeProbe4.mq5` and
  `StringTimeProbe5.mq5` measured 478 additional `StringToTime` forms (79 + 34 + 228 + 137)
  across dot-separated times, whitespace tuples, low-year day-first decoding, two-digit years,
  compact digit lengths/leading zeroes, 32-bit saturation (`INT_MAX` -> 2160-11-24), time-only
  layouts and zero times. Outputs: `oracle/measurements/string_time_probe{2,3,4,5}.txt`;
  `tests/string_time.rs` pins all 627 forms from probes 1–5. The parser matches every case.
- `ConstArrayBoundsProbe.mq5` and `ConstArrayBoundsProbe2.mq5` compiled with MetaEditor:
  global/local/static `const` bounds, zero, negative, float and string bounds report error 203
  at the `[` column, while literals, expressions, enum members/expressions, macros, `sizeof`,
  casts and ternary constants compile. Diagnostics are in
  `oracle/measurements/const_array_bounds_probe.txt`; `tests/checker.rs` checks the locations and
  accepted forms.
- `BuiltinsConstantsProbe.mq5` measured 209 candidate constants (111 newly added to the
  engine, including chart/object/symbol/terminal/MQL/error properties); the 47 rejected
  candidate names were removed before the measured run.
  Output: `oracle/measurements/builtins_constants_probe.txt`; `tests/builtin_constants.rs`
  pins every value.
- `MoreBuiltinsProbe.mq5` measured `ChartSymbol`, `ChartPeriod` (unknown chart id gives `""`/`0`
  with last error 4101) and neutral dropped-object helpers; output:
  `oracle/measurements/more_builtins_probe.txt`, pinned by `tests/more_builtins.rs`.
- `RuntimeErrorArrayWrite.mq5` and `RuntimeErrorModZero.mq5` measured fatal/journalled runtime
  behavior and `BuiltinsConstantsProbe.mq5` measured accepted `ERR_*` constants; the
  non-existent `ERR_ARRAY_INDEX_OUT_OF_RANGE`/`ERR_DIVIDE_BY_ZERO`/`ERR_NO_ERROR` names and the
  observed `10 % 0` continuation are recorded in `oracle/measurements/runtime_error_probe.txt`.

### More built-in handles and chart/object probes (2026-12-30)

- `MoreBuiltinSignaturesProbe.mq5` and `FinalDetailsProbe.mq5` measured additional
  indicator-handle signatures, chart/text helper returns and edge errors, and volume constants.
  Results are in `oracle/measurements/more_signatures_probe.txt` and
  `final_details_probe.txt`: `VOLUME_TICK=0`, `VOLUME_REAL=1`; `TextSetFont` rejects an empty
  name; invalid chart ids give 4101 and bad subwindows/coordinates 4107;
  `ChartSetSymbolPeriod` accepts valid chart requests even for an unknown symbol (reported
  asynchronously).
- `MoreBuiltinWarmupProbe.mq5` exports a 60-bar custom-symbol history with 30 indicator buffers
  for `iEnvelopes`, `iRVI`, `iMFI`, `iFractals`, `iAlligator`, `iAO`, `iAC`, `iGator` (4
  buffers), `iBWMFI`, `iIchimoku` (5 buffers), `iOsMA`, `iForce`, `iAD`, `iBearsPower`,
  `iBullsPower`, `iChaikin` and `iVIDyA`. Output is
  `oracle/measurements/more_builtin_short60.csv` (with buffer counts in
  `more_builtin_probe_meta.txt`); `tests/more_indicators.rs` pins all 30 buffers against it.
  The fixture records per-buffer shifts/truncations (Alligator/Gator/Ichimoku/VIDyA), Gator
  color indexes, warm-up EMPTY bars and the measured formulas.

### Paired screenshot: EURUSD H1 (2026-12-24)

MetaTrader 5 build 6416 (MetaQuotes-Demo, EURUSD H1, 1200×700 chart-only shot) and DegenView
reading the same live MetaTrader 5 terminal feed with `PairedEmas.mq5` from the Scripts folder:

- MT5: `oracle/screenshots/paired_eurusd_h1_mt5.png`
- DegenView: `oracle/screenshots/paired_eurusd_h1_degenview.png`

Both screenshots show the same three EMAs over the same candles around 18–23 December 2026;
the user docs page shows the pair side by side. Other planned helpers (`ExportBars.mq5`,
`DumpBuffers.mq5`, `DumpObjects.mq5`, `PlotStyle.mq5`) were not needed for this pair and remain
future work.

### Visual QA screenshots: EURUSD H1 (2026-12-24)

Two original indicators exercise drawing paths not covered by `PairedEmas`:

- `oracle/indicators/VisualSuite.mq5` — `DRAW_COLOR_LINE`, `DRAW_LINE`, two `DRAW_ARROW`
  plots, automatic class global, and `OBJ_RECTANGLE`/`OBJ_TREND`/`OBJ_HLINE`/`OBJ_TEXT` chart
  objects.
- `oracle/indicators/VisualOscillator.mq5` — separate-window `DRAW_COLOR_HISTOGRAM`, signal
  line, levels and minimum/maximum.

Each was rendered on MetaTrader 5 build 6416 and in DegenView reading the same live terminal
feed; the paired chart-only screenshots are:

- `oracle/screenshots/visual_qa_suite_{mt5,degenview}.png`
- `oracle/screenshots/visual_qa_oscillator_{mt5,degenview}.png`

The same visual campaign also ran four out-of-tree community indicators (SuperTrend,
Williams Fractals, Traders Dynamic Index and MA-Candlesticks) against MetaTrader 5 and
DegenView; their sources and images are not kept in this repository. It exposed and fixed
engine issues around comma expressions, partial `CopyBuffer` writes into bound indicator
buffers, `NULL`/period-0 current-series handles, `PeriodSeconds`, indicator-buffer series-flag
persistence, and DegenView mapping of color palettes, `DRAW_FILLING` colors, arrow markers and
stale worker results.

## VM hygiene

- Coordinate through `C:\dv\VM-LOCK.txt`: check it before any build or GUI run, write
  `session | what | start UTC`, wait if another session's lock is recent (< 90 min), delete when
  done. Work only under `C:\dv\mql` (this project's folder); never delete other folders.
- Avoid Windows reserved file names (`con.*`, `nul.*`, `aux.*`).
- Disk free is about 9-10 GB; keep logs and `.ex5` files lean and clean build artifacts when no
  longer needed.

## Stage 4 probes (in progress)

`oracle/probes/Stage4Constants.mq5` and `ModeConstants.mq5` measured the MQL5 constant values on
build 6416 (`oracle/measurements/stage4_constants.txt`, `stage4_mode_constants.txt`). Notable
differences from the earlier catalogue: `PERIOD_H1..MN1` are `16385..49153`, `INIT_FAILED=1`,
`INIT_PARAMETERS_INCORRECT=32767`, `INIT_AGENT_NOT_SUITABLE=65535`, `INDICATOR_*` and `PLOT_*`
property ids differ from a sequential guess, `DRAW_SECTION=4`/`DRAW_HISTOGRAM=2`/`DRAW_ARROW=3`
are not sequential, `EMPTY_VALUE=DBL_MAX`, and `MODE_OPEN=0`, `MODE_LOW=1`, `MODE_HIGH=2`,
`MODE_CLOSE=3`, `MODE_VOLUME=4`, `MODE_SPREAD=6`, `MODE_REAL_VOLUME=7`. Nonexistent constants
(`SHRT_MIN`, `ERR_NO_ERROR`, `CHART_CHANGE`, `OBJ_POINT`, ...) were removed from the catalogue.

### Indicator buffer fixture

`oracle/indicators/SmaSample.mq5` is an original simple moving-average indicator used to measure
real `OnCalculate` buffer data. `oracle/scripts/DumpIndicator.mq5` loads it via `iCustom`, copies
bars and buffer values over the same positions, and writes `indicator_case.csv`; the measured
outputs are `oracle/measurements/indicator_sma_eurusd_h1.csv` (200 bars) and
`oracle/measurements/indicator_sma_gbpusd_h4.csv` (150 bars; same probe with GBPUSD/H4). The
Rust `tests/indicator.rs` runs the original MQL source through the engine and checks every
computed bar after the 14-bar warm-up against MT5 (tolerance 1e-6).

`oracle/scripts/DumpBuiltins.mq5` exports EURUSD H1 bars together with the buffer values of
the built-in indicator handles (`iMA` SMA/EMA/SMMA/LWMA, `iRSI`, `iATR`, `iStdDev`, `iMomentum`,
`iCCI`, `iBands`, `iMACD`, `iStochastic`, `iADX`, `iOBV`, `iVolumes`, `iSAR`) to
`oracle/measurements/builtin_eurusd_h1.csv` (re-measured 2026-12-24 over 200 bars from 14–24
December, now including `iWPR` and `iDeMarker`). `oracle/indicators/BuiltinHandles.mq5` is the
original test indicator that calls those handles and copies their buffers; `tests/indicator.rs`
compares every pinned buffer against the fixture (with warm-up/history tolerances for recursive
averages).

### Indicator warm-up fixtures (2026-12-28)

The 200-bar fixture is a slice of older MT5 history, so it cannot show what a handle returns on
a host history that starts at bar 0. `oracle/probes/BuiltinWarmupProbe.mq5` therefore exports
600 bars (`oracle/measurements/builtin_deep_eurusd_h1.csv`) and creates a custom symbol from the
last 60 bars as its complete history before copying the same handles
(`oracle/measurements/builtin_short60_eurusd_h1.csv`). `BuiltinWarmupProbe2.mq5` repeats the
60-bar custom-symbol measurement from a different slice (`builtin_short60_13_eurusd_h1.csv`);
`BuiltinSarWarmupProbe.mq5` creates a 30-bar custom symbol starting at EURUSD H1 bar 227 and
exports its SAR values (`builtin_sar_warmup_eurusd_h1.txt`). Measured on MetaTrader 5 build 6416,
EURUSD H1, 2026-12-28:

- Uncalculated bars read `EMPTY_VALUE` (`DBL_MAX`) from `CopyBuffer`: SMA/SMMA/LWMA, ATR, CCI,
  StdDev, Stochastic and Bands first fill at their window warm-up; EMA and ADX start at bar 0;
  RSI and Momentum start at `period`;
  MACD main at `slow - 1` and signal at `slow + signal - 2`; WPR/DeMarker at `period - 1`;
  `iVolumes` leaves history bar 0 empty.
- MACD's signal buffer is a simple moving average of the main line, not an EMA.
- OBV starts with the first history bar's tick volume; later bars add or subtract volume against
  the prior close.
- `iSAR` leaves bar 0 empty; direction is `close[1] >= close[0]`; SAR at bar 1 is bar 0's low
  (uptrend) or high (downtrend), the initial extreme point is bar 1's high/low, and the two-bar
  range clamp applies from bar 2.

`tests/indicator_warmup.rs` pins both 60-bar histories, the SAR fixture, and the 600-bar deep
history matching the 200-bar fixture from its first window bar (OBV by adjacent changes).
