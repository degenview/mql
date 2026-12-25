//! Breakpoints: what the person sets, and what the running script checks.
//!
//! A [`BreakpointSpec`] is the person's side: a line, an on/off switch, an optional condition, a
//! hit-count rule and an optional logpoint message. [`compile`] resolves each to a statement and
//! parses its expressions once, reporting what is wrong with the ones that cannot work.

use serde::{Deserialize, Serialize};

use super::expression::{self, DebugExpression, Template};
use super::source_map::{LineResolution, SourceMap};

/// When a breakpoint whose condition holds actually acts.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "rule", content = "n")]
pub enum HitRule {
    #[default]
    Always,
    /// Only the nth hit.
    Equals(u64),
    /// Every nth hit: the nth, the 2nth, …
    EveryNth(u64),
    /// Every hit after the nth.
    GreaterThan(u64),
}

impl HitRule {
    pub fn accepts(self, hits: u64) -> bool {
        match self {
            Self::Always => true,
            Self::Equals(n) => hits == n,
            Self::EveryNth(n) => n > 0 && hits.is_multiple_of(n),
            Self::GreaterThan(n) => hits > n,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BreakpointSpec {
    pub id: u64,
    /// One-based.
    pub line: usize,
    pub enabled: bool,
    /// An MQL5 expression; the breakpoint acts only when it is true.
    pub condition: Option<String>,
    pub hit: HitRule,
    /// Makes this a logpoint: the message is written to the Logs and the script does not stop.
    /// `{expression}` is replaced by the value of an MQL5 expression; `{{` and `}}` are braces.
    pub log_message: Option<String>,
}

impl Default for BreakpointSpec {
    fn default() -> Self {
        Self {
            id: 0,
            line: 1,
            enabled: true,
            condition: None,
            hit: HitRule::Always,
            log_message: None,
        }
    }
}

impl BreakpointSpec {
    pub fn line(id: u64, line: usize) -> Self {
        Self {
            id,
            line,
            ..Self::default()
        }
    }
}

/// What became of a breakpoint when it met the program.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BreakpointState {
    /// Installed at a statement.
    Verified { offset: usize },
    /// The line holds no code; the reason says why.
    Unresolved(String),
    /// A condition or message that does not parse or is not allowed while debugging.
    Invalid(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BreakpointStatus {
    pub id: u64,
    pub state: BreakpointState,
}

/// A breakpoint ready to be checked at every visit to its statement.
#[derive(Clone, Debug)]
pub struct CompiledBreakpoint {
    pub id: u64,
    pub offset: usize,
    pub enabled: bool,
    pub condition: Option<DebugExpression>,
    pub hit: HitRule,
    pub template: Option<Template>,
    pub hits: u64,
}

/// Resolves and parses `specs` against the program. The compiled list is sorted by statement.
pub fn compile(
    specs: &[BreakpointSpec],
    map: &SourceMap,
) -> (Vec<CompiledBreakpoint>, Vec<BreakpointStatus>) {
    let mut compiled = Vec::new();
    let mut statuses = Vec::new();
    for spec in specs {
        let state = match build(spec, map) {
            Ok(breakpoint) => {
                let offset = breakpoint.offset;
                compiled.push(breakpoint);
                BreakpointState::Verified { offset }
            }
            Err(state) => state,
        };
        statuses.push(BreakpointStatus { id: spec.id, state });
    }
    compiled.sort_by_key(|breakpoint| breakpoint.offset);
    (compiled, statuses)
}

fn build(spec: &BreakpointSpec, map: &SourceMap) -> Result<CompiledBreakpoint, BreakpointState> {
    let offset = match map.resolve_line(spec.line) {
        LineResolution::Executable { offset } => offset,
        LineResolution::NotExecutable(reason) => {
            return Err(BreakpointState::Unresolved(reason.describe().to_owned()));
        }
    };
    let condition = match spec.condition.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(text) => Some(
            expression::parse(text)
                .map_err(|error| BreakpointState::Invalid(format!("Condition: {error}")))?,
        ),
    };
    let template = spec
        .log_message
        .as_deref()
        .map(Template::parse)
        .transpose()
        .map_err(|error| BreakpointState::Invalid(format!("Message: {error}")))?;
    if let HitRule::EveryNth(0) | HitRule::Equals(0) = spec.hit {
        return Err(BreakpointState::Invalid(
            "The hit count must be at least 1.".to_owned(),
        ));
    }
    Ok(CompiledBreakpoint {
        id: spec.id,
        offset,
        enabled: spec.enabled,
        condition,
        hit: spec.hit,
        template,
        hits: 0,
    })
}
