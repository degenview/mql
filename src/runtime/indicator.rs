//! Indicator runtime state: buffer bindings, mutable plot/indicator properties and call results.

use super::chart::ChartState;
use super::value::{LValue, Value, value_bytes};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::check::types::LocalId;
use crate::indicator::IndicatorMetadata;
use crate::lower::LoweredProgram;

#[derive(Clone, Debug)]
pub struct BufferBinding {
    pub kind: i32,
    pub lvalue: LValue,
}

/// Where an indicator's applied price comes from. MQL5 allows another indicator handle in price
/// selector arguments; that dependency is resolved through the same revisioned handle cache.
#[derive(Clone, Debug, PartialEq)]
pub enum AppliedPrice {
    Selector(i32),
    Handle(i64),
}

impl AppliedPrice {
    pub fn handle(&self) -> Option<i64> {
        match self {
            Self::Handle(id) => Some(*id),
            Self::Selector(_) => None,
        }
    }
}

/// The calculation request owned by an indicator handle. Buffers are derived from this
/// specification on refresh rather than snapshotted at creation.
#[derive(Clone, Debug)]
pub enum IndicatorSpec {
    Ma {
        period: usize,
        shift: i64,
        method: i32,
        price: AppliedPrice,
    },
    Rsi {
        period: usize,
        price: AppliedPrice,
    },
    Atr {
        period: usize,
        method: i32,
    },
    Macd {
        fast: usize,
        slow: usize,
        signal: usize,
        price: AppliedPrice,
    },
    Bands {
        period: usize,
        shift: i64,
        deviation: f64,
        price: AppliedPrice,
    },
    Stochastic {
        k: usize,
        d: usize,
        slowing: usize,
        method: i32,
        price_field: i64,
    },
    Adx {
        period: usize,
    },
    Wpr {
        period: usize,
    },
    DeMarker {
        period: usize,
    },
    Cci {
        period: usize,
        price: AppliedPrice,
    },
    StdDev {
        period: usize,
        shift: i64,
        method: i32,
        price: AppliedPrice,
    },
    Momentum {
        period: usize,
        price: AppliedPrice,
    },
    Obv {
        volume_mode: i64,
    },
    Volumes {
        volume_mode: i64,
    },
    Sar {
        step: f64,
        maximum: f64,
    },
    Envelopes {
        period: usize,
        shift: i64,
        method: i32,
        deviation: f64,
        price: AppliedPrice,
    },
    Rvi {
        period: usize,
    },
    Mfi {
        period: usize,
        volume_mode: i64,
    },
    Fractals,
    Alligator {
        jaw_period: usize,
        jaw_shift: i64,
        teeth_period: usize,
        teeth_shift: i64,
        lips_period: usize,
        lips_shift: i64,
        method: i32,
        price: AppliedPrice,
    },
    Ao,
    Ac,
    Gator {
        jaw_period: usize,
        jaw_shift: i64,
        teeth_period: usize,
        teeth_shift: i64,
        lips_period: usize,
        lips_shift: i64,
        method: i32,
        price: AppliedPrice,
    },
    BwMfi {
        volume_mode: i64,
    },
    Ichimoku {
        tenkan: usize,
        kijun: usize,
        senkou: usize,
    },
    OsMa {
        fast: usize,
        slow: usize,
        signal: usize,
        price: AppliedPrice,
    },
    Force {
        period: usize,
        method: i32,
        volume_mode: i64,
    },
    Ad {
        volume_mode: i64,
    },
    BearsPower {
        period: usize,
    },
    BullsPower {
        period: usize,
    },
    Chaikin {
        fast: usize,
        slow: usize,
        method: i32,
        volume_mode: i64,
    },
    Vidya {
        cmo_period: usize,
        ema_period: usize,
        price: AppliedPrice,
        volume_mode: i64,
    },
    Custom {
        name: String,
        inputs: Vec<Value>,
    },
}

impl IndicatorSpec {
    pub fn shift(&self) -> i64 {
        match self {
            Self::Ma { shift, .. }
            | Self::Bands { shift, .. }
            | Self::StdDev { shift, .. }
            | Self::Envelopes { shift, .. } => *shift,
            _ => 0,
        }
    }

    pub fn price(&self) -> Option<&AppliedPrice> {
        match self {
            Self::Ma { price, .. }
            | Self::Rsi { price, .. }
            | Self::Macd { price, .. }
            | Self::Bands { price, .. }
            | Self::Cci { price, .. }
            | Self::StdDev { price, .. }
            | Self::Momentum { price, .. }
            | Self::Envelopes { price, .. }
            | Self::Alligator { price, .. }
            | Self::Gator { price, .. }
            | Self::OsMa { price, .. }
            | Self::Vidya { price, .. } => Some(price),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleStatus {
    Uncalculated,
    Ready,
    Unavailable,
    InvalidCustom,
    Failed,
}

/// Persistent state of one `iCustom` child instance. The compiled program and child globals
/// survive refresh calls; `OnInit` runs once and `OnCalculate` advances with its own
/// `prev_calculated`.
#[derive(Clone, Debug)]
pub struct CustomInstanceState {
    pub lowered: LoweredProgram,
    pub globals: Vec<Rc<RefCell<Value>>>,
    pub statics: HashMap<LocalId, Rc<RefCell<Value>>>,
    pub indicator: Box<IndicatorState>,
    pub chart: ChartState,
    pub last_error: i32,
    pub rng: u64,
    pub globals_initialized: bool,
    pub initialized: bool,
    pub prev_calculated: i64,
    pub entry: u64,
    pub custom_depth: u8,
    pub source_fingerprint: u64,
    /// Bar times of the child's last `OnCalculate`.
    pub calculated_times: Vec<i64>,
    pub recalculate: bool,
    /// Per-bar fingerprints of closed bars from the last calculation (fallback when the host
    /// has no history revision).
    pub calculated_closed_bars: Vec<u64>,
    pub calculated_history_revision: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct IndicatorHandle {
    pub id: i64,
    pub symbol: String,
    pub period: i32,
    pub spec: IndicatorSpec,
    /// Applied-price plot shift; buffers store unshifted values and apply this when selected.
    pub shift: i64,
    /// Last successful calculation. Only served while `status == HandleStatus::Ready`.
    pub buffers: Vec<Vec<f64>>,
    /// Last entry call in which this handle was refreshed.
    pub computed_at: u64,
    pub status: HandleStatus,
    /// Bars the indicator reports as calculated, for `BarsCalculated`.
    pub calculated: usize,
    /// Newest bars a negatively shifted input has no value for. They stay empty (0).
    pub unreached: usize,
    pub custom: Option<Box<CustomInstanceState>>,
}

#[derive(Clone, Debug)]
pub struct IndicatorState {
    pub metadata: IndicatorMetadata,
    pub buffers: Vec<Option<BufferBinding>>,
    pub uninit_reason: i64,
    pub applied_to: i64,
    pub timer_ms: Option<i64>,
    pub timer_millisecond: bool,
    pub handles: HashMap<i64, IndicatorHandle>,
    pub next_handle: i64,
    pub custom_events: Vec<(i64, i64, f64, String)>,
}

impl IndicatorState {
    pub fn new(metadata: IndicatorMetadata) -> Self {
        let count = metadata.buffer_count;
        Self {
            metadata,
            buffers: vec![None; count],
            uninit_reason: 0,
            applied_to: 0,
            timer_ms: None,
            timer_millisecond: false,
            handles: HashMap::new(),
            next_handle: 10,
            custom_events: Vec::new(),
        }
    }

    pub fn ensure_buffer_slot(&mut self, index: usize) {
        if self.buffers.len() <= index {
            self.buffers.resize(index + 1, None);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IndicatorBuffer {
    pub index: usize,
    pub kind: i32,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct IndicatorResult {
    pub return_value: i64,
    pub buffers: Vec<IndicatorBuffer>,
    pub metadata: IndicatorMetadata,
}

/// Approximate charged memory of a stored custom child instance and its nested handles.
pub fn custom_instance_bytes(state: &CustomInstanceState) -> usize {
    let mut seen_slots = HashSet::new();
    let mut bytes = 0usize;
    for slot in &state.globals {
        let address = Rc::as_ptr(slot) as usize;
        if seen_slots.insert(address) {
            bytes = bytes.saturating_add(value_bytes(&slot.borrow()));
        }
    }
    for slot in state.statics.values() {
        let address = Rc::as_ptr(slot) as usize;
        if seen_slots.insert(address) {
            bytes = bytes.saturating_add(value_bytes(&slot.borrow()));
        }
    }
    bytes = bytes.saturating_add(indicator_state_bytes(&state.indicator));
    bytes
}

pub fn indicator_state_bytes(state: &IndicatorState) -> usize {
    let mut bytes = 0usize;
    for handle in state.handles.values() {
        bytes = bytes.saturating_add(handle_buffers_bytes(&handle.buffers));
        if let Some(custom) = &handle.custom {
            bytes = bytes.saturating_add(custom_instance_bytes(custom));
        }
    }
    bytes
}

pub fn handle_buffers_bytes(buffers: &[Vec<f64>]) -> usize {
    buffers
        .iter()
        .map(|buffer| buffer.len().saturating_mul(std::mem::size_of::<f64>()))
        .fold(0usize, usize::saturating_add)
}
