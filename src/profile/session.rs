//! A profiling session: the indicator running once on a thread of its own, and the handle the UI
//! keeps.

use std::sync::Arc;
use std::sync::Weak;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::debug::DebugInput;
use crate::diagnostic::Code;
use crate::runtime::Interpreter;
use crate::runtime::host::{Bar, Host, TimeZoneOffsets};
use crate::{Diagnostic, Limits, LoweredProgram, ParseOptions, SourceMap};

use super::clock::{ClockSource, monotonic};
use super::recorder::ProfileRuntime;
use super::regions::RegionTable;
use super::report::{Completeness, Interruption, ProfileReport};

pub struct ProfileConfig {
    pub source: String,
    pub lowered: LoweredProgram,
    pub source_map: SourceMap,
    pub host: Box<dyn Host + Send>,
    pub limits: Limits,
    pub inputs: Vec<(String, DebugInput)>,
    /// Number of bars the host gives the script.
    pub bar_count: u64,
    /// What the recorder and its fetches are timed on.
    pub clock: ClockSource,
    /// How long compiling took, shown separately in the report.
    pub compile_ns: u64,
}

impl ProfileConfig {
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
            bar_count: 0,
            clock: monotonic(),
            compile_ns: 0,
        }
    }

    /// Compiles `source` and builds a config, returning the first compile error.
    pub fn compile(
        source: &str,
        options: &ParseOptions<'_>,
        host: Box<dyn Host + Send>,
        bar_count: u64,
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
        let mut config = Self::new(
            source,
            crate::lower(checked.program),
            parsed.source_map,
            host,
        );
        config.bar_count = bar_count;
        Ok(config)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("There are no bars to run the script on yet.")]
    NoBars,
    #[error("Could not start the profiler: {0}")]
    Thread(String),
}

#[derive(Debug)]
pub struct ProfileOutcome {
    pub result: Result<ProfileReport, Diagnostic>,
    pub compile_ns: u64,
}

/// The UI's end of a profiling session.
pub struct ProfileSession {
    outcome: Receiver<ProfileOutcome>,
    cancel: Arc<AtomicBool>,
    progress: Arc<AtomicU64>,
    total_bars: u64,
    finished: bool,
    alive: Weak<()>,
}

impl ProfileSession {
    pub fn start(
        config: ProfileConfig,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, StartError> {
        if config.bar_count == 0 {
            return Err(StartError::NoBars);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(AtomicU64::new(0));
        let total_bars = config.bar_count;
        let (sender, outcome) = mpsc::sync_channel(1);
        let alive = Arc::new(());
        let liveness = Arc::downgrade(&alive);
        let thread_cancel = Arc::clone(&cancel);
        let thread_progress = Arc::clone(&progress);
        std::thread::Builder::new()
            .name("mql-profile".to_owned())
            .spawn(move || {
                let _alive = alive;
                let outcome = run(config, thread_cancel, thread_progress);
                drop(sender.send(outcome));
                wake();
            })
            .map_err(|error| StartError::Thread(error.to_string()))?;
        Ok(Self {
            outcome,
            cancel,
            progress,
            total_bars,
            finished: false,
            alive: liveness,
        })
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }

    pub fn progress(&self) -> (u64, u64) {
        (self.progress.load(Ordering::Relaxed), self.total_bars)
    }

    #[cfg(test)]
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn poll(&mut self) -> Option<ProfileOutcome> {
        if self.finished {
            return None;
        }
        match self.outcome.try_recv() {
            Ok(outcome) => {
                self.finished = true;
                Some(outcome)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.finished = true;
                Some(ProfileOutcome {
                    result: Err(Diagnostic::error(
                        Code::Internal,
                        crate::Span::dummy(),
                        "The profiler stopped unexpectedly.",
                    )),
                    compile_ns: 0,
                })
            }
        }
    }

    pub fn thread_alive(&self) -> bool {
        self.alive.strong_count() > 0
    }

    pub fn liveness(&self) -> Weak<()> {
        self.alive.clone()
    }
}

impl Drop for ProfileSession {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

struct ProfileHost {
    inner: Box<dyn Host + Send>,
    cancel: Arc<AtomicBool>,
}

impl Host for ProfileHost {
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

fn run(config: ProfileConfig, cancel: Arc<AtomicBool>, progress: Arc<AtomicU64>) -> ProfileOutcome {
    let compile_ns = config.compile_ns;
    let table = Arc::new(RegionTable::build(&config.lowered, &config.source_map));
    let mut runtime = ProfileRuntime::new(table, (config.clock)());
    runtime.begin_run();
    let bar_count = config.bar_count;
    let mut interp = Interpreter::new_owned(
        config.lowered,
        Box::new(ProfileHost {
            inner: config.host,
            cancel: Arc::clone(&cancel),
        }),
        config.limits,
    );
    for (id, input) in &config.inputs {
        let _ = interp.set_global_by_name(id, input.to_value());
    }
    interp.attach_profiler(runtime);
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut failure: Option<Diagnostic> = None;
        match interp.run_on_init() {
            Ok(0) => match interp.run_on_calculate(0) {
                Ok(_) => {}
                Err(error) => failure = Some(error),
            },
            Ok(code) => {
                failure = Some(Diagnostic::error(
                    Code::RuntimeError,
                    crate::Span::dummy(),
                    format!("OnInit returned {code} instead of INIT_SUCCEEDED"),
                ));
            }
            Err(error) => failure = Some(error),
        }
        let _ = interp.take_outputs();
        let runtime = interp.take_profiler();
        (failure, runtime)
    }));
    let (failure, runtime) = match run {
        Ok((failure, runtime)) => (failure, runtime),
        Err(_) => (
            Some(Diagnostic::error(
                Code::Internal,
                crate::Span::dummy(),
                "The profiler stopped unexpectedly.",
            )),
            None,
        ),
    };
    let Some(runtime) = runtime else {
        return ProfileOutcome {
            result: Err(Diagnostic::error(
                Code::Internal,
                crate::Span::dummy(),
                "The profiler stopped unexpectedly.",
            )),
            compile_ns,
        };
    };
    let (completeness, cut_bar) = match failure {
        None => (Completeness::Complete, false),
        Some(error) => {
            if cancel.load(Ordering::Acquire) || matches!(error.code, Code::RuntimeStopped) {
                (Completeness::Partial(Interruption::Cancelled), true)
            } else if matches!(error.code, Code::RuntimeLimitExceeded) {
                (Completeness::Partial(Interruption::TimedOut), true)
            } else {
                (Completeness::Partial(Interruption::Failed(error)), true)
            }
        }
    };
    let report = (*runtime).finish(bar_count, completeness, cut_bar);
    progress.store(bar_count, Ordering::Relaxed);
    ProfileOutcome {
        result: Ok(report),
        compile_ns,
    }
}
