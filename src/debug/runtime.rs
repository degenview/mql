//! The part of the debugger that lives inside an [`Interpreter`](crate::runtime::Interpreter) and
//! decides, statement by statement, whether the script stops.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::FileId;
use crate::diagnostic::Code;
use crate::runtime::interpreter::runtime_error;
use crate::runtime::value::Value;
use crate::runtime::{Interpreter, RuntimeOutput};
use crate::span::Span;

use super::breakpoints::{self, BreakpointSpec, CompiledBreakpoint};
use super::commands::Resume;
use super::evaluate;
use super::expression::DebugExpression;
use super::frames::{Frame, FrameInfo, Location};
use super::inspect::{self, Env, InspectError, Page, VariableGroup, Watched};
use super::source_map::SourceMap;
use super::stepping::StepMode;

/// Severity of a debugger log message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogLevel {
    Info,
    Warning,
}

/// One message written by a script or a logpoint during a debugging session.
#[derive(Clone, Debug, PartialEq)]
pub struct DebugLog {
    pub level: LogLevel,
    pub message: String,
    pub span: Option<Span>,
}

/// Why the script stopped.
#[derive(Clone, Debug, PartialEq)]
pub enum StopReason {
    /// The breakpoint with this id.
    Breakpoint(u64),
    /// A step command finished.
    Step,
    /// The user asked for a pause.
    Pause,
    /// The script failed. The stop is read-only: it cannot be continued past.
    Exception(crate::Diagnostic),
}

/// A stopped script, as told to the [`Debugger`].
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub reason: StopReason,
    /// The statement about to run; for an exception, the statement that failed.
    pub location: Option<Location>,
    /// Increases at every stop. Handles to the stopped script's values carry it and stop working
    /// once the script resumes.
    pub generation: u64,
    /// Number of frames on the debugger's stack.
    pub depth: usize,
    /// Something to tell the person: a breakpoint condition that could not be evaluated.
    pub notice: Option<String>,
}

/// Whoever is debugging: told when the script stops, and answers how it goes on.
pub trait Debugger: Send {
    fn stopped(&mut self, stop: &Stop, view: &mut StopView<'_, '_>) -> Resume;
}

/// A look at a stopped script. Everything it offers leaves the script as it was.
pub struct StopView<'a, 'h> {
    interp: &'a mut Interpreter<'h>,
    frames: &'a [Frame],
    map: &'a SourceMap,
    generation: u64,
    previous: &'a HashMap<String, String>,
    current: &'a mut HashMap<String, String>,
    pending_logs: &'a mut Vec<DebugLog>,
    hits: Vec<(u64, u64)>,
}

impl<'a, 'h> StopView<'a, 'h> {
    // Env borrows the interpreter and the debugger's frames for the length of one call.
    fn env(&mut self) -> Env<'_, 'h> {
        Env {
            interp: self.interp,
            map: self.map,
            frames: self.frames,
            generation: self.generation,
        }
    }

    /// The frames from the innermost call outwards.
    pub fn stack(&self) -> Vec<FrameInfo> {
        self.frames
            .iter()
            .enumerate()
            .rev()
            .map(|(index, frame)| Frame::of(index, frame))
            .collect()
    }

    /// The variables in scope in `frame` (an index from [`FrameInfo::index`]).
    pub fn variables(&mut self, frame: usize) -> Vec<VariableGroup> {
        let previous = self.previous;
        let groups = {
            let mut env = Env {
                interp: &mut *self.interp,
                map: self.map,
                frames: self.frames,
                generation: self.generation,
            };
            inspect::variables(&mut env, frame, previous)
        };
        if frame + 1 == self.frames.len() {
            for variable in groups.iter().flat_map(|group| &group.variables) {
                if variable.assigned {
                    self.current
                        .insert(variable.name.clone(), variable.full.clone());
                }
            }
        }
        groups
    }

    /// Rows `start..` of what `reference` holds.
    pub fn expand(
        &mut self,
        reference: &inspect::ValueRef,
        start: usize,
        limit: usize,
    ) -> Result<Page, InspectError> {
        let mut env = self.env();
        inspect::expand(&mut env, reference, start, limit)
    }

    /// Evaluates a checked expression in `frame`.
    pub fn watch(&mut self, frame: usize, expression: &DebugExpression) -> Watched {
        let mut env = self.env();
        inspect::watch(&mut env, frame, expression)
    }

    /// The script's and logpoints' messages written since the last time this was asked.
    pub fn take_logs(&mut self) -> Vec<DebugLog> {
        let mut logs = std::mem::take(self.pending_logs);
        let outputs = self.interp.debug_outputs_take();
        logs.extend(logs_from_outputs(outputs));
        logs
    }

    /// How many times each breakpoint has acted, by id.
    pub fn hit_counts(&self) -> &[(u64, u64)] {
        &self.hits
    }
}

pub(crate) fn logs_from_outputs(outputs: Vec<RuntimeOutput>) -> Vec<DebugLog> {
    let mut logs = Vec::new();
    for output in outputs {
        match output {
            RuntimeOutput::Print(message) | RuntimeOutput::Comment(message) => {
                logs.push(DebugLog {
                    level: LogLevel::Info,
                    message,
                    span: None,
                });
            }
            RuntimeOutput::Alert(message) => logs.push(DebugLog {
                level: LogLevel::Warning,
                message: format!("Alert: {message}"),
                span: None,
            }),
            RuntimeOutput::Warning(diagnostic) => logs.push(DebugLog {
                level: LogLevel::Warning,
                message: diagnostic.message,
                span: Some(diagnostic.span),
            }),
            RuntimeOutput::ChartRedraw
            | RuntimeOutput::ChartObjectChanged(_)
            | RuntimeOutput::ChartObjectDeleted(_) => {}
        }
    }
    logs
}

#[derive(Debug, Default)]
struct Shared {
    pause: AtomicBool,
    breakpoints_changed: AtomicBool,
    breakpoints: Mutex<Vec<BreakpointSpec>>,
    hits: Mutex<Vec<(u64, u64)>>,
}

/// The handle the person's side keeps: requests that take effect at the next statement, and what
/// the session has counted.
#[derive(Clone, Debug, Default)]
pub struct DebugControl {
    shared: Arc<Shared>,
}

impl DebugControl {
    pub fn request_pause(&self) {
        self.shared.pause.store(true, Ordering::Release);
    }

    /// Replaces the breakpoints of a running session. Hit counts of breakpoints that keep their id
    /// carry over.
    pub fn set_breakpoints(&self, specs: Vec<BreakpointSpec>) {
        if let Ok(mut current) = self.shared.breakpoints.lock() {
            *current = specs;
        }
        self.shared
            .breakpoints_changed
            .store(true, Ordering::Release);
    }

    /// `(breakpoint id, hits)` as of the last stop or the end of the run.
    pub fn hit_counts(&self) -> Vec<(u64, u64)> {
        self.shared
            .hits
            .lock()
            .map(|hits| hits.clone())
            .unwrap_or_default()
    }

    fn take_pause(&self) -> bool {
        self.shared.pause.swap(false, Ordering::AcqRel)
    }

    fn clear_pause(&self) {
        self.shared.pause.store(false, Ordering::Release);
    }

    fn take_breakpoints(&self) -> Option<Vec<BreakpointSpec>> {
        if self
            .shared
            .breakpoints_changed
            .swap(false, Ordering::AcqRel)
        {
            self.shared
                .breakpoints
                .lock()
                .ok()
                .map(|specs| specs.clone())
        } else {
            None
        }
    }

    fn publish_hits(&self, hits: Vec<(u64, u64)>) {
        if let Ok(mut current) = self.shared.hits.lock() {
            *current = hits;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DebugOptions {
    /// Stop at the first statement instead of running to the first breakpoint.
    pub stop_on_entry: bool,
    pub breakpoints: Vec<BreakpointSpec>,
}

pub struct DebugRuntime {
    map: Arc<SourceMap>,
    debugger: Box<dyn Debugger>,
    control: DebugControl,
    frames: Vec<Frame>,
    step: StepMode,
    /// Sorted by statement.
    breakpoints: Vec<CompiledBreakpoint>,
    generation: u64,
    /// The debugger said stop: every later hook unwinds the script.
    terminated: bool,
    /// An error has been shown for the run unwinding now.
    error_reported: bool,
    previous: HashMap<String, String>,
    current: HashMap<String, String>,
    pending_logs: Vec<DebugLog>,
}

impl DebugRuntime {
    pub fn new(
        map: Arc<SourceMap>,
        debugger: Box<dyn Debugger>,
        control: DebugControl,
        options: DebugOptions,
    ) -> Self {
        let (breakpoints, _) = breakpoints::compile(&options.breakpoints, &map);
        Self {
            map,
            debugger,
            control,
            frames: Vec::new(),
            step: if options.stop_on_entry {
                StepMode::Into
            } else {
                StepMode::Run
            },
            breakpoints,
            generation: 0,
            terminated: false,
            error_reported: false,
            previous: HashMap::new(),
            current: HashMap::new(),
            pending_logs: Vec::new(),
        }
    }

    pub(crate) fn take_logs(&mut self) -> Vec<DebugLog> {
        std::mem::take(&mut self.pending_logs)
    }

    fn reload_breakpoints(&mut self, specs: &[BreakpointSpec]) {
        let (mut compiled, _) = breakpoints::compile(specs, &self.map);
        for breakpoint in &mut compiled {
            if let Some(old) = self.breakpoints.iter().find(|old| old.id == breakpoint.id) {
                breakpoint.hits = old.hits;
            }
        }
        self.breakpoints = compiled;
    }

    fn hit_counts(&self) -> Vec<(u64, u64)> {
        self.breakpoints
            .iter()
            .map(|breakpoint| (breakpoint.id, breakpoint.hits))
            .collect()
    }

    pub(crate) fn enter_function(
        &mut self,
        interp: &mut Interpreter<'_>,
        id: crate::check::types::FunctionId,
        span: Span,
    ) {
        let label = self.map.function_label(id);
        let call_site = (span != Span::dummy()).then_some(span);
        let _ = interp;
        self.frames.push(Frame {
            kind: super::frames::FrameKind::Function(label.clone()),
            label,
            call_site,
            location: None,
        });
    }

    pub(crate) fn leave_function(&mut self, _interp: &mut Interpreter<'_>) {
        self.frames.pop();
    }

    pub(crate) fn before_statement(
        &mut self,
        interp: &mut Interpreter<'_>,
        span: Span,
    ) -> Result<(), crate::Diagnostic> {
        if self.terminated {
            return Err(cancelled(span));
        }
        if span.file != FileId::ROOT {
            return Ok(());
        }
        let offset = span.start as usize;
        let Some(location) = self.map.at(offset).map(|executable| Location {
            line: executable.line,
            column: executable.column,
            offset: span.start,
        }) else {
            return Ok(());
        };
        if let Some(specs) = self.control.take_breakpoints() {
            self.reload_breakpoints(&specs);
        }
        if let Some(frame) = self.frames.last_mut() {
            frame.location = Some(location);
        }
        let top = self.frames.len().saturating_sub(1);
        let depth = self.frames.len();
        let mut notice = None;
        let mut reason = None;
        let first = self
            .breakpoints
            .partition_point(|breakpoint| breakpoint.offset < offset);
        let mut index = first;
        while index < self.breakpoints.len()
            && self
                .breakpoints
                .get(index)
                .is_some_and(|b| b.offset == offset)
        {
            if let Some((id, note)) = self.check_breakpoint(interp, span, top, index)
                && reason.is_none()
            {
                reason = Some(StopReason::Breakpoint(id));
                notice = note;
            }
            index += 1;
        }
        let pause_requested = self.control.take_pause();
        if reason.is_none() && pause_requested {
            reason = Some(StopReason::Pause);
        }
        if reason.is_none() && self.step.stops(depth.max(1)) {
            reason = Some(StopReason::Step);
        }
        match reason {
            Some(reason) => self.stop(interp, reason, Some(location), notice),
            None => Ok(()),
        }
    }

    fn check_breakpoint(
        &mut self,
        interp: &mut Interpreter<'_>,
        span: Span,
        frame: usize,
        index: usize,
    ) -> Option<(u64, Option<String>)> {
        let breakpoint = self.breakpoints.get(index)?.clone();
        if !breakpoint.enabled {
            return None;
        }
        let is_logpoint = breakpoint.template.is_some();
        let mut note = None;
        if let Some(condition) = &breakpoint.condition {
            let value = {
                let mut env = Env {
                    interp,
                    map: &self.map,
                    frames: &self.frames,
                    generation: self.generation,
                };
                evaluate::evaluate(&mut env, frame, condition)
            };
            match value {
                Ok(value) => {
                    let holds = match value {
                        Value::Bool(flag) => flag,
                        Value::Null => false,
                        other => other.as_f64().is_some_and(|number| number != 0.0),
                    };
                    if !holds {
                        return None;
                    }
                }
                Err(error) if is_logpoint => {
                    self.pending_logs.push(DebugLog {
                        level: LogLevel::Warning,
                        message: format!("Logpoint condition failed: {error}"),
                        span: Some(span),
                    });
                    return None;
                }
                Err(error) => {
                    note = Some(format!("The condition could not be evaluated: {error}"));
                }
            }
        }
        let breakpoint_mut = self.breakpoints.get_mut(index)?;
        let id = breakpoint_mut.id;
        if note.is_none() {
            breakpoint_mut.hits += 1;
            if !breakpoint_mut.hit.accepts(breakpoint_mut.hits) {
                return None;
            }
        }
        if let Some(template) = &breakpoint_mut.template {
            let text = {
                let mut env = Env {
                    interp,
                    map: &self.map,
                    frames: &self.frames,
                    generation: self.generation,
                };
                template.render(|expression| {
                    let value = evaluate::evaluate(&mut env, frame, expression)?;
                    Ok(inspect::template_text(&env, &value))
                })
            };
            self.pending_logs.push(DebugLog {
                level: LogLevel::Info,
                message: text,
                span: Some(span),
            });
            return None;
        }
        Some((id, note))
    }

    pub(crate) fn after_statement(&mut self, _interp: &mut Interpreter<'_>, _span: Span) {}

    /// A statement failed. The innermost failing statement reports the failure to the debugger once,
    /// while the stack and variables are still those of the failure.
    pub(crate) fn failed(
        &mut self,
        interp: &mut Interpreter<'_>,
        span: Span,
        error: &crate::Diagnostic,
    ) {
        if self.terminated || self.error_reported || matches!(error.code, Code::RuntimeStopped) {
            return;
        }
        self.error_reported = true;
        let location = self.map.at(span.start as usize).map(|executable| Location {
            line: executable.line,
            column: executable.column,
            offset: span.start,
        });
        drop(self.stop(interp, StopReason::Exception(error.clone()), location, None));
        self.terminated = true;
    }

    fn stop(
        &mut self,
        interp: &mut Interpreter<'_>,
        reason: StopReason,
        location: Option<Location>,
        notice: Option<String>,
    ) -> Result<(), crate::Diagnostic> {
        self.generation += 1;
        let depth = self.frames.len();
        let hits = self.hit_counts();
        self.control.publish_hits(hits.clone());
        let stop = Stop {
            reason,
            location,
            generation: self.generation,
            depth,
            notice,
        };
        let resume = {
            let mut view = StopView {
                interp,
                frames: &self.frames,
                map: &self.map,
                generation: self.generation,
                previous: &self.previous,
                current: &mut self.current,
                pending_logs: &mut self.pending_logs,
                hits,
            };
            self.debugger.stopped(&stop, &mut view)
        };
        if !self.current.is_empty() {
            self.previous = std::mem::take(&mut self.current);
        }
        self.control.clear_pause();
        match StepMode::after(resume, depth) {
            Some(mode) => {
                self.step = mode;
                Ok(())
            }
            None => {
                self.terminated = true;
                Err(cancelled(Span::dummy()))
            }
        }
    }
}

impl Drop for DebugRuntime {
    fn drop(&mut self) {
        self.control.publish_hits(self.hit_counts());
    }
}

fn cancelled(span: Span) -> crate::Diagnostic {
    runtime_error(Code::RuntimeStopped, span, "Debugging stopped.")
}
