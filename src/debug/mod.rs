//! A source-level debugger for MQL5 indicators. See `docs/debugger.md`.
//!
//! The interpreter stays the one interpreter: an [`Interpreter`](crate::runtime::Interpreter) may
//! carry a [`DebugRuntime`], which it consults before each statement and around each function call.
//! Without one, none of this runs. Everything here is pure engine code with no UI types.

mod breakpoints;
mod commands;
mod evaluate;
mod expression;
mod frames;
mod inspect;
mod runtime;
mod session;
mod source_map;
mod state;
mod stepping;

#[cfg(test)]
mod tests;

pub use breakpoints::{
    BreakpointSpec, BreakpointState, BreakpointStatus, HitRule, compile as compile_breakpoints,
};
pub use commands::{DebugCommand, Resume};
pub use expression::{DebugExpression, Template, parse as parse_expression};
pub use frames::{FrameInfo, FrameKind, Location};
pub use inspect::{Group, PAGE_LIMIT, Page, ValueRef, Variable, VariableGroup, Watched};
pub use runtime::{
    DebugControl, DebugLog, DebugOptions, DebugRuntime, Debugger, LogLevel, Stop, StopReason,
    StopView,
};
pub use session::{
    DebugConfig, DebugEvent, DebugInput, DebugSession, Outcome, PausedSnapshot, StartError,
    WatchRow,
};
pub use source_map::{DeclarationKind, Executable, LineResolution, NotExecutable, SourceMap};
pub use state::DebugState;
