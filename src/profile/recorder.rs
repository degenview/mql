//! The profile recorder: what the interpreter calls to time regions, and the aggregates it keeps.

use std::collections::HashMap;
use std::sync::Arc;

use crate::FileId;

use super::clock::{Clock, measure_costs, resolution_ns};
use super::regions::{RegionKind, RegionTable};
use super::report::{CallSiteStats, Completeness, ProfileReport, RegionStats, Summary};

struct Frame {
    region: u32,
    call: Option<usize>,
    start: u64,
    children: u64,
    counted: bool,
}

#[derive(Default)]
struct CallSiteAccum {
    calls: u64,
    inclusive_ns: u64,
    exclusive_ns: u64,
}

pub struct ProfileRuntime {
    table: Arc<RegionTable>,
    clock: Box<dyn Clock>,
    stats: Vec<RegionStats>,
    call_sites: HashMap<(usize, u32), CallSiteAccum>,
    stack: Vec<Frame>,
    run_started: u64,
    statement_entries: u64,
    call_entries: u64,
    pair_cost_ns: u64,
    call_pair_cost_ns: u64,
    resolution_ns: u64,
}

impl ProfileRuntime {
    pub fn new(table: Arc<RegionTable>, clock: Box<dyn Clock>) -> Self {
        let (pair_cost_ns, call_pair_cost_ns) = measure_costs();
        let mut runtime = Self::with_clock(table, clock);
        runtime.pair_cost_ns = pair_cost_ns;
        runtime.call_pair_cost_ns = call_pair_cost_ns;
        runtime.resolution_ns = resolution_ns(&mut super::clock::MonotonicClock::new());
        runtime
    }

    pub fn with_clock(table: Arc<RegionTable>, clock: Box<dyn Clock>) -> Self {
        let stats = vec![RegionStats::default(); table.len()];
        Self {
            table,
            clock,
            stats,
            call_sites: HashMap::new(),
            stack: Vec::with_capacity(64),
            run_started: 0,
            statement_entries: 0,
            call_entries: 0,
            pair_cost_ns: 0,
            call_pair_cost_ns: 0,
            resolution_ns: 1,
        }
    }

    #[inline]
    fn now(&mut self) -> u64 {
        self.clock.now_ns()
    }

    pub(crate) fn begin_run(&mut self) {
        self.run_started = self.now();
    }

    /// A statement starts. Returns whether a frame was opened (and must be closed).
    #[inline]
    pub(crate) fn enter_statement(&mut self, file: FileId, offset: usize) -> bool {
        if file != FileId::ROOT {
            return false;
        }
        let Some(region) = self.table.at_offset(offset) else {
            return false;
        };
        if self
            .table
            .get(region)
            .is_some_and(|region| region.kind == RegionKind::Function)
        {
            return false;
        }
        let recursive = self
            .stack
            .iter()
            .any(|frame| frame.counted && frame.region == region);
        let start = self.now();
        self.statement_entries = self.statement_entries.saturating_add(1);
        self.stack.push(Frame {
            region,
            call: None,
            start,
            children: 0,
            counted: !recursive,
        });
        true
    }

    /// A user function starts. Returns whether a frame was opened.
    #[inline]
    pub(crate) fn enter_function(
        &mut self,
        file: FileId,
        decl_offset: usize,
        call_offset: Option<usize>,
    ) -> bool {
        if file != FileId::ROOT {
            return false;
        }
        let Some(region) = self.table.function_at(decl_offset) else {
            return false;
        };
        let recursive = self
            .stack
            .iter()
            .any(|frame| frame.counted && frame.region == region);
        let start = self.now();
        self.call_entries = self.call_entries.saturating_add(1);
        self.stack.push(Frame {
            region,
            call: call_offset,
            start,
            children: 0,
            counted: !recursive,
        });
        true
    }

    /// Closes the innermost region.
    #[inline]
    pub(crate) fn exit(&mut self) {
        let now = self.now();
        self.pop_at(now);
    }

    fn pop_at(&mut self, now: u64) {
        let Some(frame) = self.stack.pop() else {
            return;
        };
        let elapsed = now.saturating_sub(frame.start);
        if let Some(parent) = self.stack.last_mut() {
            parent.children = parent.children.saturating_add(elapsed);
        }
        let Some(stats) = self.stats.get_mut(frame.region as usize) else {
            return;
        };
        if !frame.counted {
            stats.exclusive_ns = stats.exclusive_ns.saturating_add(elapsed);
            return;
        }
        let exclusive = elapsed.saturating_sub(frame.children);
        stats.executions = stats.executions.saturating_add(1);
        stats.inclusive_ns = stats.inclusive_ns.saturating_add(elapsed);
        stats.exclusive_ns = stats.exclusive_ns.saturating_add(exclusive);
        stats.slowest_ns = stats.slowest_ns.max(elapsed);
        if let Some(call_offset) = frame.call {
            let entry = self
                .call_sites
                .entry((call_offset, frame.region))
                .or_default();
            entry.calls = entry.calls.saturating_add(1);
            entry.inclusive_ns = entry.inclusive_ns.saturating_add(elapsed);
            entry.exclusive_ns = entry.exclusive_ns.saturating_add(exclusive);
        }
    }

    /// Finishes the run and builds its report.
    pub(crate) fn finish(
        mut self,
        bars: u64,
        completeness: Completeness,
        cut_bar: bool,
    ) -> ProfileReport {
        let now = self.now();
        while !self.stack.is_empty() {
            self.pop_at(now);
        }
        let total_ns = now.saturating_sub(self.run_started);
        let attributed_ns = self
            .stats
            .iter()
            .fold(0u64, |sum, stats| sum.saturating_add(stats.exclusive_ns));
        let measured_executions = self
            .stats
            .iter()
            .fold(0u64, |sum, stats| sum.saturating_add(stats.executions));
        let overhead_ns = self
            .statement_entries
            .saturating_mul(self.pair_cost_ns)
            .saturating_add(self.call_entries.saturating_mul(self.call_pair_cost_ns));
        let mut call_sites: Vec<CallSiteStats> = self
            .call_sites
            .into_iter()
            .map(|((offset, function), accum)| CallSiteStats {
                offset,
                function,
                calls: accum.calls,
                inclusive_ns: accum.inclusive_ns,
                exclusive_ns: accum.exclusive_ns,
            })
            .collect();
        call_sites.sort_by_key(|site| (site.offset, site.function));
        ProfileReport {
            table: self.table,
            stats: self.stats,
            call_sites,
            summary: Summary {
                bars,
                realtime_bars: 0,
                total_ns,
                cut_bar,
                attributed_ns,
                measured_executions,
                overhead_ns,
                waited_ns: 0,
                pair_cost_ns: self.pair_cost_ns,
                call_pair_cost_ns: self.call_pair_cost_ns,
                resolution_ns: self.resolution_ns,
            },
            completeness,
        }
    }
}
