//! Stage 3 interpreter: evaluates the lowered resolved tree using slots and direct call targets.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use crate::check::const_eval::ConstValue;
use crate::check::table::FunctionKind;
use crate::check::types::{FunctionId, GlobalId, LocalId, Type, TypeDefId};
use crate::diagnostic::{Code, Diagnostic};
use crate::indicator::CalculateKind;
use crate::lower::{CallTarget, LoweredProgram};
use crate::scope::{Binding, LocalKind};
use crate::span::Span;
use crate::syntax::ast::*;

use super::builtins;
use super::chart::ChartState;
use super::host::{Bar, Host};
use super::indicator::{
    BufferBinding, CustomInstanceState, IndicatorBuffer, IndicatorResult, IndicatorState,
};
use super::value::*;

#[derive(Clone, Debug)]
pub enum RuntimeOutput {
    Print(String),
    Alert(String),
    Comment(String),
    ChartRedraw,
    ChartObjectChanged(String),
    ChartObjectDeleted(String),
    Warning(Diagnostic),
}

#[derive(Clone, Debug)]
pub struct CallArg {
    pub value: Value,
    pub lvalue: Option<LValue>,
}

enum Flow {
    Normal,
    Break,
    Continue,
    Return(Value),
}

struct Frame {
    locals: HashMap<LocalId, Rc<RefCell<Value>>>,
    refs: HashMap<LocalId, LValue>,
    /// Slots allocated by this call whose memory is released when the frame pops.
    owned_locals: Vec<Rc<RefCell<Value>>>,
    this_target: Option<LValue>,
    return_type: Type,
    function: Option<FunctionId>,
}

/// Per-call execution accounting shared with nested `iCustom` interpreters.
#[derive(Debug)]
pub(crate) struct ExecutionBudget {
    pub steps: u64,
    pub start_tick_ms: i64,
    /// Bytes held by slots, statics and queued outputs.
    pub memory_used: usize,
    /// Bytes held by class objects.
    pub object_bytes: Rc<Cell<usize>>,
}

impl ExecutionBudget {
    fn new(start_tick_ms: i64, memory_used: usize) -> Self {
        Self {
            steps: 0,
            start_tick_ms,
            memory_used,
            object_bytes: Rc::default(),
        }
    }

    pub(crate) fn used(&self) -> usize {
        self.memory_used.saturating_add(self.object_bytes.get())
    }
}

enum ChargedTo {
    Slots,
    Object(Rc<RefCell<ObjectInstance>>),
    Nothing,
}

enum HostRef<'a> {
    Borrowed(&'a dyn Host),
    Owned(Box<dyn Host>),
}

pub struct Interpreter<'a> {
    pub(crate) lowered: LoweredProgram,
    host: HostRef<'a>,
    pub(crate) limits: crate::Limits,
    pub(crate) budget: Rc<RefCell<ExecutionBudget>>,
    root_call: bool,
    /// Number of the running entry call. The host's data only changes between two of them.
    pub(crate) entry: u64,
    /// How many `iCustom` indicators deep this interpreter runs.
    pub(crate) custom_depth: u8,
    /// Persistent custom-indicator instance metadata (used by `iCustom` children).
    pub(crate) custom_initialized: bool,
    pub(crate) custom_prev_calculated: i64,
    pub(crate) custom_source_fingerprint: u64,
    /// Bar times of the last `OnCalculate`: what the indicator buffers and `prev_calculated`
    /// refer to.
    calculated_times: Vec<i64>,
    /// The last `OnCalculate` failed, so nothing counts as calculated.
    recalculate: bool,
    calculated_closed_bars: Vec<u64>,
    calculated_history_revision: Option<u64>,
    pub(crate) globals: Vec<Rc<RefCell<Value>>>,
    pub(crate) statics: HashMap<LocalId, Rc<RefCell<Value>>>,
    frames: Vec<Frame>,
    pub(crate) outputs: Vec<RuntimeOutput>,
    output_bytes: usize,
    pub(crate) last_error: i32,
    pub(crate) rng: u64,
    globals_initialized: bool,
    pub(crate) indicator: IndicatorState,
    pub(crate) chart: ChartState,
    pub(crate) debug: Option<Box<crate::debug::DebugRuntime>>,
    pub(crate) profile: Option<Box<crate::profile::ProfileRuntime>>,
}

pub(crate) struct MemoryReservation {
    budget: Rc<RefCell<ExecutionBudget>>,
    bytes: usize,
}

impl Drop for MemoryReservation {
    fn drop(&mut self) {
        if let Ok(mut state) = self.budget.try_borrow_mut() {
            state.memory_used = state.memory_used.saturating_sub(self.bytes);
        }
    }
}

fn runtime_output_bytes(output: &RuntimeOutput) -> usize {
    let base = std::mem::size_of::<RuntimeOutput>();
    let extra = match output {
        RuntimeOutput::Print(text)
        | RuntimeOutput::Alert(text)
        | RuntimeOutput::Comment(text)
        | RuntimeOutput::ChartObjectChanged(text)
        | RuntimeOutput::ChartObjectDeleted(text) => text.len(),
        RuntimeOutput::Warning(diagnostic) => diagnostic.message.len().saturating_add(
            diagnostic
                .notes
                .iter()
                .map(String::len)
                .fold(0usize, usize::saturating_add),
        ),
        RuntimeOutput::ChartRedraw => 0,
    };
    base.saturating_add(extra)
}

pub fn runtime_error(code: Code, span: Span, message: impl Into<String>) -> Diagnostic {
    Diagnostic::error(code, span, message)
}

impl<'a> Interpreter<'a> {
    pub fn new(lowered: LoweredProgram, host: &'a dyn Host, limits: crate::Limits) -> Self {
        let budget = Rc::new(RefCell::new(ExecutionBudget::new(host.tick_ms(), 0)));
        Self::with_host(lowered, HostRef::Borrowed(host), limits, budget, true)
    }

    /// Interpreter that owns its host, for embedding hosts that keep no separate borrow across
    /// calls (the host can be replaced with [`Self::set_host`] between calls).
    pub fn new_owned(lowered: LoweredProgram, host: Box<dyn Host>, limits: crate::Limits) -> Self {
        let start = host.tick_ms();
        let budget = Rc::new(RefCell::new(ExecutionBudget::new(start, 0)));
        Self::with_host(lowered, HostRef::Owned(host), limits, budget, true)
    }

    /// Replaces an owned host (the bars/clock/cancellation of the next call).
    pub fn set_host(&mut self, host: Box<dyn Host>) -> bool {
        match &mut self.host {
            HostRef::Owned(slot) => {
                *slot = host;
                true
            }
            HostRef::Borrowed(_) => false,
        }
    }

    /// Attaches a debugger to this interpreter. Must be called before the first statement runs.
    pub fn attach_debugger(&mut self, runtime: crate::debug::DebugRuntime) {
        self.debug = Some(Box::new(runtime));
    }

    /// Attaches a profiler to this interpreter. Must be called before the first statement runs.
    pub fn attach_profiler(&mut self, runtime: crate::profile::ProfileRuntime) {
        self.profile = Some(Box::new(runtime));
    }

    pub(crate) fn take_profiler(&mut self) -> Option<Box<crate::profile::ProfileRuntime>> {
        self.profile.take()
    }

    fn profile_enter_statement(&mut self, span: Span) -> bool {
        let Some(mut profile) = self.profile.take() else {
            return false;
        };
        let entered = profile.enter_statement(span.file, span.start as usize);
        self.profile = Some(profile);
        entered
    }

    fn profile_exit(&mut self, entered: bool) {
        if !entered {
            return;
        }
        let Some(mut profile) = self.profile.take() else {
            return;
        };
        profile.exit();
        self.profile = Some(profile);
    }

    fn profile_enter_function(&mut self, call_span: Span, decl_span: Span) -> bool {
        let Some(mut profile) = self.profile.take() else {
            return false;
        };
        let call_offset = (call_span != Span::dummy() && call_span.file == crate::FileId::ROOT)
            .then_some(call_span.start as usize);
        let entered = profile.enter_function(decl_span.file, decl_span.start as usize, call_offset);
        self.profile = Some(profile);
        entered
    }

    /// Takes the log messages written by logpoints since the last call.
    pub(crate) fn take_debug_logs(&mut self) -> Vec<crate::debug::DebugLog> {
        self.debug
            .as_mut()
            .map(|debug| debug.take_logs())
            .unwrap_or_default()
    }

    pub(crate) fn debug_before_statement(&mut self, span: Span) -> Result<(), Diagnostic> {
        let Some(mut debug) = self.debug.take() else {
            return Ok(());
        };
        let result = debug.before_statement(self, span);
        self.debug = Some(debug);
        result
    }

    pub(crate) fn debug_after_statement(&mut self, span: Span) {
        let Some(mut debug) = self.debug.take() else {
            return;
        };
        debug.after_statement(self, span);
        self.debug = Some(debug);
    }

    pub(crate) fn debug_failed(&mut self, span: Span, error: &Diagnostic) {
        let Some(mut debug) = self.debug.take() else {
            return;
        };
        debug.failed(self, span, error);
        self.debug = Some(debug);
    }

    fn debug_enter_function(&mut self, id: FunctionId, span: Span) {
        let Some(mut debug) = self.debug.take() else {
            return;
        };
        debug.enter_function(self, id, span);
        self.debug = Some(debug);
    }

    fn debug_leave_function(&mut self) {
        let Some(mut debug) = self.debug.take() else {
            return;
        };
        debug.leave_function(self);
        self.debug = Some(debug);
    }

    pub(crate) fn debug_frame_function(&self, frame: usize) -> Option<FunctionId> {
        self.frames.get(frame).and_then(|frame| frame.function)
    }

    /// Reads a local in `frame` from its live slot, reference or persistent storage.
    pub(crate) fn debug_read_local(&self, frame: usize, local: LocalId) -> Option<Value> {
        let frame = self.frames.get(frame)?;
        if let Some(lvalue) = frame.refs.get(&local) {
            return self.read_lvalue(lvalue, Span::dummy()).ok();
        }
        if let Some(slot) = frame.locals.get(&local) {
            return Some(slot.borrow().clone());
        }
        self.statics.get(&local).map(|slot| slot.borrow().clone())
    }

    pub(crate) fn debug_read_global(&self, global: GlobalId) -> Option<Value> {
        self.globals
            .get(global as usize)
            .map(|slot| slot.borrow().clone())
    }

    pub(crate) fn debug_frame_this(&self, frame: usize) -> Option<Value> {
        let target = self.frames.get(frame)?.this_target.as_ref()?;
        self.read_lvalue(target, Span::dummy()).ok()
    }

    pub(crate) fn debug_outputs_take(&mut self) -> Vec<RuntimeOutput> {
        self.release_output_memory();
        std::mem::take(&mut self.outputs)
    }

    fn with_host(
        lowered: LoweredProgram,
        host: HostRef<'a>,
        limits: crate::Limits,
        budget: Rc<RefCell<ExecutionBudget>>,
        root_call: bool,
    ) -> Self {
        let count = lowered.program.table.globals.len();
        let indicator_metadata = lowered.indicator.clone();
        let mut globals = Vec::with_capacity(count);
        let mut default_interp = Interpreter {
            lowered,
            host,
            limits,
            budget,
            root_call,
            entry: 0,
            custom_depth: 0,
            custom_initialized: false,
            custom_prev_calculated: 0,
            custom_source_fingerprint: 0,
            calculated_times: Vec::new(),
            recalculate: false,
            calculated_closed_bars: Vec::new(),
            calculated_history_revision: None,
            globals: Vec::new(),
            statics: HashMap::new(),
            frames: Vec::new(),
            outputs: Vec::new(),
            output_bytes: 0,
            last_error: 0,
            rng: 0x1234_5678_9ABC_DEF0,
            globals_initialized: false,
            indicator: IndicatorState::new(indicator_metadata),
            chart: ChartState::default(),
            debug: None,
            profile: None,
        };
        let mut default_bytes = 0usize;
        for index in 0..count {
            let (ty, dims) = default_interp
                .lowered
                .program
                .table
                .globals
                .get(index)
                .map(|global| {
                    (
                        strip_array_dims(global.type_.clone(), global.dims_exprs.len()),
                        global.dims_exprs.clone(),
                    )
                })
                .unwrap_or((Type::Int, Vec::new()));
            let value = default_interp.default_for_decl(&ty, &dims);
            default_bytes = default_bytes.saturating_add(value_bytes(&value));
            globals.push(Rc::new(RefCell::new(value)));
        }
        default_interp.globals = globals;
        {
            let mut state = default_interp.budget.borrow_mut();
            state.memory_used = state.memory_used.saturating_add(default_bytes);
        }
        default_interp
    }

    /// Creates a nested interpreter for `iCustom` that shares the parent call's instruction,
    /// deadline and memory budget.
    pub(crate) fn new_nested(
        lowered: LoweredProgram,
        host: &'a dyn Host,
        limits: crate::Limits,
        budget: Rc<RefCell<ExecutionBudget>>,
    ) -> Self {
        Self::with_host(lowered, HostRef::Borrowed(host), limits, budget, false)
    }

    pub(crate) fn into_custom_instance(mut self) -> CustomInstanceState {
        self.frames.clear();
        self.release_output_memory();
        self.outputs.clear();
        CustomInstanceState {
            lowered: self.lowered,
            globals: self.globals,
            statics: self.statics,
            indicator: Box::new(self.indicator),
            chart: self.chart,
            last_error: self.last_error,
            rng: self.rng,
            globals_initialized: self.globals_initialized,
            initialized: self.custom_initialized,
            prev_calculated: self.custom_prev_calculated,
            entry: self.entry,
            custom_depth: self.custom_depth,
            source_fingerprint: self.custom_source_fingerprint,
            calculated_times: self.calculated_times,
            recalculate: self.recalculate,
            calculated_closed_bars: self.calculated_closed_bars,
            calculated_history_revision: self.calculated_history_revision,
        }
    }

    pub(crate) fn from_custom_instance(
        state: CustomInstanceState,
        host: &'a dyn Host,
        limits: crate::Limits,
        budget: Rc<RefCell<ExecutionBudget>>,
    ) -> Self {
        Self {
            lowered: state.lowered,
            host: HostRef::Borrowed(host),
            limits,
            budget,
            root_call: false,
            entry: state.entry,
            custom_depth: state.custom_depth,
            custom_initialized: state.initialized,
            custom_prev_calculated: state.prev_calculated,
            custom_source_fingerprint: state.source_fingerprint,
            calculated_times: state.calculated_times,
            recalculate: state.recalculate,
            calculated_closed_bars: state.calculated_closed_bars,
            calculated_history_revision: state.calculated_history_revision,
            globals: state.globals,
            statics: state.statics,
            frames: Vec::new(),
            outputs: Vec::new(),
            output_bytes: 0,
            last_error: state.last_error,
            rng: state.rng,
            globals_initialized: state.globals_initialized,
            indicator: *state.indicator,
            chart: state.chart,
            debug: None,
            profile: None,
        }
    }

    pub(crate) fn host_ref(&self) -> &dyn Host {
        match &self.host {
            HostRef::Borrowed(host) => *host,
            HostRef::Owned(host) => host.as_ref(),
        }
    }

    pub fn outputs(&self) -> &[RuntimeOutput] {
        &self.outputs
    }

    /// Current indicator metadata including `PlotIndexSet*`/`IndicatorSet*` updates.
    pub fn indicator_metadata(&self) -> &crate::indicator::IndicatorMetadata {
        &self.indicator.metadata
    }

    /// `OnInit`/`OnCalculate` bindings seen so far (None for unbound buffer slots).
    pub fn indicator_buffer_kinds(&self) -> Vec<Option<i32>> {
        self.indicator
            .buffers
            .iter()
            .map(|binding| binding.as_ref().map(|binding| binding.kind))
            .collect()
    }

    /// True when the lowered program declares a free function with this name.
    pub fn lowered_free_function_exists(&self, name: &str) -> bool {
        self.lowered.free_functions.contains_key(name)
    }

    /// Current neutral chart objects (for the application adapter).
    pub fn chart_objects(&self) -> &[crate::runtime::chart::ChartObject] {
        &self.chart.objects
    }

    /// Current chart-property/redraw state.
    pub fn chart_state(&self) -> &crate::runtime::chart::ChartState {
        &self.chart
    }

    pub fn take_outputs(&mut self) -> Vec<RuntimeOutput> {
        self.release_output_memory();
        std::mem::take(&mut self.outputs)
    }

    fn release_output_memory(&mut self) {
        if self.output_bytes > 0 {
            let bytes = self.output_bytes;
            self.output_bytes = 0;
            let mut state = self.budget.borrow_mut();
            state.memory_used = state.memory_used.saturating_sub(bytes);
        }
    }

    pub fn last_error(&self) -> i32 {
        self.last_error
    }

    pub fn steps(&self) -> u64 {
        self.budget.borrow().steps
    }

    /// Run a free function by name with already typed arguments. Globals are initialised first.
    pub fn run(&mut self, name: &str, args: Vec<Value>) -> Result<Value, Diagnostic> {
        self.begin_call(Span::dummy())?;
        self.ensure_globals()?;
        let candidates = self
            .lowered
            .free_functions
            .get(name)
            .cloned()
            .unwrap_or_default();
        let chosen = candidates
            .iter()
            .copied()
            .find(|id| {
                self.lowered
                    .program
                    .table
                    .functions
                    .get(*id as usize)
                    .is_some_and(|func| {
                        args.len() >= func.required_params() && args.len() <= func.params.len()
                    })
            })
            .or_else(|| candidates.first().copied())
            .ok_or_else(|| {
                runtime_error(
                    Code::RuntimeError,
                    Span::dummy(),
                    format!("function '{name}' not found"),
                )
            })?;
        let call_args = args
            .into_iter()
            .map(|value| CallArg {
                value,
                lvalue: None,
            })
            .collect();
        self.invoke_user(chosen, call_args, None, Span::dummy())
    }

    pub fn run_function(&mut self, id: FunctionId, args: Vec<Value>) -> Result<Value, Diagnostic> {
        self.begin_call(Span::dummy())?;
        self.ensure_globals()?;
        let call_args = args
            .into_iter()
            .map(|value| CallArg {
                value,
                lvalue: None,
            })
            .collect();
        self.invoke_user(id, call_args, None, Span::dummy())
    }

    pub(crate) fn tick(&mut self, span: Span) -> Result<(), Diagnostic> {
        self.charge_work(1, span)
    }

    /// Charges native builtin work to the shared per-call budget and checks cancellation and
    /// the wall-clock deadline at regular intervals.
    pub(crate) fn charge_work(&mut self, units: u64, span: Span) -> Result<(), Diagnostic> {
        let (before, after) = {
            let mut state = self.budget.borrow_mut();
            let before = state.steps;
            state.steps = state.steps.saturating_add(units);
            (before, state.steps)
        };
        if after > self.limits.max_instructions {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                format!(
                    "instruction limit of {} exceeded",
                    self.limits.max_instructions
                ),
            ));
        }
        if after == 1 || before / 256 != after / 256 || units >= 256 {
            self.check_interrupt(span)?;
        }
        Ok(())
    }

    fn check_interrupt(&mut self, span: Span) -> Result<(), Diagnostic> {
        if self.host_ref().is_stopped() {
            return Err(runtime_error(
                Code::RuntimeStopped,
                span,
                "script stopped by the host",
            ));
        }
        let limit = self.limits.deadline_seconds;
        if limit.is_finite() && limit > 0.0 {
            let now = self.host_ref().tick_ms();
            let start = self.budget.borrow().start_tick_ms;
            let elapsed_ms = now.saturating_sub(start);
            if elapsed_ms as f64 >= limit * 1000.0 {
                return Err(runtime_error(
                    Code::RuntimeLimitExceeded,
                    span,
                    format!("time limit of {limit} seconds exceeded"),
                ));
            }
        }
        Ok(())
    }

    fn begin_call(&mut self, span: Span) -> Result<(), Diagnostic> {
        self.entry = self.entry.saturating_add(1);
        if self.root_call {
            let now = self.host_ref().tick_ms();
            let mut state = self.budget.borrow_mut();
            state.steps = 0;
            state.start_tick_ms = now;
        }
        if self.budget.borrow().used() > self.limits.max_memory_bytes {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                format!(
                    "memory limit of {} bytes exceeded",
                    self.limits.max_memory_bytes
                ),
            ));
        }
        self.check_interrupt(span)
    }

    fn ensure_globals(&mut self) -> Result<(), Diagnostic> {
        if self.globals_initialized {
            return Ok(());
        }
        self.globals_initialized = true;
        self.frames.push(Frame {
            locals: HashMap::new(),
            refs: HashMap::new(),
            owned_locals: Vec::new(),
            this_target: None,
            return_type: Type::Void,
            function: None,
        });
        let count = self.lowered.program.table.globals.len();
        let mut result = Ok(());
        for index in 0..count {
            let Some(global) = self.lowered.program.table.globals.get(index).cloned() else {
                continue;
            };
            if let Some(bytes) = self.static_decl_bytes(&global.dims_exprs) {
                let fits = {
                    let used = self.budget.borrow().used();
                    used.saturating_add(bytes) <= self.limits.max_memory_bytes
                };
                if !fits {
                    result = Err(runtime_error(
                        Code::RuntimeLimitExceeded,
                        global.span,
                        format!(
                            "memory limit of {} bytes exceeded",
                            self.limits.max_memory_bytes
                        ),
                    ));
                    break;
                }
            }
            let default = self.default_for_global(&global);
            let slot = self.globals.get(index).cloned();
            if let Some(slot) = &slot
                && let Err(error) =
                    self.write_lvalue(&LValue::Slot(slot.clone()), default, global.span)
            {
                result = Err(error);
                break;
            }
            let value = if let Some(init) = global.init {
                match self.eval_initializer(init, &global.type_, &global.dims_exprs) {
                    Ok(value) => Some(value),
                    Err(error) => {
                        result = Err(error);
                        break;
                    }
                }
            } else {
                let base = strip_array_dims(global.type_.clone(), global.dims_exprs.len());
                match self.initial_decl_value(
                    &base,
                    &global.dims_exprs,
                    global.is_pointer,
                    global.span,
                ) {
                    Ok(value) => Some(value),
                    Err(error) => {
                        result = Err(error);
                        break;
                    }
                }
            };
            if let (Some(slot), Some(value)) = (&slot, value)
                && let Err(error) =
                    self.write_lvalue(&LValue::Slot(slot.clone()), value, global.span)
            {
                result = Err(error);
                break;
            }
        }
        self.release_frame();
        result
    }

    fn default_for_global(&self, global: &crate::check::table::GlobalDef) -> Value {
        let base = strip_array_dims(global.type_.clone(), global.dims_exprs.len());
        self.default_for_decl(&base, &global.dims_exprs)
    }

    pub(crate) fn allocation_fits_new(&self, bytes: usize) -> bool {
        let used = self.budget.borrow().used();
        used.saturating_add(bytes) <= self.limits.max_memory_bytes
    }

    fn static_decl_bytes(&self, dims_exprs: &[Option<ExprId>]) -> Option<usize> {
        if dims_exprs.is_empty() {
            return None;
        }
        let mut product = 1usize;
        for dim in dims_exprs {
            let size = dim.and_then(|id| self.const_int(id))?;
            if size <= 0 {
                return Some(0);
            }
            product = product.saturating_mul(usize::try_from(size).ok()?);
        }
        Some(product.saturating_mul(std::mem::size_of::<Value>()))
    }

    /// Default value for a declaration with the given resolved base type and dimension list.
    pub(crate) fn default_for_decl(&self, base: &Type, dims_exprs: &[Option<ExprId>]) -> Value {
        if dims_exprs.is_empty() {
            return self.default_for_type(base);
        }
        let sizes: Vec<Option<i64>> = dims_exprs
            .iter()
            .map(|expr| expr.and_then(|id| self.const_int(id)))
            .collect();
        self.make_array(&sizes, base)
    }

    fn make_array(&self, dims: &[Option<i64>], element_ty: &Type) -> Value {
        let dynamic = dims.iter().any(Option::is_none);
        let Some((first, rest)) = dims.split_first() else {
            return self.default_for_type(element_ty);
        };
        let default_element = if rest.is_empty() {
            self.default_for_type(element_ty)
        } else {
            self.make_array(rest, element_ty)
        };
        let Some(size) = first else {
            return Value::array_with_default(Vec::new(), true, default_element);
        };
        if *size <= 0
            || *size > 10_000_000
            || (*size as usize).saturating_mul(std::mem::size_of::<Value>())
                > self.limits.max_memory_bytes
        {
            return Value::array_with_default(Vec::new(), dynamic, default_element);
        }
        let mut elements = Vec::new();
        for _ in 0..*size {
            elements.push(self.make_array(rest, element_ty));
        }
        Value::array_with_default(elements, dynamic, default_element)
    }

    pub(crate) fn default_for_type(&self, ty: &Type) -> Value {
        match ty {
            Type::Struct(id) => {
                if self
                    .lowered
                    .program
                    .table
                    .type_defs
                    .get(*id as usize)
                    .is_some_and(|def| def.is_class())
                {
                    Value::Null
                } else {
                    let fields = self
                        .lowered
                        .fields(*id)
                        .iter()
                        .map(|(_, field_ty)| self.default_for_type(field_ty))
                        .collect();
                    Value::Struct(*id, fields)
                }
            }
            Type::Array(element) => {
                Value::array_with_default(Vec::new(), true, self.default_for_type(element))
            }
            other => default_value(other, &HashMap::new(), 0),
        }
    }

    fn initial_decl_value(
        &mut self,
        base: &Type,
        dims_exprs: &[Option<ExprId>],
        is_pointer: bool,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let sizes: Vec<Option<i64>> = dims_exprs
            .iter()
            .map(|expr| expr.and_then(|id| self.const_int(id)))
            .collect();
        self.initial_array_value(&sizes, base, is_pointer, span, 0)
    }

    fn initial_array_value(
        &mut self,
        dims: &[Option<i64>],
        base: &Type,
        is_pointer: bool,
        span: Span,
        depth: usize,
    ) -> Result<Value, Diagnostic> {
        if depth > 32 {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                "object construction nesting limit exceeded",
            ));
        }
        let dynamic = dims.iter().any(Option::is_none);
        let Some((first, rest)) = dims.split_first() else {
            return self.initial_type_value(base, is_pointer, span, depth);
        };
        let Some(size) = first else {
            let default_element = if rest.is_empty() {
                self.initial_array_element_default(base, is_pointer, span, depth + 1)?
            } else {
                self.initial_array_value(rest, base, is_pointer, span, depth + 1)?
            };
            return Ok(Value::array_with_default(Vec::new(), true, default_element));
        };
        if *size <= 0 || *size > 10_000_000 {
            let default_element = if rest.is_empty() {
                self.default_for_type(base)
            } else {
                self.initial_array_value(rest, base, is_pointer, span, depth + 1)?
            };
            return Ok(Value::array_with_default(
                Vec::new(),
                dynamic,
                default_element,
            ));
        }
        let requested = (*size as usize).saturating_mul(std::mem::size_of::<Value>());
        if !self.allocation_fits_new(requested) {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                format!(
                    "memory limit of {} bytes exceeded",
                    self.limits.max_memory_bytes
                ),
            ));
        }
        let mut elements = Vec::new();
        for _ in 0..*size {
            elements.push(self.initial_array_value(rest, base, is_pointer, span, depth + 1)?);
        }
        let default_element = elements
            .first()
            .cloned()
            .unwrap_or_else(|| self.default_for_type(base));
        Ok(Value::array_with_default(
            elements,
            dynamic,
            default_element,
        ))
    }

    fn initial_array_element_default(
        &mut self,
        base: &Type,
        is_pointer: bool,
        span: Span,
        depth: usize,
    ) -> Result<Value, Diagnostic> {
        if !is_pointer && self.is_class_type(base) {
            // Dynamic class-object arrays are still not resized into distinct automatic
            // objects; avoid constructing an extra throwaway object as the resize template.
            return Ok(self.default_for_type(base));
        }
        self.initial_type_value(base, is_pointer, span, depth)
    }

    fn is_class_type(&self, ty: &Type) -> bool {
        match ty {
            Type::Struct(id) => self
                .lowered
                .program
                .table
                .type_defs
                .get(*id as usize)
                .is_some_and(|def| def.is_class()),
            _ => false,
        }
    }

    fn initial_type_value(
        &mut self,
        ty: &Type,
        is_pointer: bool,
        span: Span,
        depth: usize,
    ) -> Result<Value, Diagnostic> {
        if depth > 32 {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                "object construction nesting limit exceeded",
            ));
        }
        match ty {
            Type::Struct(id) if !is_pointer => {
                if self.is_class_type(ty) {
                    self.construct_class_object(*id, span, depth)
                } else {
                    let fields = self.initial_fields(*id, span, depth)?;
                    Ok(Value::Struct(*id, fields))
                }
            }
            _ => Ok(self.default_for_type(ty)),
        }
    }

    fn initial_fields(
        &mut self,
        class_id: TypeDefId,
        span: Span,
        depth: usize,
    ) -> Result<Vec<Value>, Diagnostic> {
        if depth > 32 {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                "object construction nesting limit exceeded",
            ));
        }
        let specs: Vec<(Type, bool)> = self
            .lowered
            .fields(class_id)
            .iter()
            .enumerate()
            .map(|(index, (_, ty))| (ty.clone(), self.lowered.field_is_pointer(class_id, index)))
            .collect();
        let mut fields = Vec::with_capacity(specs.len());
        for (ty, is_pointer) in specs {
            // A class-typed field without a default constructor may be initialized by an
            // enclosing constructor's initializer list; leave it NULL until then.
            if !is_pointer && self.is_class_type(&ty) {
                let class_id = match ty {
                    Type::Struct(id) => id,
                    _ => 0,
                };
                let constructors = self.lowered.program.table.lookup_constructors(class_id);
                if !constructors.is_empty() && self.pick_overload(constructors, &[], span).is_none()
                {
                    fields.push(Value::Null);
                    continue;
                }
            }
            fields.push(self.initial_type_value(&ty, is_pointer, span, depth + 1)?);
        }
        Ok(fields)
    }

    fn construct_class_object(
        &mut self,
        class_id: TypeDefId,
        span: Span,
        depth: usize,
    ) -> Result<Value, Diagnostic> {
        let fields = self.initial_fields(class_id, span, depth)?;
        let object = self.allocate_object(class_id, fields, span)?;
        let constructors = self.lowered.program.table.lookup_constructors(class_id);
        if constructors.is_empty() {
            return Ok(object);
        }
        let Some((constructor, _)) = self.pick_overload(constructors, &[], span) else {
            let name = self
                .lowered
                .program
                .table
                .type_defs
                .get(class_id as usize)
                .map(|def| self.lowered.program.interner.resolve(def.name).to_owned())
                .unwrap_or_else(|| "class".to_owned());
            return Err(runtime_error(
                Code::RuntimeInvalidArguments,
                span,
                format!("class '{name}' has no default constructor"),
            ));
        };
        let target = LValue::TempSlot(Rc::new(RefCell::new(object)));
        self.invoke_user(constructor, Vec::new(), Some(target.clone()), span)?;
        self.read_lvalue(&target, span)
    }

    fn const_int(&self, expr: ExprId) -> Option<i64> {
        self.lowered
            .program
            .info
            .const_values
            .get(&expr)
            .and_then(ConstValue::as_int)
            .and_then(|value| i64::try_from(value).ok())
    }

    pub(crate) fn const_value(&self, expr: ExprId) -> Option<Value> {
        let value = self.lowered.program.info.const_values.get(&expr)?;
        Some(self.const_to_value(value))
    }

    pub(crate) fn const_to_value(&self, value: &ConstValue) -> Value {
        match value {
            ConstValue::Int(v) => Value::Int(i64::try_from(*v).unwrap_or(i64::MAX)),
            ConstValue::Float(v) => Value::Float(*v),
            ConstValue::Bool(v) => Value::Bool(*v),
            ConstValue::String(symbol) => {
                Value::String(self.lowered.program.interner.resolve(*symbol).to_owned())
            }
            ConstValue::Char(v) => Value::Int(i64::from(*v)),
            ConstValue::Date(v) => Value::Datetime(*v),
            ConstValue::Color(v) => Value::Color(*v),
            ConstValue::Null => Value::Null,
        }
    }

    // ------------------------------------------------------------------ lvalues

    fn read_local(&self, id: LocalId) -> Result<Value, Diagnostic> {
        let frame = self
            .frames
            .last()
            .ok_or_else(|| runtime_error(Code::RuntimeError, Span::dummy(), "no active frame"))?;
        if let Some(lvalue) = frame.refs.get(&id) {
            return self.read_lvalue(lvalue, Span::dummy());
        }
        let slot = frame.locals.get(&id).ok_or_else(|| {
            runtime_error(
                Code::RuntimeError,
                Span::dummy(),
                format!("local variable {id} is not initialized"),
            )
        })?;
        Ok(slot.borrow().clone())
    }

    fn local_rc(&self, id: LocalId, span: Span) -> Result<Rc<RefCell<Value>>, Diagnostic> {
        let frame = self
            .frames
            .last()
            .ok_or_else(|| runtime_error(Code::RuntimeError, span, "no active frame"))?;
        frame.locals.get(&id).cloned().ok_or_else(|| {
            runtime_error(
                Code::RuntimeError,
                span,
                format!("local variable {id} is not initialized"),
            )
        })
    }

    fn read_global(&self, id: GlobalId, span: Span) -> Result<Value, Diagnostic> {
        self.globals
            .get(id as usize)
            .map(|slot| slot.borrow().clone())
            .ok_or_else(|| runtime_error(Code::RuntimeError, span, format!("unknown global {id}")))
    }

    pub(crate) fn eval_lvalue(&mut self, id: ExprId) -> Result<LValue, Diagnostic> {
        let expr = self.lowered.program.tree.expr(id).cloned().ok_or_else(|| {
            runtime_error(Code::RuntimeError, Span::dummy(), "missing expression")
        })?;
        let span = expr.span;
        self.tick(span)?;
        match expr.kind {
            ExprKind::Ident(_) | ExprKind::Qualified(_) => {
                let binding = self
                    .lowered
                    .program
                    .bindings
                    .uses
                    .get(&span)
                    .cloned()
                    .unwrap_or(Binding::Error);
                match binding {
                    Binding::Local(local) => {
                        let frame = self.frames.last().ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "no active frame")
                        })?;
                        if let Some(lvalue) = frame.refs.get(&local) {
                            return Ok(lvalue.clone());
                        }
                        let slot = self.local_rc_view(local, span)?;
                        Ok(LValue::Slot(slot))
                    }
                    Binding::Global(global) => {
                        let slot = self.globals.get(global as usize).cloned().ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "unknown global")
                        })?;
                        Ok(LValue::Slot(slot))
                    }
                    Binding::Field { owner, name } => self.this_field_lvalue(owner, name, span),
                    _ => Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "expression is not assignable",
                    )),
                }
            }
            ExprKind::Member { target, name, .. } => {
                let target_ty = self
                    .lowered
                    .program
                    .info
                    .expr_types
                    .get(&target)
                    .cloned()
                    .unwrap_or(Type::Error);
                match target_ty {
                    Type::Struct(class_id) => {
                        if let Some(slot) = self.lowered.field_slot(class_id, name) {
                            match self.eval_lvalue(target) {
                                Ok(lvalue) => Ok(match self.read_lvalue(&lvalue, span)? {
                                    Value::Object(object) => LValue::ObjectField(object, slot),
                                    _ => LValue::StructField(Box::new(lvalue), slot),
                                }),
                                Err(_) => match self.eval_expr(target)? {
                                    Value::Object(object) => Ok(LValue::ObjectField(object, slot)),
                                    _ => Err(runtime_error(
                                        Code::RuntimeError,
                                        span,
                                        "struct field target is not assignable",
                                    )),
                                },
                            }
                        } else {
                            Err(runtime_error(Code::RuntimeError, span, "unknown field"))
                        }
                    }
                    Type::BuiltinStruct(builtin) => {
                        let index = builtin_struct_field_index(builtin, self.interner_text(name))
                            .ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "unknown field")
                        })?;
                        let lvalue = self.eval_lvalue(target)?;
                        Ok(LValue::StructField(Box::new(lvalue), index))
                    }
                    _ => Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "member is not assignable",
                    )),
                }
            }
            ExprKind::Index { target, index, .. } => {
                let target_lv = self.eval_lvalue(target)?;
                let index_value = self.eval_expr(index)?;
                let raw = index_value.as_i64().ok_or_else(|| {
                    runtime_error(Code::RuntimeError, span, "array index must be an integer")
                })?;
                let mut locate = |container: &Value| match container {
                    Value::Array(array) => {
                        map_array_index(array.as_series, array.elements.len(), raw).ok_or_else(
                            || {
                                runtime_error(
                                    Code::RuntimeArrayOutOfBounds,
                                    span,
                                    "array index out of range",
                                )
                            },
                        )
                    }
                    _ => Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "indexing a non-array",
                    )),
                };
                let physical = Self::with_lvalue_ref(&target_lv, span, &mut locate)?;
                Ok(LValue::Index(Box::new(target_lv), physical))
            }
            _ => Err(runtime_error(
                Code::RuntimeError,
                span,
                "expression is not assignable",
            )),
        }
    }

    fn local_rc_view(&self, local: LocalId, span: Span) -> Result<Rc<RefCell<Value>>, Diagnostic> {
        self.local_rc(local, span)
    }

    fn interner_text(&self, symbol: crate::intern::Symbol) -> &str {
        self.lowered.program.interner.resolve(symbol)
    }

    fn this_field_lvalue(
        &mut self,
        owner: TypeDefId,
        name: crate::intern::Symbol,
        span: Span,
    ) -> Result<LValue, Diagnostic> {
        let this_target = self
            .frames
            .last()
            .and_then(|frame| frame.this_target.clone())
            .ok_or_else(|| {
                runtime_error(Code::RuntimeError, span, "'this' used outside a method")
            })?;
        let this_value = self.read_lvalue(&this_target, span)?;
        let class_id = match &this_value {
            Value::Object(object) => object.borrow().class_id,
            Value::Struct(id, _) => *id,
            Value::Null => {
                return Err(runtime_error(
                    Code::RuntimeNullObject,
                    span,
                    "method called on NULL object",
                ));
            }
            _ => owner,
        };
        let slot = self
            .lowered
            .field_slot(class_id, name)
            .or_else(|| self.lowered.field_slot(owner, name));
        let slot = slot.ok_or_else(|| runtime_error(Code::RuntimeError, span, "unknown field"))?;
        match this_value {
            Value::Object(object) => Ok(LValue::ObjectField(object, slot)),
            Value::Struct(_, _) => Ok(LValue::StructField(Box::new(this_target), slot)),
            _ => Err(runtime_error(
                Code::RuntimeError,
                span,
                "'this' has no fields",
            )),
        }
    }

    fn with_lvalue_ref<R>(
        lvalue: &LValue,
        span: Span,
        f: &mut dyn FnMut(&Value) -> Result<R, Diagnostic>,
    ) -> Result<R, Diagnostic> {
        match lvalue {
            LValue::Slot(slot) | LValue::TempSlot(slot) => {
                let value = slot.borrow();
                f(&value)
            }
            LValue::ObjectField(object, index) => {
                let instance = object.borrow();
                if !instance.alive {
                    return Err(runtime_error(
                        Code::RuntimeInvalidPointer,
                        span,
                        "object has been deleted",
                    ));
                }
                let field = instance.fields.get(*index).ok_or_else(|| {
                    runtime_error(Code::RuntimeError, span, "invalid object field")
                })?;
                f(field)
            }
            LValue::StructField(inner, index) => {
                let index = *index;
                let mut descend = |parent: &Value| match parent {
                    Value::Struct(_, fields) => {
                        let field = fields.get(index).ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "invalid struct field")
                        })?;
                        f(field)
                    }
                    Value::Object(object) => {
                        let instance = object.borrow();
                        if !instance.alive {
                            return Err(runtime_error(
                                Code::RuntimeInvalidPointer,
                                span,
                                "object has been deleted",
                            ));
                        }
                        let field = instance.fields.get(index).ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "invalid object field")
                        })?;
                        f(field)
                    }
                    Value::Null => {
                        Err(runtime_error(Code::RuntimeNullObject, span, "NULL pointer"))
                    }
                    _ => Err(runtime_error(Code::RuntimeError, span, "not a struct")),
                };
                Self::with_lvalue_ref(inner, span, &mut descend)
            }
            LValue::Index(inner, index) => {
                let index = *index;
                let mut descend = |parent: &Value| match parent {
                    Value::Array(array) => {
                        let element = array.elements.get(index).ok_or_else(|| {
                            runtime_error(
                                Code::RuntimeArrayOutOfBounds,
                                span,
                                "array index out of range",
                            )
                        })?;
                        f(element)
                    }
                    Value::Null => {
                        Err(runtime_error(Code::RuntimeNullObject, span, "NULL pointer"))
                    }
                    _ => Err(runtime_error(Code::RuntimeError, span, "not an array")),
                };
                Self::with_lvalue_ref(inner, span, &mut descend)
            }
        }
    }

    fn with_lvalue_mut<R>(
        lvalue: &LValue,
        span: Span,
        f: &mut dyn FnMut(&mut Value) -> Result<R, Diagnostic>,
    ) -> Result<R, Diagnostic> {
        match lvalue {
            LValue::Slot(slot) | LValue::TempSlot(slot) => {
                let mut value = slot.borrow_mut();
                f(&mut value)
            }
            LValue::ObjectField(object, index) => {
                let mut instance = object.borrow_mut();
                if !instance.alive {
                    return Err(runtime_error(
                        Code::RuntimeInvalidPointer,
                        span,
                        "object has been deleted",
                    ));
                }
                let field = instance.fields.get_mut(*index).ok_or_else(|| {
                    runtime_error(Code::RuntimeError, span, "invalid object field")
                })?;
                f(field)
            }
            LValue::StructField(inner, index) => {
                let index = *index;
                let mut descend = |parent: &mut Value| match parent {
                    Value::Struct(_, fields) => {
                        let field = fields.get_mut(index).ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "invalid struct field")
                        })?;
                        f(field)
                    }
                    Value::Object(object) => {
                        let mut instance = object.borrow_mut();
                        if !instance.alive {
                            return Err(runtime_error(
                                Code::RuntimeInvalidPointer,
                                span,
                                "object has been deleted",
                            ));
                        }
                        let field = instance.fields.get_mut(index).ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "invalid object field")
                        })?;
                        f(field)
                    }
                    Value::Null => {
                        Err(runtime_error(Code::RuntimeNullObject, span, "NULL pointer"))
                    }
                    _ => Err(runtime_error(Code::RuntimeError, span, "not a struct")),
                };
                Self::with_lvalue_mut(inner, span, &mut descend)
            }
            LValue::Index(inner, index) => {
                let index = *index;
                let mut descend = |parent: &mut Value| match parent {
                    Value::Array(array) => {
                        let element = array.elements.get_mut(index).ok_or_else(|| {
                            runtime_error(
                                Code::RuntimeArrayOutOfBounds,
                                span,
                                "array index out of range",
                            )
                        })?;
                        f(element)
                    }
                    Value::Null => {
                        Err(runtime_error(Code::RuntimeNullObject, span, "NULL pointer"))
                    }
                    _ => Err(runtime_error(Code::RuntimeError, span, "not an array")),
                };
                Self::with_lvalue_mut(inner, span, &mut descend)
            }
        }
    }

    pub(crate) fn read_lvalue(&self, lvalue: &LValue, span: Span) -> Result<Value, Diagnostic> {
        let mut copy = |value: &Value| Ok(value.clone());
        Self::with_lvalue_ref(lvalue, span, &mut copy)
    }

    /// Where the bytes of a write to `lvalue` are charged.
    fn charged_to(lvalue: &LValue) -> ChargedTo {
        match lvalue {
            LValue::Slot(_) => ChargedTo::Slots,
            LValue::TempSlot(_) => ChargedTo::Nothing,
            LValue::ObjectField(object, _) => ChargedTo::Object(object.clone()),
            LValue::StructField(inner, _) | LValue::Index(inner, _) => Self::charged_to(inner),
        }
    }

    pub(crate) fn write_lvalue(
        &mut self,
        lvalue: &LValue,
        value: Value,
        span: Span,
    ) -> Result<(), Diagnostic> {
        let charged_to = Self::charged_to(lvalue);
        let budget = self.budget.clone();
        let limit = self.limits.max_memory_bytes;
        let mut pending = Some(value);
        let mut sizes = (0, 0);
        let mut replace = |slot: &mut Value| {
            let Some(new_value) = pending.take() else {
                return Err(runtime_error(
                    Code::RuntimeError,
                    span,
                    "expression assignment target was written twice",
                ));
            };
            sizes = (value_bytes(slot), value_bytes(&new_value));
            if !matches!(charged_to, ChargedTo::Nothing) {
                let next = budget
                    .borrow()
                    .used()
                    .saturating_sub(sizes.0)
                    .saturating_add(sizes.1);
                if next > limit {
                    return Err(runtime_error(
                        Code::RuntimeLimitExceeded,
                        span,
                        format!("memory limit of {limit} bytes exceeded"),
                    ));
                }
            }
            *slot = new_value;
            Ok(())
        };
        Self::with_lvalue_mut(lvalue, span, &mut replace)?;
        // The object is free to borrow again only now.
        match charged_to {
            ChargedTo::Slots => {
                let mut state = budget.borrow_mut();
                state.memory_used = state
                    .memory_used
                    .saturating_sub(sizes.0)
                    .saturating_add(sizes.1);
            }
            ChargedTo::Object(object) => object.borrow_mut().charge.replace(sizes.0, sizes.1),
            ChargedTo::Nothing => {}
        }
        Ok(())
    }

    /// A new class object, charged for its header and fields.
    fn allocate_object(
        &mut self,
        class_id: TypeDefId,
        fields: Vec<Value>,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let inline = std::mem::size_of::<ObjectInstance>()
            .saturating_add(fields.len().saturating_mul(std::mem::size_of::<Value>()));
        let bytes = fields
            .iter()
            .map(value_bytes)
            .fold(inline, usize::saturating_add);
        if !self.allocation_fits_new(bytes) {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                format!(
                    "memory limit of {} bytes exceeded",
                    self.limits.max_memory_bytes
                ),
            ));
        }
        let charge = ObjectCharge::new(self.budget.borrow().object_bytes.clone(), bytes);
        Ok(Value::Object(Rc::new(RefCell::new(ObjectInstance {
            class_id,
            fields,
            alive: true,
            charge,
        }))))
    }

    pub(crate) fn memory_fits_replacement(&self, old_bytes: usize, new_bytes: usize) -> bool {
        let state = self.budget.borrow();
        state
            .used()
            .saturating_sub(old_bytes)
            .saturating_add(new_bytes)
            <= self.limits.max_memory_bytes
    }

    pub(crate) fn reserve_memory(&mut self, bytes: usize, span: Span) -> Result<(), Diagnostic> {
        let mut state = self.budget.borrow_mut();
        if state.used().saturating_add(bytes) > self.limits.max_memory_bytes {
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                format!(
                    "memory limit of {} bytes exceeded",
                    self.limits.max_memory_bytes
                ),
            ));
        }
        state.memory_used = state.memory_used.saturating_add(bytes);
        Ok(())
    }

    fn set_frame_local(
        &mut self,
        local_id: LocalId,
        value: Value,
        span: Span,
    ) -> Result<(), Diagnostic> {
        let existing = self
            .frames
            .last()
            .and_then(|frame| frame.locals.get(&local_id).cloned());
        if let Some(slot) = existing {
            return self.write_lvalue(&LValue::Slot(slot), value, span);
        }
        self.reserve_memory(value_bytes(&value), span)?;
        let slot = Rc::new(RefCell::new(value));
        if let Some(frame) = self.frames.last_mut() {
            frame.locals.insert(local_id, slot.clone());
            frame.owned_locals.push(slot);
        }
        Ok(())
    }

    fn insert_static_local(
        &mut self,
        local_id: LocalId,
        value: Value,
        span: Span,
    ) -> Result<(), Diagnostic> {
        self.reserve_memory(value_bytes(&value), span)?;
        let slot = Rc::new(RefCell::new(value));
        self.statics.insert(local_id, slot.clone());
        if let Some(frame) = self.frames.last_mut() {
            frame.locals.insert(local_id, slot);
        }
        Ok(())
    }

    fn release_frame(&mut self) {
        let Some(frame) = self.frames.pop() else {
            return;
        };
        let bytes = frame
            .owned_locals
            .iter()
            .map(|slot| value_bytes(&slot.borrow()))
            .fold(0usize, usize::saturating_add);
        let mut state = self.budget.borrow_mut();
        state.memory_used = state.memory_used.saturating_sub(bytes);
    }

    // ------------------------------------------------------------------ expressions

    pub(crate) fn eval_expr(&mut self, id: ExprId) -> Result<Value, Diagnostic> {
        let expr = self.lowered.program.tree.expr(id).cloned().ok_or_else(|| {
            runtime_error(Code::RuntimeError, Span::dummy(), "missing expression")
        })?;
        let span = expr.span;
        self.tick(span)?;
        let result_type = self
            .lowered
            .program
            .info
            .expr_types
            .get(&id)
            .cloned()
            .unwrap_or(Type::Error);
        match expr.kind {
            ExprKind::Error => Err(runtime_error(
                Code::RuntimeError,
                span,
                "invalid expression",
            )),
            ExprKind::Int(value) => Ok(if value > i64::MAX as u64 {
                Value::Uint(value)
            } else {
                Value::Int(value as i64)
            }),
            ExprKind::Float(value) => Ok(Value::Float(value)),
            ExprKind::String(symbol) => Ok(Value::String(
                self.lowered.program.interner.resolve(symbol).to_owned(),
            )),
            ExprKind::Char(value) => Ok(Value::Int(i64::from(value))),
            ExprKind::Date(value) => Ok(Value::Datetime(value)),
            ExprKind::Color(value) => Ok(Value::Color(value)),
            ExprKind::Bool(value) => Ok(Value::Bool(value)),
            ExprKind::Null => Ok(Value::Null),
            ExprKind::This => {
                let target = self
                    .frames
                    .last()
                    .and_then(|frame| frame.this_target.clone())
                    .ok_or_else(|| {
                        runtime_error(Code::RuntimeError, span, "'this' outside a method")
                    })?;
                self.read_lvalue(&target, span)
            }
            ExprKind::Ident(_) | ExprKind::Qualified(_) => {
                let binding = self
                    .lowered
                    .program
                    .bindings
                    .uses
                    .get(&span)
                    .cloned()
                    .unwrap_or(Binding::Error);
                match binding {
                    Binding::Local(local) => self.read_local(local),
                    Binding::Global(global) => self.read_global(global, span),
                    Binding::Field { owner, name } => {
                        let lvalue = self.this_field_lvalue(owner, name, span)?;
                        self.read_lvalue(&lvalue, span)
                    }
                    Binding::EnumMember { type_def, name } => self
                        .lowered
                        .program
                        .table
                        .enum_value(type_def, name)
                        .map(|value| self.const_to_value(&value))
                        .ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "unknown enum member")
                        }),
                    Binding::BuiltinConstant(symbol) | Binding::BuiltinVariable(symbol) => {
                        let name = self.lowered.program.interner.resolve(symbol).to_owned();
                        if name == "_LastError" {
                            return Ok(Value::Int(i64::from(self.last_error)));
                        }
                        if name == "_Symbol" {
                            return Ok(Value::String(self.host_ref().symbol().to_owned()));
                        }
                        if name == "_Digits" {
                            return Ok(Value::Int(i64::from(self.host_ref().digits())));
                        }
                        if name == "_Point" {
                            return Ok(Value::Float(self.host_ref().point()));
                        }
                        if name == "_Period" {
                            return Ok(Value::Int(i64::from(self.host_ref().period())));
                        }
                        if name == "_Bars" {
                            let len = self
                                .host_ref()
                                .bars(self.host_ref().symbol(), self.host_ref().period())
                                .map_or(0, |bars| bars.len() as i64);
                            return Ok(Value::Int(len));
                        }
                        if name == "_RandomSeed" {
                            return Ok(Value::Int(self.rng as i64));
                        }
                        if name == "_StopFlag" {
                            return Ok(Value::Bool(self.host_ref().is_stopped()));
                        }
                        if name == "_UninitReason" {
                            return Ok(Value::Int(self.indicator.uninit_reason));
                        }
                        if name == "_AppliedTo" {
                            let applied = if self.indicator.applied_to != 0 {
                                self.indicator.applied_to
                            } else {
                                i64::from(self.indicator.metadata.applied_price)
                            };
                            return Ok(Value::Int(applied));
                        }
                        if name == "_IsX64" {
                            return Ok(Value::Bool(true));
                        }
                        if let Some((_, value)) =
                            self.lowered.program.table.builtin_values.get(name.as_str())
                        {
                            return Ok(self.const_to_value(value));
                        }
                        Err(runtime_error(
                            Code::RuntimeError,
                            span,
                            format!("unknown built-in value '{name}'"),
                        ))
                    }
                    Binding::Function(fid) => Ok(Value::Function(fid)),
                    _ => Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "unresolved identifier",
                    )),
                }
            }
            ExprKind::Template { .. } => Err(runtime_error(
                Code::RuntimeError,
                span,
                "template used as value",
            )),
            ExprKind::Unary { op, operand, .. } => match op {
                UnaryOp::PreIncrement
                | UnaryOp::PreDecrement
                | UnaryOp::PostIncrement
                | UnaryOp::PostDecrement => {
                    let lvalue = self.eval_lvalue(operand)?;
                    let old = self.read_lvalue(&lvalue, span)?;
                    let operand_type = self
                        .lowered
                        .program
                        .info
                        .expr_types
                        .get(&operand)
                        .cloned()
                        .unwrap_or(Type::Int);
                    let delta = Value::Int(
                        if matches!(op, UnaryOp::PreDecrement | UnaryOp::PostDecrement) {
                            -1
                        } else {
                            1
                        },
                    );
                    let new_value =
                        self.eval_binary(BinaryOp::Add, old.clone(), delta, &operand_type, span)?;
                    self.write_lvalue(&lvalue, new_value.clone(), span)?;
                    if op.is_postfix() {
                        Ok(old)
                    } else {
                        Ok(new_value)
                    }
                }
                _ => {
                    let value = self.eval_expr(operand)?;
                    match op {
                        UnaryOp::Plus => coerce(value, &result_type)
                            .map_err(|message| runtime_error(Code::RuntimeError, span, message)),
                        UnaryOp::Minus => {
                            let result = match value {
                                Value::Float(float) => Value::Float(-float),
                                Value::Int(int) => Value::Int(int.wrapping_neg()),
                                Value::Uint(uint) => {
                                    Value::Int((uint as i128).wrapping_neg() as i64)
                                }
                                other => Value::Int(-other.as_i128().unwrap_or(0) as i64),
                            };
                            coerce(result, &result_type)
                                .map_err(|message| runtime_error(Code::RuntimeError, span, message))
                        }
                        UnaryOp::Not => Ok(Value::Bool(!value.truthy())),
                        UnaryOp::BitNot => {
                            let int = value.as_i128().unwrap_or(0);
                            coerce(Value::Int(!(int as i64)), &result_type)
                                .map_err(|message| runtime_error(Code::RuntimeError, span, message))
                        }
                        _ => Ok(value),
                    }
                }
            },
            ExprKind::Binary { op, lhs, rhs, .. } => {
                if matches!(op, BinaryOp::LogAnd | BinaryOp::LogOr) {
                    let left = self.eval_expr(lhs)?;
                    let left_bool = left.truthy();
                    if matches!(op, BinaryOp::LogAnd) && !left_bool {
                        return Ok(Value::Bool(false));
                    }
                    if matches!(op, BinaryOp::LogOr) && left_bool {
                        return Ok(Value::Bool(true));
                    }
                    let right = self.eval_expr(rhs)?;
                    return Ok(Value::Bool(right.truthy()));
                }
                let left = self.eval_expr(lhs)?;
                let right = self.eval_expr(rhs)?;
                if let Some(chosen) = self.lowered.program.info.resolutions.get(&span).copied() {
                    let left_ty = self
                        .lowered
                        .program
                        .info
                        .expr_types
                        .get(&lhs)
                        .cloned()
                        .unwrap_or(Type::Error);
                    let left_is_class = matches!(&left_ty, Type::Struct(id) if self
                        .lowered
                        .program
                        .table
                        .type_defs
                        .get(*id as usize)
                        .is_some_and(|def| def.is_class()));
                    let (receiver, argument) = if left_is_class {
                        (left, right)
                    } else {
                        let right_ty = self
                            .lowered
                            .program
                            .info
                            .expr_types
                            .get(&rhs)
                            .cloned()
                            .unwrap_or(Type::Error);
                        let right_is_class = matches!(&right_ty, Type::Struct(id) if self
                            .lowered
                            .program
                            .table
                            .type_defs
                            .get(*id as usize)
                            .is_some_and(|def| def.is_class()));
                        if right_is_class {
                            (right, left)
                        } else {
                            (left, right)
                        }
                    };
                    let receiver_lv = LValue::TempSlot(Rc::new(RefCell::new(receiver)));
                    let args = vec![CallArg {
                        value: argument,
                        lvalue: None,
                    }];
                    return self.invoke_user(chosen, args, Some(receiver_lv), span);
                }
                self.eval_binary(op, left, right, &result_type, span)
            }
            ExprKind::Assign {
                op, target, value, ..
            } => {
                let target_type = self
                    .lowered
                    .program
                    .info
                    .expr_types
                    .get(&target)
                    .cloned()
                    .unwrap_or(Type::Error);
                let lvalue = self.eval_lvalue(target)?;
                if matches!(op, AssignOp::Assign) {
                    let new_value = self.eval_initializer(value, &target_type, &[])?;
                    self.write_lvalue(&lvalue, new_value.clone(), span)?;
                    Ok(new_value)
                } else {
                    let old = self.read_lvalue(&lvalue, span)?;
                    let right = self.eval_expr(value)?;
                    let binary = match op {
                        AssignOp::Add => BinaryOp::Add,
                        AssignOp::Sub => BinaryOp::Sub,
                        AssignOp::Mul => BinaryOp::Mul,
                        AssignOp::Div => BinaryOp::Div,
                        AssignOp::Mod => BinaryOp::Mod,
                        AssignOp::And => BinaryOp::BitAnd,
                        AssignOp::Or => BinaryOp::BitOr,
                        AssignOp::Xor => BinaryOp::BitXor,
                        AssignOp::Shl => BinaryOp::Shl,
                        AssignOp::Shr => BinaryOp::Shr,
                        AssignOp::Assign => unreachable_op(),
                    };
                    let new_value = self.eval_binary(binary, old, right, &target_type, span)?;
                    self.write_lvalue(&lvalue, new_value.clone(), span)?;
                    Ok(new_value)
                }
            }
            ExprKind::Ternary {
                condition,
                then_value,
                else_value,
                ..
            } => {
                let condition_value = self.eval_expr(condition)?;
                if condition_value.truthy() {
                    let value = self.eval_expr(then_value)?;
                    coerce(value, &result_type)
                        .map_err(|message| runtime_error(Code::RuntimeError, span, message))
                } else {
                    let value = self.eval_expr(else_value)?;
                    coerce(value, &result_type)
                        .map_err(|message| runtime_error(Code::RuntimeError, span, message))
                }
            }
            ExprKind::Call { callee, args } => self.eval_call(id, callee, &args, span),
            ExprKind::Index { .. } => {
                let lvalue = self.eval_lvalue(id)?;
                self.read_lvalue(&lvalue, span)
            }
            ExprKind::Member { target, name, .. } => {
                let target_value = self.eval_expr(target)?;
                let target_type = self
                    .lowered
                    .program
                    .info
                    .expr_types
                    .get(&target)
                    .cloned()
                    .unwrap_or(Type::Error);
                if let Type::BuiltinStruct(builtin) = &target_type {
                    let index = builtin_struct_field_index(*builtin, self.interner_text(name))
                        .ok_or_else(|| runtime_error(Code::RuntimeError, span, "unknown field"))?;
                    return match &target_value {
                        Value::Struct(_, fields) => fields.get(index).cloned().ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "invalid built-in struct field")
                        }),
                        Value::Null => Err(runtime_error(
                            Code::RuntimeNullObject,
                            span,
                            "member access on NULL",
                        )),
                        other => Err(runtime_error(
                            Code::RuntimeError,
                            span,
                            format!("member access on {}", other.type_name()),
                        )),
                    };
                }
                match target_value {
                    Value::Object(object) => {
                        let instance = object.borrow();
                        if !instance.alive {
                            return Err(runtime_error(
                                Code::RuntimeInvalidPointer,
                                span,
                                "object has been deleted",
                            ));
                        }
                        let slot = self
                            .lowered
                            .field_slot(instance.class_id, name)
                            .or_else(|| match &target_type {
                                Type::Struct(id) => self.lowered.field_slot(*id, name),
                                _ => None,
                            })
                            .ok_or_else(|| {
                                runtime_error(Code::RuntimeError, span, "unknown field")
                            })?;
                        instance.fields.get(slot).cloned().ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "invalid object field")
                        })
                    }
                    Value::Struct(id, fields) => {
                        let slot = self.lowered.field_slot(id, name).ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "unknown field")
                        })?;
                        fields.get(slot).cloned().ok_or_else(|| {
                            runtime_error(Code::RuntimeError, span, "invalid struct field")
                        })
                    }
                    Value::Null => Err(runtime_error(
                        Code::RuntimeNullObject,
                        span,
                        "member access on NULL",
                    )),
                    other => {
                        if let Type::BuiltinStruct(builtin) = target_type {
                            let index =
                                builtin_struct_field_index(builtin, self.interner_text(name))
                                    .ok_or_else(|| {
                                        runtime_error(Code::RuntimeError, span, "unknown field")
                                    })?;
                            if let Value::Struct(_, fields) = &other {
                                return fields.get(index).cloned().ok_or_else(|| {
                                    runtime_error(
                                        Code::RuntimeError,
                                        span,
                                        "invalid built-in struct field",
                                    )
                                });
                            }
                        }
                        Err(runtime_error(
                            Code::RuntimeError,
                            span,
                            format!("member access on {}", other.type_name()),
                        ))
                    }
                }
            }
            ExprKind::New {
                type_id,
                args,
                dims,
            } => self.eval_new(id, type_id, &args, &dims, span),
            ExprKind::Comma(items) => {
                let mut last = Value::Void;
                for item in items {
                    last = self.eval_expr(item)?;
                }
                Ok(last)
            }
            ExprKind::Cast { value, .. } => {
                let value = self.eval_expr(value)?;
                coerce(value, &result_type)
                    .map_err(|message| runtime_error(Code::RuntimeError, span, message))
            }
            ExprKind::SizeofType(type_id) => {
                if let Some(constant) = self.const_value(id) {
                    return Ok(constant);
                }
                let ty = self
                    .lowered
                    .program
                    .table
                    .type_cache
                    .get(&type_id)
                    .cloned()
                    .unwrap_or(Type::Error);
                let size = crate::check::checker::type_size(
                    &ty,
                    &self.lowered.program.table,
                    &self.lowered.program.info.layouts,
                )
                .unwrap_or(0);
                Ok(Value::Int(size as i64))
            }
            ExprKind::SizeofExpr(value) => {
                if let Some(constant) = self.const_value(id) {
                    return Ok(constant);
                }
                let _ = self.eval_expr(value)?;
                Ok(Value::Int(0))
            }
            ExprKind::InitList(_) => self.eval_initializer(id, &result_type, &[]),
        }
    }

    pub(crate) fn eval_initializer(
        &mut self,
        id: ExprId,
        target: &Type,
        dims_exprs: &[Option<ExprId>],
    ) -> Result<Value, Diagnostic> {
        let Some(expr) = self.lowered.program.tree.expr(id).cloned() else {
            return Err(runtime_error(
                Code::RuntimeError,
                Span::dummy(),
                "missing initializer",
            ));
        };
        if let ExprKind::InitList(items) = expr.kind {
            return self.eval_init_list(&items, target, dims_exprs, expr.span);
        }
        let value = self.eval_expr(id)?;
        coerce(value, target)
            .map_err(|message| runtime_error(Code::RuntimeError, expr.span, message))
    }

    fn eval_init_list(
        &mut self,
        items: &[ExprId],
        target: &Type,
        dims_exprs: &[Option<ExprId>],
        span: Span,
    ) -> Result<Value, Diagnostic> {
        match target {
            Type::Array(element) => {
                let mut base = (**element).clone();
                for _ in 0..dims_exprs.len().saturating_sub(1) {
                    if let Type::Array(inner) = base {
                        base = *inner;
                    }
                }
                let sizes: Vec<Option<i64>> = dims_exprs
                    .iter()
                    .map(|expr| expr.and_then(|id| self.const_int(id)))
                    .collect();
                if !sizes.is_empty() && sizes.first().is_some_and(Option::is_some) {
                    let mut requested = 1usize;
                    for size in sizes.iter().flatten() {
                        requested =
                            requested.saturating_mul(usize::try_from(*size).unwrap_or(usize::MAX));
                    }
                    let requested = requested.saturating_mul(std::mem::size_of::<Value>());
                    if !self.allocation_fits_new(requested) {
                        return Err(runtime_error(
                            Code::RuntimeLimitExceeded,
                            span,
                            format!(
                                "memory limit of {} bytes exceeded",
                                self.limits.max_memory_bytes
                            ),
                        ));
                    }
                }
                let mut elements =
                    if !sizes.is_empty() && sizes.first().is_some_and(Option::is_some) {
                        match self.make_array(&sizes, &base) {
                            Value::Array(array) => array.elements,
                            _ => Vec::new(),
                        }
                    } else {
                        Vec::new()
                    };
                if dimensions_unknown(dims_exprs) && elements.is_empty() {
                    for item in items {
                        let value = self.eval_initializer(*item, element, &[])?;
                        elements.push(value);
                    }
                } else {
                    for (index, item) in items.iter().enumerate() {
                        if let Some(slot) = elements.get_mut(index) {
                            *slot = self.eval_initializer(*item, element, &[])?;
                        }
                    }
                }
                Ok(Value::array(elements))
            }
            Type::Struct(id) => {
                let field_types: Vec<Type> = self
                    .lowered
                    .fields(*id)
                    .iter()
                    .map(|(_, ty)| ty.clone())
                    .collect();
                let mut fields: Vec<Value> = field_types
                    .iter()
                    .map(|ty| self.default_for_type(ty))
                    .collect();
                for (index, item) in items.iter().enumerate() {
                    if let (Some(slot), Some(field_ty)) =
                        (fields.get_mut(index), field_types.get(index))
                    {
                        *slot = self.eval_initializer(*item, field_ty, &[])?;
                    }
                }
                Ok(Value::Struct(*id, fields))
            }
            Type::Error | Type::Template(_) => {
                let mut elements = Vec::new();
                for item in items {
                    elements.push(self.eval_expr(*item)?);
                }
                Ok(Value::array(elements))
            }
            _ => {
                if let Some(first) = items.first() {
                    let value = self.eval_expr(*first)?;
                    coerce(value, target)
                        .map_err(|message| runtime_error(Code::RuntimeError, span, message))
                } else {
                    Ok(self.default_for_type(target))
                }
            }
        }
    }

    pub(crate) fn eval_binary(
        &mut self,
        op: BinaryOp,
        left: Value,
        right: Value,
        result_type: &Type,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let value = match op {
            BinaryOp::Add if is_string_value(&left) || is_string_value(&right) => {
                let left_units = match value_string_units(&left) {
                    Some(units) => units,
                    None => encode_units(&self.value_to_string(&left)?),
                };
                let right_units = match value_string_units(&right) {
                    Some(units) => units,
                    None => encode_units(&self.value_to_string(&right)?),
                };
                let mut units = left_units;
                units.extend_from_slice(&right_units);
                string_from_units(units)
            }
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => {
                let result = self.compare_values(op, &left, &right, span)?;
                Value::Bool(result)
            }
            op if op_is_arithmetic(op) => self.arithmetic(op, left, right, result_type, span)?,
            _ => {
                return Err(runtime_error(
                    Code::RuntimeError,
                    span,
                    "unsupported binary operator",
                ));
            }
        };
        coerce(value, result_type)
            .map_err(|message| runtime_error(Code::RuntimeError, span, message))
    }

    pub(crate) fn value_to_string(&self, value: &Value) -> Result<String, Diagnostic> {
        Ok(match value {
            Value::String(text) => text.clone(),
            Value::StringUtf16(units) => units_to_lossy_string(units),
            Value::Bool(flag) => if *flag { "true" } else { "false" }.to_owned(),
            Value::Int(number) => number.to_string(),
            Value::Uint(number) => number.to_string(),
            Value::Float(number) => format_double_default(*number),
            Value::Color(color) => crate::colors::color_to_string(*color, true),
            Value::Datetime(time) => time.to_string(),
            Value::Null | Value::Void => String::new(),
            other => {
                return Err(runtime_error(
                    Code::RuntimeError,
                    Span::dummy(),
                    format!("cannot convert {} to string", other.type_name()),
                ));
            }
        })
    }

    fn compare_values(
        &mut self,
        op: BinaryOp,
        left: &Value,
        right: &Value,
        span: Span,
    ) -> Result<bool, Diagnostic> {
        let ordering =
            if let (Some(a), Some(b)) = (value_string_units(left), value_string_units(right)) {
                match op {
                    BinaryOp::Eq => Some(a == b),
                    BinaryOp::Ne => Some(a != b),
                    BinaryOp::Lt => Some(a < b),
                    BinaryOp::Le => Some(a <= b),
                    BinaryOp::Gt => Some(a > b),
                    BinaryOp::Ge => Some(a >= b),
                    _ => None,
                }
            } else {
                match (left, right) {
                    (Value::Null, Value::Null) => {
                        Some(matches!(op, BinaryOp::Eq | BinaryOp::Le | BinaryOp::Ge))
                    }
                    (Value::Null, _) | (_, Value::Null) => match op {
                        BinaryOp::Eq => Some(false),
                        BinaryOp::Ne => Some(true),
                        _ => Some(false),
                    },
                    (Value::Function(a), Value::Function(b)) => match op {
                        BinaryOp::Eq => Some(a == b),
                        BinaryOp::Ne => Some(a != b),
                        _ => Some(false),
                    },
                    (Value::Object(a), Value::Object(b)) => match op {
                        BinaryOp::Eq => Some(Rc::ptr_eq(a, b)),
                        BinaryOp::Ne => Some(!Rc::ptr_eq(a, b)),
                        _ => Some(false),
                    },
                    _ => {
                        if let (Some(a), Some(b)) = (left.as_f64(), right.as_f64()) {
                            let both_integer = left.as_i128().is_some()
                                && right.as_i128().is_some()
                                && !matches!(left, Value::Float(_))
                                && !matches!(right, Value::Float(_));
                            if both_integer {
                                let a = left.as_i128().unwrap_or(0);
                                let b = right.as_i128().unwrap_or(0);
                                match op {
                                    BinaryOp::Eq => Some(a == b),
                                    BinaryOp::Ne => Some(a != b),
                                    BinaryOp::Lt => Some(a < b),
                                    BinaryOp::Le => Some(a <= b),
                                    BinaryOp::Gt => Some(a > b),
                                    BinaryOp::Ge => Some(a >= b),
                                    _ => None,
                                }
                            } else {
                                match op {
                                    BinaryOp::Eq => Some(a == b),
                                    BinaryOp::Ne => Some(a != b),
                                    BinaryOp::Lt => Some(a < b),
                                    BinaryOp::Le => Some(a <= b),
                                    BinaryOp::Gt => Some(a > b),
                                    BinaryOp::Ge => Some(a >= b),
                                    _ => None,
                                }
                            }
                        } else {
                            None
                        }
                    }
                }
            };
        ordering.ok_or_else(|| runtime_error(Code::RuntimeError, span, "values are not comparable"))
    }

    fn arithmetic(
        &mut self,
        op: BinaryOp,
        left: Value,
        right: Value,
        result_type: &Type,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        if matches!(result_type, Type::Float | Type::Double)
            || matches!(left, Value::Float(_))
            || matches!(right, Value::Float(_))
        {
            let a = left
                .as_f64()
                .ok_or_else(|| runtime_error(Code::RuntimeError, span, "non-numeric operand"))?;
            let b = right
                .as_f64()
                .ok_or_else(|| runtime_error(Code::RuntimeError, span, "non-numeric operand"))?;
            let result = match op {
                BinaryOp::Add => a + b,
                BinaryOp::Sub => a - b,
                BinaryOp::Mul => a * b,
                BinaryOp::Div => a / b,
                BinaryOp::Mod => a % b,
                _ => {
                    return Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "unsupported numeric operator",
                    ));
                }
            };
            return Ok(Value::Float(result));
        }
        let unsigned_target = matches!(
            result_type,
            Type::Uint | Type::Ulong | Type::Uchar | Type::Ushort
        );
        match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                let a = left.as_i128().ok_or_else(|| {
                    runtime_error(Code::RuntimeError, span, "non-integer operand")
                })?;
                let b = right.as_i128().ok_or_else(|| {
                    runtime_error(Code::RuntimeError, span, "non-integer operand")
                })?;
                let result = match op {
                    BinaryOp::Add => a.wrapping_add(b),
                    BinaryOp::Sub => a.wrapping_sub(b),
                    BinaryOp::Mul => a.wrapping_mul(b),
                    BinaryOp::Div => {
                        if b == 0 {
                            return Err(runtime_error(
                                Code::RuntimeDivisionByZero,
                                span,
                                "division by zero",
                            ));
                        }
                        a.wrapping_div(b)
                    }
                    BinaryOp::Mod => {
                        if b == 0 {
                            return Err(runtime_error(
                                Code::RuntimeDivisionByZero,
                                span,
                                "division by zero",
                            ));
                        }
                        a.wrapping_rem(b)
                    }
                    _ => {
                        return Err(runtime_error(
                            Code::RuntimeError,
                            span,
                            "unsupported integer operator",
                        ));
                    }
                };
                if unsigned_target {
                    Ok(Value::Uint(result as u64))
                } else {
                    Ok(Value::Int(result as i64))
                }
            }
            BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor => {
                let a = left.as_i128().unwrap_or(0);
                let b = right.as_i128().unwrap_or(0);
                let shift = u32::try_from((b as u64) & 63).unwrap_or(0);
                let result: i64 = match op {
                    BinaryOp::Shl => (a as u64).wrapping_shl(shift) as i64,
                    BinaryOp::Shr => {
                        if unsigned_target {
                            (a as u64).wrapping_shr(shift) as i64
                        } else {
                            (a as i64).wrapping_shr(shift)
                        }
                    }
                    BinaryOp::BitAnd => (a & b) as i64,
                    BinaryOp::BitOr => (a | b) as i64,
                    BinaryOp::BitXor => (a ^ b) as i64,
                    _ => 0,
                };
                if unsigned_target {
                    Ok(Value::Uint(result as u64))
                } else {
                    Ok(Value::Int(result))
                }
            }
            _ => Err(runtime_error(
                Code::RuntimeError,
                span,
                "unsupported operator",
            )),
        }
    }

    // ------------------------------------------------------------------ calls

    fn eval_new(
        &mut self,
        expr_id: ExprId,
        type_id: TypeId,
        args: &[ExprId],
        dims: &[ExprId],
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let base = self
            .lowered
            .program
            .table
            .type_cache
            .get(&type_id)
            .cloned()
            .unwrap_or(Type::Error);
        if !dims.is_empty() {
            let mut sizes = Vec::with_capacity(dims.len());
            let mut requested = 1usize;
            for dim in dims {
                let value = self.eval_expr(*dim)?;
                let size = value
                    .as_i64()
                    .ok_or_else(|| invalid_new(span, "array size must be an integer"))?;
                if size > 0 {
                    requested =
                        requested.saturating_mul(usize::try_from(size).unwrap_or(usize::MAX));
                }
                sizes.push(Some(size));
            }
            let requested = requested.saturating_mul(std::mem::size_of::<Value>());
            if !self.allocation_fits_new(requested) {
                return Err(runtime_error(
                    Code::RuntimeLimitExceeded,
                    span,
                    format!(
                        "memory limit of {} bytes exceeded",
                        self.limits.max_memory_bytes
                    ),
                ));
            }
            return Ok(self.make_array(&sizes, &base));
        }
        let Type::Struct(class_id) = base else {
            return Err(invalid_new(span, "new needs a class or struct type"));
        };
        let is_class = self
            .lowered
            .program
            .table
            .type_defs
            .get(class_id as usize)
            .is_some_and(|def| def.is_class());
        let fields: Vec<Value> = self.initial_fields(class_id, span, 0)?;
        let initial = if is_class {
            self.allocate_object(class_id, fields, span)?
        } else {
            Value::Struct(class_id, fields)
        };
        let constructor = self.lowered.program.info.resolutions.get(&span).copied();
        if let Some(fid) = constructor {
            let call_args = self.eval_user_args(fid, args, span)?;
            let temp = LValue::TempSlot(Rc::new(RefCell::new(initial)));
            let _ = self.invoke_user(fid, call_args, Some(temp.clone()), span)?;
            let value = self.read_lvalue(&temp, span)?;
            let _ = expr_id;
            return Ok(value);
        }
        if !args.is_empty() {
            return Err(invalid_new(span, "no constructor matches arguments"));
        }
        Ok(initial)
    }

    fn eval_call(
        &mut self,
        call_id: ExprId,
        callee: ExprId,
        args: &[ExprId],
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let target = self
            .lowered
            .call_targets
            .get(&call_id)
            .cloned()
            .unwrap_or(CallTarget::Indirect);
        match target {
            CallTarget::User(fid) => {
                let call_args = self.eval_user_args(fid, args, span)?;
                self.invoke_user(fid, call_args, None, span)
            }
            CallTarget::Method(fid) => {
                let Some(Expr {
                    kind: ExprKind::Member { target, .. },
                    ..
                }) = self.lowered.program.tree.expr(callee).cloned()
                else {
                    return Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "malformed method call",
                    ));
                };
                let receiver = match self.eval_lvalue(target) {
                    Ok(lvalue) => lvalue,
                    Err(_) => {
                        let value = self.eval_expr(target)?;
                        LValue::TempSlot(Rc::new(RefCell::new(value)))
                    }
                };
                let receiver_value = self.read_lvalue(&receiver, span)?;
                if matches!(receiver_value, Value::Null) {
                    return Err(runtime_error(
                        Code::RuntimeNullObject,
                        span,
                        "method called on NULL object",
                    ));
                }
                let call_args = self.eval_user_args(fid, args, span)?;
                self.invoke_user(fid, call_args, Some(receiver), span)
            }
            CallTarget::Builtin(id) => {
                let refs = builtins::ref_args(id);
                let mut call_args = Vec::with_capacity(args.len());
                for (index, arg) in args.iter().enumerate() {
                    if refs.contains(&index) {
                        let lvalue = self.eval_lvalue(*arg)?;
                        let value = self.read_lvalue(&lvalue, span)?;
                        call_args.push(CallArg {
                            value,
                            lvalue: Some(lvalue),
                        });
                    } else {
                        call_args.push(CallArg {
                            value: self.eval_expr(*arg)?,
                            lvalue: None,
                        });
                    }
                }
                let result = builtins::invoke(self, id, &mut call_args, span)?;
                for arg in &call_args {
                    if let Some(lvalue) = &arg.lvalue {
                        self.write_lvalue(lvalue, arg.value.clone(), span)?;
                    }
                }
                Ok(result)
            }
            CallTarget::ArraySize => {
                let Some(Expr {
                    kind: ExprKind::Member { target, .. },
                    ..
                }) = self.lowered.program.tree.expr(callee).cloned()
                else {
                    return Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "malformed array size call",
                    ));
                };
                let value = match self.eval_lvalue(target) {
                    Ok(lvalue) => self.read_lvalue(&lvalue, span)?,
                    Err(_) => self.eval_expr(target)?,
                };
                match value {
                    Value::Array(array) => Ok(Value::Int(array.elements.len() as i64)),
                    other => Err(runtime_error(
                        Code::RuntimeInvalidArguments,
                        span,
                        format!("array.Size() called on {}", other.type_name()),
                    )),
                }
            }
            CallTarget::StringMethod(method) => {
                let Some(Expr {
                    kind: ExprKind::Member { target, .. },
                    ..
                }) = self.lowered.program.tree.expr(callee).cloned()
                else {
                    return Err(runtime_error(
                        Code::RuntimeError,
                        span,
                        "malformed string method call",
                    ));
                };
                let receiver_lvalue = self.eval_lvalue(target).ok();
                let receiver = if let Some(lvalue) = &receiver_lvalue {
                    self.read_lvalue(lvalue, span)?
                } else {
                    self.eval_expr(target)?
                };
                let mut text = match receiver {
                    Value::String(text) => encode_units(&text),
                    Value::StringUtf16(units) => units,
                    other => {
                        return Err(runtime_error(
                            Code::RuntimeInvalidArguments,
                            span,
                            format!("string method called on {}", other.type_name()),
                        ));
                    }
                };
                let refs = builtins::string_method_ref_args(method);
                let mut call_args = Vec::with_capacity(args.len());
                for (index, arg) in args.iter().enumerate() {
                    if refs.contains(&index) {
                        let lvalue = self.eval_lvalue(*arg)?;
                        let value = self.read_lvalue(&lvalue, span)?;
                        call_args.push(CallArg {
                            value,
                            lvalue: Some(lvalue),
                        });
                    } else {
                        call_args.push(CallArg {
                            value: self.eval_expr(*arg)?,
                            lvalue: None,
                        });
                    }
                }
                let result =
                    builtins::string_method(self, method, &mut text, &mut call_args, span)?;
                for arg in &call_args {
                    if let Some(lvalue) = &arg.lvalue {
                        self.write_lvalue(lvalue, arg.value.clone(), span)?;
                    }
                }
                if builtins::string_method_mutates_receiver(method)
                    && let Some(lvalue) = &receiver_lvalue
                {
                    self.write_lvalue(lvalue, string_from_units(text), span)?;
                }
                Ok(result)
            }
            CallTarget::Unsupported(name) => {
                let _ = self.eval_arg_values(args)?;
                Err(runtime_error(
                    Code::RuntimeUnsupported,
                    span,
                    format!("built-in '{name}' is not implemented in stage 3"),
                ))
            }
            CallTarget::Indirect => {
                let function_id = self.resolve_indirect_function(callee, span)?;
                let call_args = self.eval_user_args(function_id, args, span)?;
                self.invoke_user(function_id, call_args, None, span)
            }
        }
    }

    fn resolve_indirect_function(
        &mut self,
        callee: ExprId,
        span: Span,
    ) -> Result<FunctionId, Diagnostic> {
        let value = self.eval_expr(callee)?;
        match value {
            Value::Function(id) => Ok(id),
            Value::Null => Err(runtime_error(
                Code::RuntimeNullObject,
                span,
                "NULL function pointer",
            )),
            other => Err(runtime_error(
                Code::RuntimeError,
                span,
                format!("{} is not callable", other.type_name()),
            )),
        }
    }

    pub(crate) fn eval_arg_values(&mut self, args: &[ExprId]) -> Result<Vec<Value>, Diagnostic> {
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval_expr(*arg)?);
        }
        Ok(values)
    }

    fn eval_user_args(
        &mut self,
        fid: FunctionId,
        args: &[ExprId],
        span: Span,
    ) -> Result<Vec<CallArg>, Diagnostic> {
        let params: Vec<(bool, Type)> = self
            .lowered
            .program
            .table
            .functions
            .get(fid as usize)
            .map(|func| {
                func.params
                    .iter()
                    .map(|param| (param.is_reference, param.type_.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let mut result = Vec::with_capacity(args.len());
        for (index, arg) in args.iter().enumerate() {
            let is_ref = params
                .get(index)
                .is_some_and(|(is_ref, ty)| *is_ref || matches!(ty, Type::Array(_)));
            if is_ref {
                let lvalue = self.eval_lvalue(*arg)?;
                let value = self.read_lvalue(&lvalue, span)?;
                result.push(CallArg {
                    value,
                    lvalue: Some(lvalue),
                });
            } else {
                result.push(CallArg {
                    value: self.eval_expr(*arg)?,
                    lvalue: None,
                });
            }
        }
        Ok(result)
    }

    fn invoke_user(
        &mut self,
        fid: FunctionId,
        mut args: Vec<CallArg>,
        receiver: Option<LValue>,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        if self.frames.len() >= self.limits.max_call_depth {
            return Err(runtime_error(
                Code::RuntimeCallDepth,
                span,
                format!(
                    "call depth limit of {} exceeded",
                    self.limits.max_call_depth
                ),
            ));
        }
        let Some(mut func) = self
            .lowered
            .program
            .table
            .functions
            .get(fid as usize)
            .cloned()
        else {
            return Err(runtime_error(Code::RuntimeError, span, "unknown function"));
        };
        let inherited_this = if receiver.is_none()
            && func.owner.is_some()
            && !matches!(func.kind, FunctionKind::Free)
        {
            self.frames
                .last()
                .and_then(|frame| frame.this_target.clone())
        } else {
            None
        };
        let this_target = receiver.or(inherited_this);
        if func.kind == FunctionKind::Method
            && let Some(target) = &this_target
            && let Ok(Value::Object(object)) = self.read_lvalue(target, span)
        {
            let actual_class = object.borrow().class_id;
            if func.owner != Some(actual_class) {
                let candidates = self
                    .lowered
                    .program
                    .table
                    .lookup_methods(actual_class, func.name);
                for candidate_id in candidates {
                    if let Some(candidate) = self
                        .lowered
                        .program
                        .table
                        .functions
                        .get(candidate_id as usize)
                    {
                        let same_signature = candidate.params.len() == func.params.len()
                            && candidate
                                .params
                                .iter()
                                .zip(func.params.iter())
                                .all(|(a, b)| a.type_ == b.type_);
                        if same_signature
                            && (candidate.modifiers.is_override || candidate.is_virtual)
                            && candidate.owner != func.owner
                        {
                            let chosen = candidate.clone();
                            func = chosen;
                            break;
                        }
                    }
                }
            }
        }
        if let Some(target) = &this_target {
            let value = self.read_lvalue(target, span)?;
            match &value {
                Value::Null => {
                    return Err(runtime_error(
                        Code::RuntimeNullObject,
                        span,
                        "method called on NULL object",
                    ));
                }
                Value::Object(object) if !object.borrow().alive => {
                    return Err(runtime_error(
                        Code::RuntimeInvalidPointer,
                        span,
                        "method called on a deleted object",
                    ));
                }
                _ => {}
            }
        }
        self.frames.push(Frame {
            locals: HashMap::new(),
            refs: HashMap::new(),
            owned_locals: Vec::new(),
            this_target,
            return_type: func.ret.clone(),
            function: Some(func.id),
        });
        self.debug_enter_function(func.id, span);
        let profiled = self.profile_enter_function(span, func.span);
        let preparation = self.bind_parameters(&func, &mut args, span).and_then(|_| {
            if func.kind == FunctionKind::Constructor {
                self.run_constructor_initializers(&func, span)
            } else {
                Ok(())
            }
        });
        let outcome = match preparation {
            Ok(()) => {
                if let Some(body) = &func.body {
                    let mut last = Flow::Normal;
                    let mut error = None;
                    for stmt in body {
                        match self.exec_stmt(*stmt) {
                            Ok(Flow::Return(value)) => {
                                last = Flow::Return(value);
                                break;
                            }
                            Ok(Flow::Normal) => {}
                            Ok(Flow::Break | Flow::Continue) => {}
                            Err(found) => {
                                error = Some(found);
                                break;
                            }
                        }
                    }
                    match error {
                        Some(error) => Err(error),
                        None => match last {
                            Flow::Return(value) => coerce(value, &func.ret).map_err(|message| {
                                runtime_error(Code::RuntimeError, span, message)
                            }),
                            _ => {
                                if func.ret.is_void() {
                                    Ok(Value::Void)
                                } else {
                                    Ok(self.default_for_type(&func.ret))
                                }
                            }
                        },
                    }
                } else if func.ret.is_void() {
                    Ok(Value::Void)
                } else {
                    Ok(self.default_for_type(&func.ret))
                }
            }
            Err(error) => Err(error),
        };
        self.profile_exit(profiled);
        self.debug_leave_function();
        self.release_frame();
        outcome
    }

    fn run_constructor_initializers(
        &mut self,
        func: &crate::check::table::FuncDef,
        span: Span,
    ) -> Result<(), Diagnostic> {
        let Some(owner) = func.owner else {
            return Ok(());
        };
        let Some(initializers) = self
            .lowered
            .program
            .table
            .functions
            .get(func.id as usize)
            .map(|f| f.initializers.clone())
        else {
            return Ok(());
        };
        for initializer in initializers {
            let name = initializer.name;
            // A member initializer assigns a field of this object.
            if let Some(slot) = self.lowered.field_slot(owner, name).or_else(|| {
                self.frames
                    .last()
                    .and_then(|frame| frame.this_target.clone())
                    .and_then(|target| {
                        let value = self.read_lvalue(&target, span).ok()?;
                        match value {
                            Value::Object(object) => {
                                let class_id = object.borrow().class_id;
                                self.lowered.field_slot(class_id, name)
                            }
                            _ => None,
                        }
                    })
            }) {
                let field_type = self
                    .lowered
                    .fields(owner)
                    .get(slot)
                    .map(|(_, ty)| ty.clone())
                    .unwrap_or(Type::Int);
                let value = if let Some(expr) = initializer.value {
                    self.eval_initializer(expr, &field_type, &[])?
                } else {
                    let args = self.eval_arg_values(&initializer.args)?;
                    let first = args
                        .first()
                        .cloned()
                        .unwrap_or(self.default_for_type(&field_type));
                    coerce(first, &field_type)
                        .map_err(|message| runtime_error(Code::RuntimeError, span, message))?
                };
                let lvalue = self.this_field_lvalue(owner, name, span)?;
                self.write_lvalue(&lvalue, value, span)?;
                continue;
            }
            // Otherwise it names a base class constructor (or a delegated constructor).
            let args = self.eval_arg_values(&initializer.args)?;
            let call_args: Vec<CallArg> = args
                .into_iter()
                .map(|value| CallArg {
                    value,
                    lvalue: None,
                })
                .collect();
            let target_class = self
                .lowered
                .program
                .table
                .type_defs
                .iter()
                .find(|def| def.name == name)
                .map(|def| def.id)
                .unwrap_or(owner);
            let constructors = self.lowered.program.table.lookup_constructors(target_class);
            if let Some((chosen, _)) = self.pick_overload(constructors, &call_args, span) {
                let this_target = self
                    .frames
                    .last()
                    .and_then(|frame| frame.this_target.clone());
                if let Some(this_target) = this_target {
                    self.invoke_user(chosen, call_args, Some(this_target), span)?;
                }
            }
        }
        Ok(())
    }

    fn pick_overload(
        &self,
        candidates: Vec<FunctionId>,
        args: &[CallArg],
        span: Span,
    ) -> Option<(FunctionId, Type)> {
        let mut best: Option<FunctionId> = None;
        for fid in candidates {
            let Some(func) = self.lowered.program.table.functions.get(fid as usize) else {
                continue;
            };
            if args.len() < func.required_params() || args.len() > func.params.len() {
                continue;
            }
            let ok = args.iter().enumerate().all(|(index, arg)| {
                func.params
                    .get(index)
                    .is_some_and(|param| self.assignable_runtime(&arg.value, &param.type_))
            });
            if ok {
                best = Some(fid);
                break;
            }
        }
        let _ = span;
        best.map(|fid| {
            let ret = self
                .lowered
                .program
                .table
                .functions
                .get(fid as usize)
                .map_or(Type::Void, |func| func.ret.clone());
            (fid, ret)
        })
    }

    fn assignable_runtime(&self, value: &Value, target: &Type) -> bool {
        match (value, target) {
            (_, Type::Error | Type::Template(_)) => true,
            (
                Value::Int(_)
                | Value::Uint(_)
                | Value::Float(_)
                | Value::Bool(_)
                | Value::Color(_)
                | Value::Datetime(_),
                ty,
            ) if ty.is_numeric() => true,
            (Value::String(_) | Value::StringUtf16(_), Type::String) => true,
            (Value::Object(_) | Value::Null, Type::Struct(_)) => true,
            (Value::Array(_), Type::Array(_)) => true,
            _ => false,
        }
    }

    fn bind_parameters(
        &mut self,
        func: &crate::check::table::FuncDef,
        args: &mut [CallArg],
        span: Span,
    ) -> Result<(), Diagnostic> {
        let param_count = func.params.len();
        for index in 0..param_count {
            let Some(param) = func.params.get(index).cloned() else {
                continue;
            };
            let Some(local_id) = self
                .lowered
                .program
                .bindings
                .declarations
                .get(&param.span)
                .copied()
            else {
                continue;
            };
            if let Some(arg) = args.get_mut(index) {
                if (param.is_reference || matches!(param.type_, Type::Array(_)))
                    && arg.lvalue.is_some()
                {
                    if let Some(lvalue) = &arg.lvalue
                        && let Some(frame) = self.frames.last_mut()
                    {
                        frame.refs.insert(local_id, lvalue.clone());
                    }
                } else {
                    let value = coerce(arg.value.clone(), &param.type_)
                        .map_err(|message| runtime_error(Code::RuntimeError, span, message))?;
                    self.set_frame_local(local_id, value, span)?;
                }
            } else if let Some(default) = param.default_expr {
                let value = self.eval_initializer(default, &param.type_, &[])?;
                self.set_frame_local(local_id, value, span)?;
            } else {
                return Err(runtime_error(
                    Code::RuntimeInvalidArguments,
                    span,
                    format!("missing argument {} for function call", index + 1),
                ));
            }
        }
        let _ = span;
        Ok(())
    }

    // ------------------------------------------------------------------ statements

    fn exec_stmt(&mut self, id: StmtId) -> Result<Flow, Diagnostic> {
        let stmt =
            self.lowered.program.tree.stmt(id).cloned().ok_or_else(|| {
                runtime_error(Code::RuntimeError, Span::dummy(), "missing statement")
            })?;
        let span = stmt.span;
        let profiled = self.profile_enter_statement(span);
        let result = self.exec_stmt_inner(span, stmt.kind);
        self.profile_exit(profiled);
        match &result {
            Ok(_) => self.debug_after_statement(span),
            Err(error) => self.debug_failed(span, error),
        }
        result
    }

    fn exec_stmt_inner(&mut self, span: Span, kind: StmtKind) -> Result<Flow, Diagnostic> {
        self.tick(span)?;
        self.debug_before_statement(span)?;
        match kind {
            StmtKind::Error | StmtKind::Empty => Ok(Flow::Normal),
            StmtKind::Expr(expr) => {
                let _ = self.eval_expr(expr)?;
                Ok(Flow::Normal)
            }
            StmtKind::Decl(var) => {
                self.exec_var_decl(&var, span)?;
                Ok(Flow::Normal)
            }
            StmtKind::Block(stmts) => {
                for child in stmts {
                    let flow = self.exec_stmt(child)?;
                    if !matches!(flow, Flow::Normal) {
                        return Ok(flow);
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let condition_value = self.eval_expr(condition)?;
                if condition_value.truthy() {
                    self.exec_stmt(then_branch)
                } else if let Some(else_branch) = else_branch {
                    self.exec_stmt(else_branch)
                } else {
                    Ok(Flow::Normal)
                }
            }
            StmtKind::While { condition, body } => {
                loop {
                    self.tick(span)?;
                    let condition_value = self.eval_expr(condition)?;
                    if !condition_value.truthy() {
                        break;
                    }
                    match self.exec_stmt(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(value) => return Ok(Flow::Return(value)),
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::DoWhile { body, condition } => {
                loop {
                    self.tick(span)?;
                    match self.exec_stmt(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(value) => return Ok(Flow::Return(value)),
                    }
                    let condition_value = self.eval_expr(condition)?;
                    if !condition_value.truthy() {
                        break;
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::For {
                init,
                condition,
                step,
                body,
            } => {
                match init {
                    Some(ForInit::Expr(expr)) => {
                        let _ = self.eval_expr(expr)?;
                    }
                    Some(ForInit::Decl(var)) => {
                        self.exec_var_decl(&var, span)?;
                    }
                    None => {}
                }
                loop {
                    self.tick(span)?;
                    if let Some(condition) = condition {
                        let condition_value = self.eval_expr(condition)?;
                        if !condition_value.truthy() {
                            break;
                        }
                    }
                    match self.exec_stmt(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(value) => return Ok(Flow::Return(value)),
                    }
                    if let Some(step) = step {
                        let _ = self.eval_expr(step)?;
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::Switch { value, cases } => {
                let switch_value = self.eval_expr(value)?;
                let mut start: Option<usize> = None;
                let mut default_index: Option<usize> = None;
                for (index, case) in cases.iter().enumerate() {
                    if let Some(label) = case.label {
                        let label_value = self.eval_expr(label)?;
                        if values_equal(&switch_value, &label_value) {
                            start = Some(index);
                            break;
                        }
                    } else {
                        default_index = Some(index);
                    }
                }
                if let Some(first) = start.or(default_index) {
                    for case in cases.iter().skip(first) {
                        for child in &case.stmts {
                            match self.exec_stmt(*child)? {
                                Flow::Normal => {}
                                Flow::Break => return Ok(Flow::Normal),
                                Flow::Continue => return Ok(Flow::Continue),
                                Flow::Return(value) => return Ok(Flow::Return(value)),
                            }
                        }
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            StmtKind::Return(value) => {
                let result = if let Some(value) = value {
                    let value = self.eval_expr(value)?;
                    let return_type = self
                        .frames
                        .last()
                        .map(|frame| frame.return_type.clone())
                        .unwrap_or(Type::Void);
                    coerce(value, &return_type)
                        .map_err(|message| runtime_error(Code::RuntimeError, span, message))?
                } else {
                    Value::Void
                };
                Ok(Flow::Return(result))
            }
            StmtKind::Delete(target) => {
                let lvalue = self.eval_lvalue(target).ok();
                let value = if let Some(lvalue) = &lvalue {
                    self.read_lvalue(lvalue, span)?
                } else {
                    self.eval_expr(target)?
                };
                match value {
                    Value::Object(object) => {
                        let mut instance = object.borrow_mut();
                        if instance.alive {
                            instance.charge.release();
                            instance.alive = false;
                            instance.fields.clear();
                        }
                    }
                    Value::Array(_) => {
                        if let Some(lvalue) = lvalue {
                            self.write_lvalue(&lvalue, Value::dynamic_array(Vec::new()), span)?;
                        }
                    }
                    Value::Null => {}
                    other => {
                        return Err(runtime_error(
                            Code::RuntimeInvalidPointer,
                            span,
                            format!("cannot delete {}", other.type_name()),
                        ));
                    }
                }
                Ok(Flow::Normal)
            }
        }
    }

    fn exec_var_decl(&mut self, var: &VarDecl, span: Span) -> Result<(), Diagnostic> {
        let base = self
            .lowered
            .program
            .table
            .type_cache
            .get(&var.type_id)
            .cloned()
            .unwrap_or(Type::Int);
        for decl in &var.decls {
            let dims_exprs: Vec<Option<ExprId>> = decl.dims.iter().map(|dim| dim.size).collect();
            let mut target = base.clone();
            for _ in &dims_exprs {
                target = Type::Array(Box::new(target));
            }
            let local_id = self
                .lowered
                .program
                .bindings
                .declarations
                .get(&decl.span)
                .copied();
            let local_info = local_id.and_then(|id| {
                self.lowered
                    .program
                    .bindings
                    .locals
                    .get(id as usize)
                    .cloned()
            });
            let is_static = local_info.as_ref().is_some_and(|info| info.is_static);
            let kind = local_info.as_ref().map(|info| info.kind);
            if matches!(kind, Some(LocalKind::Parameter)) {
                // Parameters are bound at call entry; nothing to execute here.
                continue;
            }
            let Some(local_id) = local_id else {
                continue;
            };
            if is_static && let Some(existing) = self.statics.get(&local_id).cloned() {
                if let Some(frame) = self.frames.last_mut() {
                    frame.locals.insert(local_id, existing);
                }
                continue;
            }
            let value = if let Some(args) = &decl.ctor_args {
                let initial = self.initial_type_value(&target, false, decl.span, 0)?;
                if let Some(fid) = self
                    .lowered
                    .program
                    .info
                    .resolutions
                    .get(&decl.span)
                    .copied()
                {
                    let call_args = self.eval_user_args(fid, args, decl.span)?;
                    let temp = LValue::TempSlot(Rc::new(RefCell::new(initial)));
                    self.invoke_user(fid, call_args, Some(temp.clone()), decl.span)?;
                    self.read_lvalue(&temp, decl.span)?
                } else {
                    if !args.is_empty() {
                        return Err(runtime_error(
                            Code::RuntimeInvalidArguments,
                            decl.span,
                            "no constructor matches arguments",
                        ));
                    }
                    initial
                }
            } else if let Some(init) = decl.init {
                self.eval_initializer(init, &target, &dims_exprs)?
            } else {
                self.initial_decl_value(&base, &dims_exprs, decl.is_pointer, decl.span)?
            };
            if is_static {
                self.insert_static_local(local_id, value, decl.span)?;
            } else {
                self.set_frame_local(local_id, value, decl.span)?;
            }
        }
        let _ = span;
        Ok(())
    }

    // ------------------------------------------------------------------ indicator lifecycle

    fn host_bars(&self) -> Vec<Bar> {
        self.host_ref()
            .bars(self.host_ref().symbol(), self.host_ref().period())
            .map(|bars| bars.to_vec())
            .unwrap_or_default()
    }

    /// A price array of `OnCalculate`. The terminal owns it: it is bound by reference and is
    /// no part of the script's memory, however long the history is.
    fn terminal_series(values: Vec<Value>, default: Value) -> CallArg {
        let array = Self::array_from_values(values, default);
        CallArg {
            value: Value::Void,
            lvalue: Some(LValue::TempSlot(Rc::new(RefCell::new(array)))),
        }
    }

    fn array_from_values(values: Vec<Value>, default: Value) -> Value {
        // OnCalculate price arrays are terminal timeseries; their indexing direction is still
        // whatever the script sets with ArraySetAsSeries.
        Value::Array(super::value::ArrayValue {
            elements: values,
            is_series: true,
            as_series: false,
            dynamic: true,
            is_buffer: false,
            default_element: Box::new(default),
        })
    }

    fn prepare_indicator_buffers(
        &mut self,
        old_times: &[i64],
        times: &[i64],
        carried: Option<usize>,
        previous: &[IndicatorBuffer],
    ) -> Result<(), Diagnostic> {
        let bindings: Vec<(usize, BufferBinding)> = self
            .indicator
            .buffers
            .iter()
            .enumerate()
            .filter_map(|(index, binding)| binding.clone().map(|binding| (index, binding)))
            .collect();
        for (buffer_index, binding) in bindings {
            let old = previous
                .iter()
                .find(|buffer| buffer.index == buffer_index)
                .map(|buffer| buffer.values.as_slice())
                .unwrap_or(&[]);
            let as_series = matches!(
                self.read_lvalue(&binding.lvalue, Span::dummy()),
                Ok(Value::Array(array)) if array.as_series
            );
            // A value stays with its bar, wherever the bar now is.
            let elements: Vec<Value> = times
                .iter()
                .enumerate()
                .map(|(index, time)| {
                    let from = match carried {
                        Some(dropped) => Some(index.saturating_add(dropped)),
                        None => old_times.binary_search(time).ok(),
                    };
                    let value = from.and_then(|from| old.get(from)).copied();
                    Value::Float(value.unwrap_or(0.0))
                })
                .collect();
            let array = Value::Array(super::value::ArrayValue {
                elements,
                is_series: false,
                as_series,
                dynamic: true,
                is_buffer: true,
                default_element: Box::new(Value::Float(0.0)),
            });
            self.write_lvalue(&binding.lvalue, array, Span::dummy())?;
        }
        Ok(())
    }

    fn read_indicator_buffers(&self) -> Result<Vec<IndicatorBuffer>, Diagnostic> {
        let mut out = Vec::new();
        for (index, binding) in self.indicator.buffers.iter().enumerate() {
            let Some(binding) = binding else {
                continue;
            };
            let value = self.read_lvalue(&binding.lvalue, Span::dummy())?;
            let values = match value {
                Value::Array(array) => array
                    .elements
                    .iter()
                    .map(|element| element.as_f64().unwrap_or(f64::NAN))
                    .collect(),
                _ => Vec::new(),
            };
            out.push(IndicatorBuffer {
                index,
                kind: binding.kind,
                values,
            });
        }
        Ok(out)
    }

    fn applied_price_array(bars: &[Bar], applied_price: i32) -> Vec<Value> {
        bars.iter()
            .map(|bar| {
                let price = match applied_price {
                    2 => bar.open,
                    3 => bar.high,
                    4 => bar.low,
                    5 => (bar.high + bar.low) / 2.0,
                    6 => (bar.high + bar.low + bar.close) / 3.0,
                    7 => (bar.high + bar.low + 2.0 * bar.close) / 4.0,
                    _ => bar.close,
                };
                Value::Float(price)
            })
            .collect()
    }

    /// Sets a named global (used for `iCustom` input overrides after globals are initialised).
    pub fn set_global_by_name(&mut self, name: &str, value: Value) -> bool {
        if self.ensure_globals().is_err() {
            return false;
        }
        for (index, global) in self.lowered.program.table.globals.iter().enumerate() {
            if self.lowered.program.interner.resolve(global.name) == name {
                let Ok(coerced) = coerce(value, &global.type_) else {
                    return false;
                };
                if let Some(slot) = self.globals.get(index).cloned() {
                    let span = self
                        .lowered
                        .program
                        .table
                        .globals
                        .get(index)
                        .map_or(Span::dummy(), |global| global.span);
                    return self
                        .write_lvalue(&LValue::Slot(slot), coerced, span)
                        .is_ok();
                }
                return false;
            }
        }
        false
    }

    /// Runs `OnInit`, returning its integer result (`0` = INIT_SUCCEEDED when absent).
    pub fn run_on_init(&mut self) -> Result<i64, Diagnostic> {
        self.begin_call(Span::dummy())?;
        self.ensure_globals()?;
        let Some(function) = self.lowered.indicator.on_init else {
            return Ok(0);
        };
        let value = self.invoke_user(function, Vec::new(), None, Span::dummy())?;
        Ok(value.as_i64().unwrap_or(0))
    }

    /// Runs `OnTimer` if the program defines it.
    pub fn run_on_timer(&mut self) -> Result<(), Diagnostic> {
        self.begin_call(Span::dummy())?;
        self.ensure_globals()?;
        let Some(function) = self.lowered.indicator.on_timer else {
            return Ok(());
        };
        let _ = self.invoke_user(function, Vec::new(), None, Span::dummy())?;
        Ok(())
    }

    /// Runs `OnChartEvent(id, lparam, dparam, sparam)` if defined.
    pub fn run_on_chart_event(
        &mut self,
        id: i64,
        lparam: i64,
        dparam: f64,
        sparam: &str,
    ) -> Result<(), Diagnostic> {
        self.begin_call(Span::dummy())?;
        self.ensure_globals()?;
        let Some(function) = self.lowered.indicator.on_chart_event else {
            return Ok(());
        };
        let args = vec![
            CallArg {
                value: Value::Int(id),
                lvalue: None,
            },
            CallArg {
                value: Value::Int(lparam),
                lvalue: None,
            },
            CallArg {
                value: Value::Float(dparam),
                lvalue: None,
            },
            CallArg {
                value: Value::String(sparam.to_owned()),
                lvalue: None,
            },
        ];
        let _ = self.invoke_user(function, args, None, Span::dummy())?;
        Ok(())
    }

    /// Pops the next queued `EventChartCustom` callback (id `CHARTEVENT_CUSTOM + custom_id`).
    pub fn take_chart_custom_event(&mut self) -> Option<(i64, i64, f64, String)> {
        if self.indicator.custom_events.is_empty() {
            None
        } else {
            Some(self.indicator.custom_events.remove(0))
        }
    }

    /// Configured timer interval in milliseconds (set by EventSetTimer/EventSetMillisecondTimer).
    pub fn timer_interval_ms(&self) -> Option<i64> {
        self.indicator.timer_ms
    }

    /// True when the current timer was created by EventSetMillisecondTimer.
    pub fn timer_is_millisecond(&self) -> bool {
        self.indicator.timer_millisecond
    }

    /// Runs `OnDeinit(reason)` after setting `_UninitReason`.
    pub fn run_on_deinit(&mut self, reason: i64) -> Result<(), Diagnostic> {
        self.begin_call(Span::dummy())?;
        self.indicator.uninit_reason = reason;
        let Some(function) = self.lowered.indicator.on_deinit else {
            return Ok(());
        };
        let args = vec![CallArg {
            value: Value::Int(reason),
            lvalue: None,
        }];
        let _ = self.invoke_user(function, args, None, Span::dummy())?;
        Ok(())
    }

    /// Runs one `OnCalculate` pass using the host's current bars (`symbol()`/`period()`).
    /// Bound buffers are resized and zero-filled before the call; after the call their values
    /// are returned as oldest-first snapshots. The caller supplies `prev_calculated` and stores
    /// the returned value for the next call.
    pub fn run_on_calculate(
        &mut self,
        prev_calculated: i64,
    ) -> Result<IndicatorResult, Diagnostic> {
        self.begin_call(Span::dummy())?;
        self.ensure_globals()?;
        let Some(function) = self.lowered.indicator.on_calculate else {
            return Err(runtime_error(
                Code::RuntimeError,
                Span::dummy(),
                "indicator has no OnCalculate handler",
            ));
        };
        let bars = self.host_bars();
        let rates_total = bars.len() as i64;
        let previous = self.read_indicator_buffers().unwrap_or_default();
        let times: Vec<i64> = bars.iter().map(|bar| bar.time).collect();
        // Bars that left the front of the history no longer count; any other change to it
        // means everything is calculated anew.
        let carried = carried_over(&self.calculated_times, &times);
        let current_revision = self
            .host_ref()
            .history_revision(self.host_ref().symbol(), self.host_ref().period());
        let old_len = self.calculated_times.len();
        let availability_changed =
            old_len > 0 && self.calculated_history_revision.is_some() != current_revision.is_some();
        let closed_changed = if old_len == 0 {
            false
        } else if availability_changed {
            // Switching between host revisions and fallback fingerprints starts a new baseline.
            true
        } else if let Some(revision) = current_revision {
            self.calculated_history_revision != Some(revision)
        } else if let Some(dropped) = carried {
            let old_closed = &self.calculated_closed_bars;
            let retained_closed = old_closed.len().saturating_sub(dropped);
            bars.len() < retained_closed
                || old_closed
                    .iter()
                    .skip(dropped)
                    .zip(bars.iter().take(retained_closed))
                    .any(|(old, bar)| *old != bar_signature(bar))
        } else {
            // Timestamps already disagree; `carried` is None and the cursor resets below.
            false
        };
        let prev_calculated = match carried {
            Some(dropped) if !self.recalculate && !closed_changed => {
                prev_calculated.saturating_sub(dropped as i64)
            }
            _ => 0,
        }
        .max(0);
        let old_times = std::mem::take(&mut self.calculated_times);
        self.prepare_indicator_buffers(&old_times, &times, carried, &previous)?;
        let closed_len = times.len().saturating_sub(1);
        self.calculated_times = times;
        self.calculated_history_revision = current_revision;
        self.calculated_closed_bars = if current_revision.is_some() {
            Vec::new()
        } else {
            bars.iter().take(closed_len).map(bar_signature).collect()
        };
        self.recalculate = true;
        let kind = self.lowered.indicator.calculate_kind;
        let args: Vec<CallArg> = match kind {
            CalculateKind::SingleSeries => {
                let price: Vec<Value> =
                    Self::applied_price_array(&bars, self.lowered.indicator.applied_price);
                let begin = 0i64;
                vec![
                    CallArg {
                        value: Value::Int(rates_total),
                        lvalue: None,
                    },
                    CallArg {
                        value: Value::Int(prev_calculated),
                        lvalue: None,
                    },
                    CallArg {
                        value: Value::Int(begin),
                        lvalue: None,
                    },
                    Self::terminal_series(price, Value::Float(0.0)),
                ]
            }
            CalculateKind::Full => {
                let times = bars.iter().map(|bar| Value::Datetime(bar.time)).collect();
                let opens = bars.iter().map(|bar| Value::Float(bar.open)).collect();
                let highs = bars.iter().map(|bar| Value::Float(bar.high)).collect();
                let lows = bars.iter().map(|bar| Value::Float(bar.low)).collect();
                let closes = bars.iter().map(|bar| Value::Float(bar.close)).collect();
                let tick_volumes = bars.iter().map(|bar| Value::Int(bar.tick_volume)).collect();
                let real_volumes = bars.iter().map(|bar| Value::Int(bar.real_volume)).collect();
                let spreads = bars
                    .iter()
                    .map(|bar| Value::Int(i64::from(bar.spread)))
                    .collect();
                vec![
                    CallArg {
                        value: Value::Int(rates_total),
                        lvalue: None,
                    },
                    CallArg {
                        value: Value::Int(prev_calculated),
                        lvalue: None,
                    },
                    Self::terminal_series(times, Value::Datetime(0)),
                    Self::terminal_series(opens, Value::Float(0.0)),
                    Self::terminal_series(highs, Value::Float(0.0)),
                    Self::terminal_series(lows, Value::Float(0.0)),
                    Self::terminal_series(closes, Value::Float(0.0)),
                    Self::terminal_series(tick_volumes, Value::Int(0)),
                    Self::terminal_series(real_volumes, Value::Int(0)),
                    Self::terminal_series(spreads, Value::Int(0)),
                ]
            }
        };
        let result = self.invoke_user(function, args, None, Span::dummy())?;
        self.recalculate = false;
        let return_value = result.as_i64().unwrap_or(0);
        let buffers = self.read_indicator_buffers()?;
        Ok(IndicatorResult {
            return_value,
            buffers,
            metadata: self.indicator.metadata.clone(),
        })
    }

    pub(crate) fn set_last_error(&mut self, value: i32) {
        self.last_error = value;
    }

    pub(crate) fn push_output(&mut self, output: RuntimeOutput) -> Result<(), Diagnostic> {
        let bytes = runtime_output_bytes(&output);
        let limit = self.limits.max_memory_bytes;
        {
            let mut state = self.budget.borrow_mut();
            if state.used().saturating_add(bytes) > limit {
                return Err(runtime_error(
                    Code::RuntimeLimitExceeded,
                    Span::dummy(),
                    format!("memory limit of {limit} bytes exceeded"),
                ));
            }
            state.memory_used = state.memory_used.saturating_add(bytes);
        }
        self.output_bytes = self.output_bytes.saturating_add(bytes);
        self.outputs.push(output);
        Ok(())
    }

    /// Reserves transient native memory against the instance cap for the lifetime of the guard.
    pub(crate) fn try_reserve_transient(&self, bytes: usize) -> Option<MemoryReservation> {
        let mut state = self.budget.try_borrow_mut().ok()?;
        if state.used().saturating_add(bytes) > self.limits.max_memory_bytes {
            return None;
        }
        state.memory_used = state.memory_used.saturating_add(bytes);
        Some(MemoryReservation {
            budget: self.budget.clone(),
            bytes,
        })
    }

    pub(crate) fn host_now_ms(&self) -> i64 {
        self.host_ref().now_ms()
    }

    pub(crate) fn host_tick_ms(&self) -> i64 {
        self.host_ref().tick_ms()
    }

    pub(crate) fn host_microseconds(&self) -> u64 {
        self.host_ref().microsecond_count()
    }

    pub(crate) fn host_stopped(&self) -> bool {
        self.host_ref().is_stopped()
    }

    pub(crate) fn next_random(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    pub(crate) fn set_random_seed(&mut self, seed: u64) {
        self.rng = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    }

    pub(crate) fn interner_resolve(&self, symbol: crate::intern::Symbol) -> &str {
        self.lowered.program.interner.resolve(symbol)
    }
}

fn strip_array_dims(mut ty: Type, dims: usize) -> Type {
    for _ in 0..dims {
        if let Type::Array(inner) = ty {
            ty = *inner;
        } else {
            break;
        }
    }
    ty
}

fn dimensions_unknown(dims_exprs: &[Option<ExprId>]) -> bool {
    dims_exprs.is_empty() || dims_exprs.iter().any(Option::is_none)
}

pub(crate) fn map_array_index(as_series: bool, len: usize, raw: i64) -> Option<usize> {
    if raw < 0 {
        return None;
    }
    let index = usize::try_from(raw).ok()?;
    if as_series {
        len.checked_sub(index.saturating_add(1))
    } else if index < len {
        Some(index)
    } else {
        None
    }
}

fn op_is_arithmetic(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Mod
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
    )
}

fn unreachable_op() -> BinaryOp {
    BinaryOp::Add
}

fn values_equal(a: &Value, b: &Value) -> bool {
    if let (Some(x), Some(y)) = (value_string_units(a), value_string_units(b)) {
        return x == y;
    }
    match (a, b) {
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        _ => match (a.as_i128(), b.as_i128()) {
            (Some(x), Some(y))
                if !matches!(a, Value::Float(_)) && !matches!(b, Value::Float(_)) =>
            {
                x == y
            }
            _ => match (a.as_f64(), b.as_f64()) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            },
        },
    }
}

fn invalid_new(span: Span, message: &str) -> Diagnostic {
    runtime_error(Code::RuntimeError, span, message)
}

/// How many bars left the front of the history since `old`, if that and new bars at the end
/// are all that changed.
fn bar_signature(bar: &Bar) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    let mut mix = |value: u64| {
        hash ^= value;
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    };
    mix(bar.time as u64);
    mix(bar.open.to_bits());
    mix(bar.high.to_bits());
    mix(bar.low.to_bits());
    mix(bar.close.to_bits());
    mix(bar.tick_volume as u64);
    mix(bar.real_volume as u64);
    mix(bar.spread as u64);
    hash
}

fn carried_over(old: &[i64], new: &[i64]) -> Option<usize> {
    if old.is_empty() {
        return Some(0);
    }
    let first = new.first()?;
    let dropped = old.iter().position(|time| time == first)?;
    let kept = old.get(dropped..)?;
    (new.get(..kept.len()) == Some(kept)).then_some(dropped)
}
