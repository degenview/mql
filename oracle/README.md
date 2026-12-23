# Oracle helpers

Original MQL5 helper scripts that run in MetaTrader 5 on the Windows VM and measure the
behaviour this crate must reproduce. They are checked in as source; their CSV outputs and MT5
build/date metadata become fixtures (see `docs/design.md` §12).

- `ExportBars.mq5` — export a symbol/timeframe window as CSV for DegenView's custom data source.
- `DumpBuffers.mq5` — attach an indicator via `iCustom`, dump every buffer with `CopyBuffer`.
- `DumpObjects.mq5` — dump every chart object, its properties and anchor points.
- `PlotStyle.mq5` — dump plot/indicator properties as MT5 resolves them.
- `Shot.mq5` — fixed-size `ChartScreenShot` for paired visual comparison.

No files are here yet: each lands with its stage and records the MT5 build it was measured on.
