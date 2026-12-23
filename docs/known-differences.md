# Known differences from MetaTrader 5

Places where this engine behaves differently from MT5, or where our supported subset
intentionally differs. Each entry records the measured MT5 behaviour, the date, MT5 build,
symbol and timeframe, and the decision.

| Area | MT5 behaviour | Ours | Measured | Decision |
| --- | --- | --- | --- | --- |
| Sandbox: `#import` (DLL/EX5) | Supported at compile/load time | Refused at compile time (`MQL7001`) | Reference (2026-12-23); not run on MT5 | Intentional: scripts never load native code |
| Sandbox: file functions | Allowed in `MQL5\Files` / common folder | Refused (`MQL7002`) | Reference (2026-12-23) | Intentional: scripts never touch the disk |
| Sandbox: network (`WebRequest`, `Socket*`, `SendMail`, `SendFTP`, `SendNotification`) | Allowed for EAs/scripts under terminal permissions | Refused (`MQL7003`) | Reference (2026-12-23) | Intentional: scripts never reach the network |
| Sandbox: `#resource` | Supported | Refused (`MQL7005`) | Reference (2026-12-23) | Intentional: scripts cannot embed/read files |
| Sandbox: `#pragma` | Not documented; refused by this engine | Refused (`MQL7006`) | Reference silent (2026-12-23) | Stage 1 policy; measure if a corpus script needs it |
| Incomplete hex literal (`0x`) | Accepted with warning 36 ("hexadecimal constant is incomplete - 0 assumed"), value 0 | Accepted with warning `MQL1005`, value 0 | MetaEditor 5.0.0.6416, 2026-12-23 | Matches accept/reject and value; diagnostic text is our own wording |
| `#if` / `#elif` / `defined` | Rejected: error 109 "invalid preprocessor command" (plus follow-on syntax errors) | Refused with `MQL1002` | MetaEditor 5.0.0.6416, 2026-12-23, conformance script `unsupported_if_directive.mq5` | Matches: only `#ifdef`/`#ifndef`/`#else`/`#endif` exist |
| Semantic warnings 80/69 | Emits warning 80 for mixed `&&`/`||` precedence and 69 for an empty controlled statement after a bad condition | Not emitted | MetaEditor 5.0.0.6416, 2026-12-23 (`script_control_flow.mq5`, `bad_if.mq5`) | Documented gap: AST drops parentheses so precedence warning needs token-level tracking; empty-statement warning follows parser recovery. Accept/reject unaffected |
| Semantic diagnostic columns | Points at the operator or offending name on the error line | Same line, sometimes expression start or declarator name | MetaEditor 5.0.0.6416, 2026-12-23, semantic conformance corpus | First-error lines agree; columns are documented differences |
| Local array sized by global `const` | `const int Count = 4; ... int arr[Count];` rejected with error 203 "invalid index value" (enum-sized arrays accepted) | Constant-folds `Count` and accepts | MetaEditor 5.0.0.6416, 2026-12-23, `const_folding.mq5` before adjustment | Our constant folder also folds const variables; recorded as a permissive difference |
| Class template type parameters | Template classes compile; `T` is checked per instantiation? (not probed) | Accepted; `T` is a permissive placeholder inside the template, no per-instantiation validation yet | MetaEditor 5.0.0.6416, 2026-12-23, `class_template.mq5` | Stage 3/4 to revisit when templates are instantiated and executed |
| Stage 3 numeric/formatting edge cases | Unknown until MT5 runtime probe | Implemented with documented/Rust behavior | Oracle terminal run not yet available (2026-12-23) | Measure in MT5 oracle and pin fixtures (stage 3/6); includes `NormalizeDouble` rounding, `DoubleToString`/`Print` formats, `MathRound` ties, overflow and divide-by-zero diagnostics |
| Stage 3 built-in approximations | MQL5 documented signatures/returns | Implemented core forms; `StringSplit`/`PrintFormat` basic formats, `ArrayCopy` resizes destination as needed, `ColorToString`/`StringToColor` common forms, `TerminalInfo*`/`MQLInfo*` neutral | Reference only, 2026-12-23 | Refine against MT5 measurements and the stage 4 host; listed in design §13 |
| Stage 3 datetime zone | Terminal uses broker/server/local zones from terminal settings | Uses host clock as UTC (fixed test host) | Reference only, 2026-12-23 | Host supplies clock/zones in stage 4/5; measure helper functions in stage 6 |
