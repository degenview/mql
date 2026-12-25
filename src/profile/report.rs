//! What a profile measured, and the questions the editor asks of it.

use std::sync::Arc;

use crate::Diagnostic;

use super::regions::{RegionKind, RegionTable};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RegionStats {
    pub executions: u64,
    pub inclusive_ns: u64,
    pub exclusive_ns: u64,
    pub slowest_ns: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CallSiteStats {
    /// Byte offset of the call.
    pub offset: usize,
    pub function: u32,
    pub calls: u64,
    pub inclusive_ns: u64,
    pub exclusive_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Interruption {
    Cancelled,
    TimedOut,
    Failed(Diagnostic),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Completeness {
    Complete,
    Partial(Interruption),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Summary {
    pub bars: u64,
    pub realtime_bars: u64,
    pub total_ns: u64,
    pub cut_bar: bool,
    pub attributed_ns: u64,
    pub measured_executions: u64,
    pub overhead_ns: u64,
    pub waited_ns: u64,
    pub pair_cost_ns: u64,
    pub call_pair_cost_ns: u64,
    pub resolution_ns: u64,
}

impl Summary {
    pub fn unattributed_ns(&self) -> u64 {
        self.total_ns.saturating_sub(self.attributed_ns)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineStats {
    pub line: usize,
    pub time_ns: u64,
    pub line_time_ns: u64,
    pub executions: u64,
    pub slowest_ns: u64,
    pub region: u32,
    pub kind: RegionKind,
    pub block: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProfileReport {
    pub table: Arc<RegionTable>,
    pub stats: Vec<RegionStats>,
    pub call_sites: Vec<CallSiteStats>,
    pub summary: Summary,
    pub completeness: Completeness,
}

impl ProfileReport {
    pub fn is_complete(&self) -> bool {
        self.completeness == Completeness::Complete
    }

    pub fn stats_of(&self, region: u32) -> RegionStats {
        self.stats.get(region as usize).copied().unwrap_or_default()
    }

    pub fn share(&self, ns: u64) -> f64 {
        if self.summary.total_ns == 0 {
            0.0
        } else {
            ns as f64 / self.summary.total_ns as f64
        }
    }

    pub fn iterations(&self, region: u32) -> Option<u64> {
        let region = self.table.get(region)?;
        if region.kind != RegionKind::Loop {
            return None;
        }
        let first = (*region.blocks.first()?)?;
        Some(self.stats_of(first).executions)
    }

    pub fn branch_executions(&self, region: u32) -> Vec<Option<u64>> {
        let Some(region) = self.table.get(region) else {
            return Vec::new();
        };
        if region.kind != RegionKind::Branch {
            return Vec::new();
        }
        region
            .blocks
            .iter()
            .map(|first| first.map(|first| self.stats_of(first).executions))
            .collect()
    }

    pub fn lines(&self) -> Vec<LineStats> {
        let regions = self.table.regions();
        let mut lines: Vec<LineStats> = Vec::new();
        let mut order: Vec<usize> = (0..regions.len()).collect();
        order.sort_by_key(|index| regions.get(*index).map_or(usize::MAX, |r| r.start.line));
        for index in order {
            let Some(region) = regions.get(index) else {
                continue;
            };
            let stats = self.stats.get(index).copied().unwrap_or_default();
            if stats.executions == 0 {
                continue;
            }
            let line = region.start.line;
            let covered = region
                .parent
                .and_then(|parent| regions.get(parent as usize))
                .is_some_and(|parent| parent.start.line == line);
            match lines.last_mut().filter(|last| last.line == line) {
                Some(last) => {
                    last.line_time_ns += stats.exclusive_ns;
                    if !covered {
                        last.time_ns += stats.inclusive_ns;
                        last.executions += stats.executions;
                        last.slowest_ns = last.slowest_ns.max(stats.slowest_ns);
                        if last.block.is_none() && region.is_block() {
                            last.block = Some((region.start.line, region.end.line));
                        }
                    }
                }
                None => lines.push(LineStats {
                    line,
                    time_ns: stats.inclusive_ns,
                    line_time_ns: stats.exclusive_ns,
                    executions: stats.executions,
                    slowest_ns: stats.slowest_ns,
                    region: index as u32,
                    kind: region.kind,
                    block: region
                        .is_block()
                        .then_some((region.start.line, region.end.line)),
                }),
            }
        }
        lines
    }

    pub fn hottest_lines(&self, limit: usize) -> Vec<LineStats> {
        let mut lines: Vec<LineStats> = self
            .lines()
            .into_iter()
            .filter(|line| line.line_time_ns > 0)
            .collect();
        lines.sort_by(|a, b| {
            b.line_time_ns
                .cmp(&a.line_time_ns)
                .then(a.line.cmp(&b.line))
        });
        lines.truncate(limit);
        lines
    }

    pub fn hottest_function(&self) -> Option<(u32, RegionStats)> {
        self.table
            .regions()
            .iter()
            .enumerate()
            .filter(|(_, region)| region.kind == RegionKind::Function)
            .map(|(index, _)| (index as u32, self.stats_of(index as u32)))
            .filter(|(_, stats)| stats.executions > 0)
            .max_by_key(|(index, stats)| (stats.inclusive_ns, std::cmp::Reverse(*index)))
    }

    pub fn hottest_block(&self) -> Option<(u32, RegionStats)> {
        self.table
            .regions()
            .iter()
            .enumerate()
            .filter(|(_, region)| region.is_block())
            .map(|(index, _)| (index as u32, self.stats_of(index as u32)))
            .filter(|(_, stats)| stats.executions > 0)
            .max_by_key(|(index, stats)| (stats.inclusive_ns, std::cmp::Reverse(*index)))
    }

    pub fn call_sites_of(&self, function: u32) -> Vec<CallSiteStats> {
        let mut sites: Vec<CallSiteStats> = self
            .call_sites
            .iter()
            .filter(|site| site.function == function)
            .copied()
            .collect();
        sites.sort_by_key(|site| std::cmp::Reverse(site.inclusive_ns));
        sites
    }
}
