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
| Predetermined identifiers: `Point` | `struct Point` is rejected with error 282 "identifier already used" | Stage 1 parser accepts the name; stage 2 resolves names | MetaEditor 5.0.0.6416, 2026-12-23, conformance script | Stage 2 name resolution must reject predefined identifiers the way MetaEditor does |
| Incomplete hex literal (`0x`) | Accepted with warning 36 ("hexadecimal constant is incomplete - 0 assumed"), value 0 | Accepted with warning `MQL1005`, value 0 | MetaEditor 5.0.0.6416, 2026-12-23 | Matches accept/reject and value; diagnostic text is our own wording |
| `#if` / `#elif` / `defined` | Rejected: error 109 "invalid preprocessor command" (plus follow-on syntax errors) | Refused with `MQL1002` | MetaEditor 5.0.0.6416, 2026-12-23, conformance script `unsupported_if_directive.mq5` | Matches: only `#ifdef`/`#ifndef`/`#else`/`#endif` exist |
