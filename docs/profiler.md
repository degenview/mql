# Profiler

`degenview_mql::profile` measures where an MQL5 indicator spends time. It instruments the same
interpreter through statement and user-function hooks and produces a report that a Studio can draw
beside source lines, in a ranked list and as summary figures.

## Regions

`RegionTable::build(&lowered, &source_map)` creates one region per root-file executable statement
and one per function declaration:

- `Statement`: declaration, assignment, expression, `break`, `continue`, `return`, `delete`;
- `Loop`: `for`, `while`, `do…while` (its `blocks` entry is the first statement of the body for
  iteration counts);
- `Branch`: `if` and `switch` (each `blocks` entry is the first statement of a branch/arm);
- `Function`: a user function, method, constructor or destructor, keyed by its declaration offset.

Statements from included `.mqh` files are not mapped to root source lines; time spent in included
code stays part of the calling root statement, like library code.

## Measurement

`ProfileRuntime` keeps aggregate counters sized by the region table (executions, inclusive time,
exclusive/line time, slowest execution) and call-site counters. Each timed frame records its start
clock read and accumulates child end times, so exclusive time is exact subtraction rather than an
estimate. Recursive entries do not count a second inclusive execution; their elapsed time is kept
in line time so totals do not double-count.

Timing uses a `Clock` trait: `MonotonicClock` in production and tests can supply their own
`ClockSource`. `ProfileRuntime::new` calibrates the estimated per-statement and per-call measurement
costs; `with_clock` leaves them at zero for deterministic tests.

A `ProfileSession` runs the script once on a thread with its own `Interpreter` and frozen host.
`ProfileConfig` takes the lowered program, parse `SourceMap`, host, inputs, bar count, clock and
optional measured compile time. `progress` reports the bar count when finished; MQL5 scripts run
the whole series inside one `OnCalculate` call, so there is no per-bar progress while running.

Outcomes:

- `Complete`: `OnInit` succeeded and `OnCalculate` returned without error;
- `Partial(Cancelled)`: `cancel()` or `Stop` ended the run;
- `Partial(TimedOut)`: the interpreter's instruction/time limit was reached;
- `Partial(Failed(Diagnostic))`: the script failed; the report keeps what ran before the failure,
  and applications normally treat this as a failed profile rather than drawing it.

Cancelling sets the session cancellation flag, which the interpreter sees through the wrapped host;
dropping a session also requests cancellation.

## Report

`ProfileReport` contains the region table, `RegionStats` parallel to it, aggregated `CallSiteStats`
(by call offset and function region), `Summary` and `Completeness`. It provides derived views used
by UIs:

- `lines()` aggregates regions by starting line (time, line time, executions, slowest, kind and
  code-block range);
- `hottest_lines(limit)`, `hottest_function()`, `hottest_block()`;
- `iterations(region)` and `branch_executions(region)` derived from the first regions of blocks;
- `call_sites_of(function)` and `share(ns)`.

`Summary` carries bars, total time, attributed time (sum of exclusive line times), measured
executions, estimated profiler overhead, wait time (zero in the pure engine; hosts may meter waits),
clock resolution and calibration costs. `Summary::unattributed_ns` is total time minus attributed
time.

## Tests

Engine tests cover region tables, loop/branch counts, function calls, failure reports and input
overrides; the application tests cover the neutral report adapter, editor marks, staleness,
cancellation and the Profile drawer.
