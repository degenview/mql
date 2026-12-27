//! Indicator runtime state: buffer bindings, mutable plot/indicator properties and call results.

use super::value::LValue;
use std::collections::HashMap;

use crate::indicator::IndicatorMetadata;
use crate::lower::LoweredProgram;
use crate::runtime::value::Value;

#[derive(Clone, Debug)]
pub struct BufferBinding {
    pub kind: i32,
    pub lvalue: LValue,
}

#[derive(Clone, Debug)]
pub struct IndicatorHandle {
    pub id: i64,
    pub symbol: String,
    pub period: i32,
    pub spec: IndicatorSpec,
    /// `spec` over the host's bars, as of entry call `computed_at`.
    pub buffers: Vec<Vec<f64>>,
    pub computed_at: u64,
}

/// What an indicator handle computes: everything needed to compute it again on newer bars.
#[derive(Clone, Debug)]
pub enum IndicatorSpec {
    Ma {
        period: usize,
        shift: i64,
        method: i32,
        price: i32,
    },
    Rsi {
        period: usize,
        price: i32,
    },
    Atr {
        period: usize,
        method: i32,
    },
    Macd {
        fast: usize,
        slow: usize,
        signal: usize,
        price: i32,
    },
    Bands {
        period: usize,
        shift: i64,
        deviation: f64,
        price: i32,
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
        price: i32,
    },
    StdDev {
        period: usize,
        shift: i64,
        method: i32,
        price: i32,
    },
    Momentum {
        period: usize,
        price: i32,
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
    Custom {
        name: String,
        inputs: Vec<Value>,
    },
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
    /// Compiled `iCustom` indicators by name, each with the source it came from, so that
    /// computing a handle again does not compile it again.
    pub custom_programs: HashMap<String, (String, LoweredProgram)>,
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
            custom_programs: HashMap::new(),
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
