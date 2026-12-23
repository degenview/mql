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
syntax folders, checker accept/reject on the semantic folders, first-error line agreement for
semantic errors, and warning-line agreement on semantic-valid scripts. Diagnostic column
differences and the syntax warnings not yet emitted are listed in `docs/known-differences.md`.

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

## Buffers, objects and screenshots (stages 4-5)

Planned original helpers (each lands with its stage and records the MT5 build it was measured
on):

- `ExportBars.mq5` — export a symbol/timeframe window as CSV for DegenView's custom data source.
- `DumpBuffers.mq5` — attach an indicator via `iCustom`, dump every buffer with `CopyBuffer`.
- `DumpObjects.mq5` — dump every chart object, its properties and anchor points.
- `PlotStyle.mq5` — dump plot/indicator properties as MT5 resolves them.
- `Shot.mq5` — fixed-size `ChartScreenShot` for paired visual comparison.

## VM hygiene

- Coordinate through `C:\dv\VM-LOCK.txt`: check it before any build or GUI run, write
  `session | what | start UTC`, wait if another session's lock is recent (< 90 min), delete when
  done. Work only under `C:\dv\mql` (this project's folder); never delete other folders.
- Avoid Windows reserved file names (`con.*`, `nul.*`, `aux.*`).
- Disk free is about 9-10 GB; keep logs and `.ex5` files lean and clean build artifacts when no
  longer needed.
