# Debugger

`degenview_mql::debug` is a source-level debugger for MQL5 indicators. It drives the same
tree-walking `Interpreter` as a normal run, stopping before statements and around user-function
calls. The engine supplies stops, stepping, variables, expansion, watches and read-only
evaluation; an application supplies a host and presents the events.

## Source map and breakpoints

`debug::SourceMap::build(&lowered, &source_map)` walks the checked AST and records every root-file
statement with its line, column, enclosing function and visible local names. It refuses lines that
hold no executable code:

- a blank line, comment, continuation or line past the end (`NoCode`);
- a function header (`FunctionHeader`);
- a global, input, class, enum, typedef or namespace declaration (`Declaration`).

`BreakpointSpec` is the saved shape: a one-based line, enabled flag, optional condition expression,
`HitRule` (`Always`, `Equals(n)`, `EveryNth(n)`, `GreaterThan(n)`) and optional logpoint message.
`compile_breakpoints` resolves lines against the map, parses conditions and `{expression}`
logpoint templates, and reports unresolved or invalid entries without installing them. Breakpoints
can be replaced while a script runs; hit counts of ids that remain carry over.

## Expressions

`debug::parse_expression` parses one MQL5 expression with the normal parser and accepts only
read-only forms: literals, names and fields, indexing, operators, ternaries, casts, `sizeof` and
read-only built-ins (`Math*` except random/seed, string reads/conversions, array reads, time/symbol
and chart/object getters). Assignments, increment/decrement, `new`, initializer lists, user
functions and methods, mutating array/string calls, indicators, drawing, logging, alerts, network,
files and trading are refused with a message. `Template` splits logpoint text from `{expression}`
parts and renders failed expressions as `‹error›` without stopping the script.

Watches, hover values and console evaluations use the same evaluator. It restores the random
state and last-error value after each evaluation and never writes script variables.

## Sessions and events

A `DebugSession` owns a thread running one `OnInit` pass and one `OnCalculate(0)` pass over a frozen
host. It owns its own `Interpreter`, so it shares no preview state, chart objects, alerts or orders.
Commands travel through a bounded channel:

| Command | Meaning |
| --- | --- |
| `Continue` | run to the next breakpoint, pause request, error or the end |
| `Pause` | stop at the next statement hook |
| `StepInto` | stop at the next statement, entering user functions |
| `StepOver` | stop at the next statement at the current call depth or shallower |
| `StepOut` | stop at the next statement in a caller |
| `Stop` | cancel the run |
| `Restart` | rejected at session level; the caller starts a new session |

`DebugState` is a pure state machine (`Idle`, `Preparing`, `Running`, `Pausing`, `Paused`,
`Stopping`, `Completed`, `Failed`) and `allows` answers exactly when a command is accepted.

Events are `Started`, `Paused(Box<PausedSnapshot>)`, `Variables`, `Expanded`, `Watches`,
`Evaluated`, `Stale`, `Logs(Vec<DebugLog>)` and `Finished { outcome, hits }`. A paused snapshot
carries the stop reason and location, the call stack, visible variables (Local, Global, Persistent
for static locals, Built-in predefined values), watches and hit counts. Every inspection request is
tagged with a token and the stop's generation; requests against an old stop answer `Stale`.

`ValueRef` names a value by stop generation, frame and a path (local/global/expression, array
element, field). Expansion reads one page at a time (`PAGE_LIMIT` rows), re-walks the path at the
same stop and reports `Stale` or `Gone` instead of reading a moved value. Arrays show size and
elements, structs/objects show fields, and objects report deleted instances.

Runtime errors stop once at the failing statement with the stack intact, using
`StopReason::Exception(Diagnostic)`; the stop is read-only. The session maps MQL diagnostics
directly; the application maps spans to editor positions. Script `Print`/`Alert`/`Comment`/warnings
and logpoint messages arrive as ordered `DebugLog` entries with optional source spans.

## Host contract

`DebugConfig` takes a `LoweredProgram`, the parse `SourceMap`, a `Box<dyn Host + Send>`, limits,
input values (`DebugInput`) and optional initial breakpoints/watches. The host trait is the same one
the normal runtime uses (`now_ms`, `time_zone`/`last_server_time_secs`, symbol/period/digits/point,
bars for other timeframes, symbol properties and custom-indicator sources), so debugging sees
identical data to a chart run. The session wraps the host to add its cancellation flag and runs
the script in a bounded interpreter
(instruction limit, call depth, deadline through the host clock where supplied by the embedding).
