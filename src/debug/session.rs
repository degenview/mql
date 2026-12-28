//! A debugging session: the indicator running on a thread of its own, and the handle the UI keeps.
//!
//! The thread owns a complete [`Interpreter`] over a frozen host and lowered program, so a session
//! shares nothing with the preview or a chart. The two sides talk through bounded channels; values
//! live on the stopped thread, so inspection and evaluation are requested while it is stopped.

use std::sync::Arc;
use std::sync::Weak;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::time::{Duration, Instant};

use crate::diagnostic::Code;
use crate::runtime::host::{Bar, Host, TimeZoneOffsets};
use crate::runtime::{Interpreter, RuntimeOutput};
use crate::span::Span;
use crate::{Diagnostic, FileId, Limits, LoweredProgram, ParseOptions, SourceMap};

use super::breakpoints::BreakpointSpec;
use super::commands::{DebugCommand, Resume};
use super::expression::{self, DebugExpression};
use super::frames::FrameInfo;
use super::inspect::{InspectError, Page, ValueRef, VariableGroup, Watched};
use super::runtime::{
    DebugControl, DebugLog, DebugOptions, DebugRuntime, Debugger, LogLevel, Stop, StopReason,
    StopView, logs_from_outputs,
};
use super::source_map::SourceMap as DebugSourceMap;
use super::state::{DebugState, Trigger};

const EVENT_CAPACITY: usize = 512;
const REQUEST_CAPACITY: usize = 256;
/// How often a stopped script looks up from its requests to see whether it was cancelled.
const POLL: Duration = Duration::from_millis(40);

/// One input value supplied to the script before it starts.
#[derive(Clone, Debug, PartialEq)]
pub enum DebugInput {
    Bool(bool),
    Int(i64),
    Uint(u64),
    Float(f64),
    String(String),
    Color(u32),
    Datetime(i64),
}

impl DebugInput {
    pub(crate) fn to_value(&self) -> crate::Value {
        match self {
            Self::Bool(value) => crate::Value::Bool(*value),
            Self::Int(value) => crate::Value::Int(*value),
            Self::Uint(value) => crate::Value::Uint(*value),
            Self::Float(value) => crate::Value::Float(*value),
            Self::String(value) => crate::Value::String(value.clone()),
            Self::Color(value) => crate::Value::Color(*value),
            Self::Datetime(value) => crate::Value::Datetime(*value),
        }
    }
}

pub struct DebugConfig {
    /// The root source text, for the session's source check.
    pub source: String,
    pub lowered: LoweredProgram,
    /// The parse source map, for included-file line lookup when building the debug map.
    pub source_map: SourceMap,
    pub host: Box<dyn Host + Send>,
    pub limits: Limits,
    pub inputs: Vec<(String, DebugInput)>,
    pub breakpoints: Vec<BreakpointSpec>,
    pub watches: Vec<String>,
    /// Stop at the first statement instead of running to the first breakpoint.
    pub stop_on_entry: bool,
}

impl DebugConfig {
    /// Builds a config for an already compiled program.
    pub fn new(
        source: impl Into<String>,
        lowered: LoweredProgram,
        source_map: SourceMap,
        host: Box<dyn Host + Send>,
    ) -> Self {
        Self {
            source: source.into(),
            lowered,
            source_map,
            host,
            limits: Limits::default(),
            inputs: Vec::new(),
            breakpoints: Vec::new(),
            watches: Vec::new(),
            stop_on_entry: false,
        }
    }

    /// Compiles `source` and builds a config around it, returning the first compile error.
    pub fn compile(
        source: &str,
        options: &ParseOptions<'_>,
        host: Box<dyn Host + Send>,
    ) -> Result<Self, Diagnostic> {
        let parsed = crate::parse(source, options);
        if let Some(error) = parsed
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.is_error())
        {
            return Err(error.clone());
        }
        let checked = parsed.check();
        if let Some(error) = checked
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.is_error())
        {
            return Err(error.clone());
        }
        Ok(Self::new(
            source,
            crate::lower(checked.program),
            parsed.source_map,
            host,
        ))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("Could not start the debugger: {0}")]
    Thread(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// The script ran to the end.
    Completed,
    /// The person ended it.
    Stopped,
    /// The script failed.
    Failed(Diagnostic),
}

/// A watch and what it came to at a stop.
#[derive(Clone, Debug, PartialEq)]
pub struct WatchRow {
    pub text: String,
    pub result: Watched,
}

/// Everything the panels need the moment the script stops.
#[derive(Clone, Debug)]
pub struct PausedSnapshot {
    pub stop: Stop,
    /// Innermost first.
    pub stack: Vec<FrameInfo>,
    /// The frame the variables and watches below belong to: the innermost.
    pub frame: usize,
    pub variables: Vec<VariableGroup>,
    pub watches: Vec<WatchRow>,
    pub hits: Vec<(u64, u64)>,
}

#[derive(Debug)]
pub enum DebugEvent {
    /// The script began running.
    Started,
    Paused(Box<PausedSnapshot>),
    Variables {
        token: u64,
        frame: usize,
        groups: Vec<VariableGroup>,
    },
    Expanded {
        token: u64,
        result: Result<Page, InspectError>,
    },
    Watches {
        token: u64,
        frame: usize,
        rows: Vec<WatchRow>,
    },
    /// The answer to a single expression (console).
    Evaluated {
        token: u64,
        result: Watched,
    },
    /// A request made against a stop the script has since left.
    Stale {
        token: u64,
    },
    Logs(Vec<DebugLog>),
    Finished {
        outcome: Outcome,
        hits: Vec<(u64, u64)>,
    },
}

enum Request {
    Resume {
        generation: u64,
        resume: Resume,
    },
    Variables {
        generation: u64,
        token: u64,
        frame: usize,
    },
    Expand {
        generation: u64,
        token: u64,
        reference: ValueRef,
        start: usize,
        limit: usize,
    },
    Watches {
        generation: u64,
        token: u64,
        frame: usize,
    },
    Evaluate {
        generation: u64,
        token: u64,
        frame: usize,
        text: String,
    },
    SetWatches(Vec<String>),
}

#[derive(Debug, Eq, PartialEq)]
pub enum Rejected {
    /// The command does not apply in the session's state.
    NotNow,
    /// The session has ended or its thread is gone.
    Closed,
}

/// The UI's end of a debugging session.
pub struct DebugSession {
    events: Receiver<DebugEvent>,
    requests: SyncSender<Request>,
    control: DebugControl,
    cancel: Arc<AtomicBool>,
    state: DebugState,
    paused_at: Option<u64>,
    paused_on_error: bool,
    next_token: u64,
    source_hash: u64,
    alive: Weak<()>,
}

impl DebugSession {
    /// Starts the script on a new thread. `wake` is called from that thread whenever there is an
    /// event to poll, to ask the UI for a frame.
    pub fn start(
        config: DebugConfig,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, StartError> {
        let source_hash = hash(&config.source);
        let control = DebugControl::default();
        control.set_breakpoints(config.breakpoints.clone());
        let cancel = Arc::new(AtomicBool::new(false));
        let (event_sender, events) = mpsc::sync_channel(EVENT_CAPACITY);
        let (requests, request_receiver) = mpsc::sync_channel(REQUEST_CAPACITY);
        let alive = Arc::new(());
        let liveness = Arc::downgrade(&alive);
        let thread = Thread {
            config,
            control: control.clone(),
            cancel: Arc::clone(&cancel),
            events: event_sender,
            requests: request_receiver,
            wake,
        };
        let spawned = std::thread::Builder::new()
            .name("mql-debug".to_owned())
            .spawn(move || {
                let _alive = alive;
                thread.run();
            });
        if let Err(error) = spawned {
            return Err(StartError::Thread(error.to_string()));
        }
        let state = DebugState::Idle
            .on(Trigger::Start)
            .unwrap_or(DebugState::Preparing);
        Ok(Self {
            events,
            requests,
            control,
            cancel,
            state,
            paused_at: None,
            paused_on_error: false,
            next_token: 0,
            source_hash,
            alive: liveness,
        })
    }

    pub fn thread_alive(&self) -> bool {
        self.alive.strong_count() > 0
    }

    pub fn liveness(&self) -> Weak<()> {
        self.alive.clone()
    }

    pub fn state(&self) -> DebugState {
        self.state
    }

    pub fn paused_on_error(&self) -> bool {
        self.paused_on_error
    }

    pub fn is_for_source(&self, source: &str) -> bool {
        hash(source) == self.source_hash
    }

    pub fn allows(&self, command: DebugCommand) -> bool {
        self.state.allows(command, self.paused_on_error)
    }

    /// Whether inspection requests can be made: the script is stopped.
    pub fn is_paused(&self) -> bool {
        self.paused_at.is_some()
    }

    /// Applies a command. Resuming commands are refused unless the script is stopped.
    pub fn command(&mut self, command: DebugCommand) -> Result<(), Rejected> {
        if !self.allows(command) {
            return Err(Rejected::NotNow);
        }
        match command {
            DebugCommand::Pause => {
                self.control.request_pause();
                self.transition(Trigger::PauseRequested);
            }
            DebugCommand::Stop => {
                self.cancel.store(true, Ordering::Release);
                if let Some(generation) = self.paused_at.take() {
                    drop(self.requests.try_send(Request::Resume {
                        generation,
                        resume: Resume::Stop,
                    }));
                }
                self.transition(Trigger::StopRequested);
            }
            DebugCommand::Restart => return Err(Rejected::NotNow),
            resuming => {
                let (Some(resume), Some(generation)) = (resuming.resume(), self.paused_at) else {
                    return Err(Rejected::NotNow);
                };
                self.requests
                    .try_send(Request::Resume { generation, resume })
                    .map_err(|_| Rejected::Closed)?;
                self.paused_at = None;
                self.transition(Trigger::Resumed);
            }
        }
        Ok(())
    }

    pub fn set_breakpoints(&self, breakpoints: Vec<BreakpointSpec>) {
        self.control.set_breakpoints(breakpoints);
    }

    pub fn set_watches(&self, watches: Vec<String>) {
        drop(self.requests.try_send(Request::SetWatches(watches)));
    }

    fn token(&mut self) -> u64 {
        self.next_token += 1;
        self.next_token
    }

    pub fn request_variables(&mut self, frame: usize) -> Option<u64> {
        let generation = self.paused_at?;
        let token = self.token();
        self.requests
            .try_send(Request::Variables {
                generation,
                token,
                frame,
            })
            .ok()
            .map(|()| token)
    }

    pub fn request_expand(
        &mut self,
        reference: ValueRef,
        start: usize,
        limit: usize,
    ) -> Option<u64> {
        let generation = self.paused_at?;
        let token = self.token();
        self.requests
            .try_send(Request::Expand {
                generation,
                token,
                reference,
                start,
                limit,
            })
            .ok()
            .map(|()| token)
    }

    pub fn request_watches(&mut self, frame: usize) -> Option<u64> {
        let generation = self.paused_at?;
        let token = self.token();
        self.requests
            .try_send(Request::Watches {
                generation,
                token,
                frame,
            })
            .ok()
            .map(|()| token)
    }

    pub fn request_evaluate(&mut self, frame: usize, text: String) -> Option<u64> {
        let generation = self.paused_at?;
        let token = self.token();
        self.requests
            .try_send(Request::Evaluate {
                generation,
                token,
                frame,
                text,
            })
            .ok()
            .map(|()| token)
    }

    fn transition(&mut self, trigger: Trigger) {
        if let Ok(next) = self.state.on(trigger) {
            self.state = next;
        }
    }

    fn apply(&mut self, event: &DebugEvent) {
        match event {
            DebugEvent::Started => self.transition(Trigger::Began),
            DebugEvent::Paused(snapshot) => {
                if self.state != DebugState::Stopping {
                    self.transition(Trigger::Stopped);
                    self.paused_at = Some(snapshot.stop.generation);
                    self.paused_on_error = matches!(snapshot.stop.reason, StopReason::Exception(_));
                }
            }
            DebugEvent::Finished { outcome, .. } => {
                self.paused_at = None;
                match outcome {
                    Outcome::Failed(_) => self.transition(Trigger::Errored),
                    _ => self.transition(Trigger::Finished),
                }
            }
            _ => {}
        }
    }

    /// Everything the thread has said since the last poll, in order. Never blocks.
    pub fn poll(&mut self) -> Vec<DebugEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            self.apply(&event);
            events.push(event);
        }
        events
    }

    /// Waits up to `timeout` for the next event.
    #[cfg(test)]
    pub fn wait(&mut self, timeout: Duration) -> Option<DebugEvent> {
        let event = self.events.recv_timeout(timeout).ok()?;
        self.apply(&event);
        Some(event)
    }
}

impl Drop for DebugSession {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

fn hash(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

// MARK: The thread

struct Thread {
    config: DebugConfig,
    control: DebugControl,
    cancel: Arc<AtomicBool>,
    events: SyncSender<DebugEvent>,
    requests: Receiver<Request>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

/// What the thread and the debugger inside the script share.
struct Link {
    events: SyncSender<DebugEvent>,
    cancel: Arc<AtomicBool>,
    wake: Arc<dyn Fn() + Send + Sync>,
    user_stopped: Arc<AtomicBool>,
}

impl Link {
    fn emit(&self, event: DebugEvent) -> bool {
        let mut event = event;
        loop {
            if self.cancel.load(Ordering::Acquire) {
                return false;
            }
            match self.events.try_send(event) {
                Ok(()) => {
                    (self.wake)();
                    return true;
                }
                Err(TrySendError::Full(returned)) => {
                    event = returned;
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(TrySendError::Disconnected(_)) => return false,
            }
        }
    }

    fn emit_final(&self, event: DebugEvent) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut event = event;
        while Instant::now() < deadline {
            match self.events.try_send(event) {
                Ok(()) => {
                    (self.wake)();
                    return;
                }
                Err(TrySendError::Full(returned)) => {
                    event = returned;
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(TrySendError::Disconnected(_)) => return,
            }
        }
    }
}

struct SessionHost {
    inner: Box<dyn Host + Send>,
    cancel: Arc<AtomicBool>,
}

impl Host for SessionHost {
    fn now_ms(&self) -> i64 {
        self.inner.now_ms()
    }

    fn time_zone(&self) -> TimeZoneOffsets {
        self.inner.time_zone()
    }

    fn last_server_time_secs(&self) -> i64 {
        self.inner.last_server_time_secs()
    }

    fn tick_ms(&self) -> i64 {
        self.inner.tick_ms()
    }

    fn microsecond_count(&self) -> u64 {
        self.inner.microsecond_count()
    }

    fn is_stopped(&self) -> bool {
        self.cancel.load(Ordering::Acquire) || self.inner.is_stopped()
    }

    fn chart_id(&self) -> i64 {
        self.inner.chart_id()
    }

    fn symbol(&self) -> &str {
        self.inner.symbol()
    }

    fn period(&self) -> i32 {
        self.inner.period()
    }

    fn digits(&self) -> i32 {
        self.inner.digits()
    }

    fn point(&self) -> f64 {
        self.inner.point()
    }

    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        self.inner.bars(symbol, period)
    }

    fn history_revision(&self, symbol: &str, period: i32) -> Option<u64> {
        self.inner.history_revision(symbol, period)
    }

    fn symbol_info_double(&self, symbol: &str, property: i32) -> Option<f64> {
        self.inner.symbol_info_double(symbol, property)
    }

    fn symbol_info_integer(&self, symbol: &str, property: i32) -> Option<i64> {
        self.inner.symbol_info_integer(symbol, property)
    }

    fn symbol_info_string(&self, symbol: &str, property: i32) -> Option<String> {
        self.inner.symbol_info_string(symbol, property)
    }

    fn custom_indicator_source(&self, name: &str) -> Option<&str> {
        self.inner.custom_indicator_source(name)
    }

    fn custom_indicator_file(&self, path: &str) -> Option<String> {
        self.inner.custom_indicator_file(path)
    }
}

impl Thread {
    fn run(self) {
        let Self {
            config,
            control,
            cancel,
            events,
            requests,
            wake,
        } = self;
        let source_map = Arc::new(DebugSourceMap::build(&config.lowered, &config.source_map));
        let link = Arc::new(Link {
            events,
            cancel: Arc::clone(&cancel),
            wake,
            user_stopped: Arc::new(AtomicBool::new(false)),
        });
        let watches: Vec<(String, Result<DebugExpression, String>)> = config
            .watches
            .iter()
            .map(|text| {
                (
                    text.clone(),
                    expression::parse(text).map_err(|error| error.message),
                )
            })
            .collect();
        let debugger = ChannelDebugger {
            link: Arc::clone(&link),
            requests,
            watches,
        };
        let runtime = DebugRuntime::new(
            Arc::clone(&source_map),
            Box::new(debugger),
            control.clone(),
            DebugOptions {
                stop_on_entry: config.stop_on_entry,
                breakpoints: config.breakpoints.clone(),
            },
        );
        let mut interp = Interpreter::new_owned(
            config.lowered,
            Box::new(SessionHost {
                inner: config.host,
                cancel: Arc::clone(&cancel),
            }),
            config.limits,
        );
        for (id, input) in &config.inputs {
            let _ = interp.set_global_by_name(id, input.to_value());
        }
        interp.attach_debugger(runtime);
        if !link.emit(DebugEvent::Started) {
            return;
        }
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut outcome = Outcome::Completed;
            let mut failure: Option<Diagnostic> = None;
            match interp.run_on_init() {
                Ok(0) => match interp.run_on_calculate(0) {
                    Ok(_) => {}
                    Err(error) => failure = Some(error),
                },
                Ok(code) => {
                    failure = Some(Diagnostic::error(
                        Code::RuntimeError,
                        Span::dummy(),
                        format!("OnInit returned {code} instead of INIT_SUCCEEDED"),
                    ));
                }
                Err(error) => failure = Some(error),
            }
            let mut logs = interp.take_debug_logs();
            logs.extend(logs_from_outputs(interp.debug_outputs_take()));
            if !logs.is_empty() {
                let _ = link.emit(DebugEvent::Logs(logs));
            }
            if let Some(error) = failure {
                if link.user_stopped.load(Ordering::Acquire)
                    || cancel.load(Ordering::Acquire)
                    || matches!(error.code, Code::RuntimeStopped)
                {
                    outcome = Outcome::Stopped;
                } else {
                    outcome = Outcome::Failed(error);
                }
            }
            (outcome, interp)
        }));
        let outcome = match run {
            Ok((outcome, interp)) => {
                drop(interp);
                outcome
            }
            Err(_) => Outcome::Failed(Diagnostic::error(
                Code::Internal,
                Span::dummy(),
                "The debugger stopped unexpectedly.",
            )),
        };
        link.emit_final(DebugEvent::Finished {
            outcome,
            hits: control.hit_counts(),
        });
    }
}

struct ChannelDebugger {
    link: Arc<Link>,
    requests: Receiver<Request>,
    watches: Vec<(String, Result<DebugExpression, String>)>,
}

impl ChannelDebugger {
    fn watch_rows(&self, view: &mut StopView<'_, '_>, frame: usize) -> Vec<WatchRow> {
        self.watches
            .iter()
            .map(|(text, parsed)| WatchRow {
                text: text.clone(),
                result: match parsed {
                    Ok(expression) => view.watch(frame, expression),
                    Err(message) => Watched::Error(message.clone()),
                },
            })
            .collect()
    }

    fn set_watches(&mut self, texts: Vec<String>) {
        self.watches = texts
            .into_iter()
            .map(|text| {
                let parsed = expression::parse(&text).map_err(|error| error.message);
                (text, parsed)
            })
            .collect();
    }
}

impl Debugger for ChannelDebugger {
    fn stopped(&mut self, stop: &Stop, view: &mut StopView<'_, '_>) -> Resume {
        while let Ok(request) = self.requests.try_recv() {
            if let Request::SetWatches(texts) = request {
                self.set_watches(texts);
            }
        }
        let stack = view.stack();
        let top = stack.first().map_or(0, |frame| frame.index);
        let variables = view.variables(top);
        let watches = self.watch_rows(view, top);
        let logs = view.take_logs();
        if !logs.is_empty() && !self.link.emit(DebugEvent::Logs(logs)) {
            return Resume::Stop;
        }
        let snapshot = PausedSnapshot {
            stop: stop.clone(),
            stack,
            frame: top,
            variables,
            watches,
            hits: view.hit_counts().to_vec(),
        };
        if !self.link.emit(DebugEvent::Paused(Box::new(snapshot))) {
            return Resume::Stop;
        }
        loop {
            if self.link.cancel.load(Ordering::Acquire) {
                self.link.user_stopped.store(true, Ordering::Release);
                return Resume::Stop;
            }
            let request = match self.requests.recv_timeout(POLL) {
                Ok(request) => request,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    self.link.user_stopped.store(true, Ordering::Release);
                    return Resume::Stop;
                }
            };
            let current = stop.generation;
            let reply = match request {
                Request::Resume { generation, resume } => {
                    if generation == current {
                        if resume == Resume::Stop {
                            self.link.user_stopped.store(true, Ordering::Release);
                        }
                        return resume;
                    }
                    continue;
                }
                Request::SetWatches(texts) => {
                    self.set_watches(texts);
                    continue;
                }
                Request::Variables {
                    generation,
                    token,
                    frame,
                } => {
                    if generation == current {
                        DebugEvent::Variables {
                            token,
                            frame,
                            groups: view.variables(frame),
                        }
                    } else {
                        DebugEvent::Stale { token }
                    }
                }
                Request::Expand {
                    generation,
                    token,
                    reference,
                    start,
                    limit,
                } => {
                    if generation == current {
                        DebugEvent::Expanded {
                            token,
                            result: view.expand(&reference, start, limit),
                        }
                    } else {
                        DebugEvent::Stale { token }
                    }
                }
                Request::Watches {
                    generation,
                    token,
                    frame,
                } => {
                    if generation == current {
                        DebugEvent::Watches {
                            token,
                            frame,
                            rows: self.watch_rows(view, frame),
                        }
                    } else {
                        DebugEvent::Stale { token }
                    }
                }
                Request::Evaluate {
                    generation,
                    token,
                    frame,
                    text,
                } => {
                    if generation == current {
                        DebugEvent::Evaluated {
                            token,
                            result: match expression::parse(&text) {
                                Ok(expression) => view.watch(frame, &expression),
                                Err(error) => Watched::Error(error.message),
                            },
                        }
                    } else {
                        DebugEvent::Stale { token }
                    }
                }
            };
            if !self.link.emit(reply) {
                self.link.user_stopped.store(true, Ordering::Release);
                return Resume::Stop;
            }
        }
    }
}

/// Keeps imports used by the public config API without changing their visibility.
#[allow(dead_code)]
fn _config_shape(_: RuntimeOutput, _: LogLevel, _: FileId) {}
