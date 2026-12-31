//! Expressions typed into the debugger: watches, breakpoint conditions, logpoint templates.
//!
//! They are parsed by the MQL5 parser and checked to be read-only before they can run against a
//! stopped script. Anything that could change the script's variables, buffers, chart objects,
//! handles, random state or output is refused with a message saying why.

use std::sync::Arc;

use crate::Interner;
use crate::Limits;
use crate::lower::BuiltinId;
use crate::syntax::ast::{ExprId, ExprKind, SyntaxTree, UnaryOp};

const MAX_LENGTH: usize = 2_000;
const MAX_DEPTH: usize = 128;

#[derive(Debug)]
pub(crate) struct ExpressionTree {
    pub tree: SyntaxTree,
    pub interner: Interner,
    pub root: ExprId,
}

/// An expression the debugger will run: parsed and checked to be a read-only expression.
#[derive(Clone, Debug)]
pub struct DebugExpression {
    source: String,
    pub(crate) parsed: Arc<ExpressionTree>,
}

impl PartialEq for DebugExpression {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}

impl Eq for DebugExpression {}

impl DebugExpression {
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// Why text is not an expression the debugger can run.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("{message}")]
pub struct ExpressionError {
    pub message: String,
}

impl ExpressionError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Parses `text` as one MQL5 expression and checks it is safe to run against a stopped script.
pub fn parse(text: &str) -> Result<DebugExpression, ExpressionError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ExpressionError::new("Enter an expression."));
    }
    if text.len() > MAX_LENGTH {
        return Err(ExpressionError::new("The expression is too long."));
    }
    if text.contains('\n') || text.contains('\r') {
        return Err(ExpressionError::new("An expression must fit on one line."));
    }
    let parsed = crate::syntax::parser::parse_expression(text, &Limits::default());
    if let Some(error) = parsed.diagnostics.first() {
        return Err(ExpressionError::new(error.message.clone()));
    }
    let Some(root_expr) = parsed.tree.expr(parsed.root) else {
        return Err(ExpressionError::new("Enter an expression."));
    };
    if matches!(root_expr.kind, ExprKind::Error) {
        return Err(ExpressionError::new("The expression could not be parsed."));
    }
    check_expression(&parsed.tree, &parsed.interner, parsed.root, 0)?;
    Ok(DebugExpression {
        source: text.to_owned(),
        parsed: Arc::new(ExpressionTree {
            tree: parsed.tree,
            interner: parsed.interner,
            root: parsed.root,
        }),
    })
}

fn check_expression(
    tree: &SyntaxTree,
    interner: &Interner,
    id: ExprId,
    depth: usize,
) -> Result<(), ExpressionError> {
    if depth > MAX_DEPTH {
        return Err(ExpressionError::new("The expression is too deeply nested."));
    }
    let Some(expr) = tree.expr(id) else {
        return Err(ExpressionError::new("The expression is incomplete."));
    };
    match &expr.kind {
        ExprKind::Error => Err(ExpressionError::new("The expression could not be parsed.")),
        ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::String(_)
        | ExprKind::Char(_)
        | ExprKind::Date(_)
        | ExprKind::Color(_)
        | ExprKind::Bool(_)
        | ExprKind::Null
        | ExprKind::Ident(_)
        | ExprKind::Qualified(_)
        | ExprKind::This => Ok(()),
        ExprKind::Template { .. } => Err(ExpressionError::new(
            "Template calls and functions of the script cannot be called while debugging.",
        )),
        ExprKind::Unary { op, operand, .. } => {
            if matches!(
                op,
                UnaryOp::PreIncrement
                    | UnaryOp::PreDecrement
                    | UnaryOp::PostIncrement
                    | UnaryOp::PostDecrement
            ) {
                return Err(ExpressionError::new(
                    "Increment and decrement change the script and cannot be evaluated while debugging.",
                ));
            }
            check_expression(tree, interner, *operand, depth + 1)
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            check_expression(tree, interner, *lhs, depth + 1)?;
            check_expression(tree, interner, *rhs, depth + 1)
        }
        ExprKind::Assign { .. } => Err(ExpressionError::new(
            "Assignments change the script and cannot be evaluated while debugging.",
        )),
        ExprKind::Ternary {
            condition,
            then_value,
            else_value,
            ..
        } => {
            check_expression(tree, interner, *condition, depth + 1)?;
            check_expression(tree, interner, *then_value, depth + 1)?;
            check_expression(tree, interner, *else_value, depth + 1)
        }
        ExprKind::Call { callee, args } => {
            check_call(tree, interner, *callee, args, depth + 1)?;
            for arg in args {
                check_expression(tree, interner, *arg, depth + 1)?;
            }
            Ok(())
        }
        ExprKind::Index { target, index, .. } => {
            check_expression(tree, interner, *target, depth + 1)?;
            check_expression(tree, interner, *index, depth + 1)
        }
        ExprKind::Member { target, .. } => check_expression(tree, interner, *target, depth + 1),
        ExprKind::New { .. } => Err(ExpressionError::new(
            "'new' allocates and cannot be used while debugging.",
        )),
        ExprKind::Cast { value, .. } => check_expression(tree, interner, *value, depth + 1),
        ExprKind::SizeofType(_) => Ok(()),
        ExprKind::SizeofExpr(value) => check_expression(tree, interner, *value, depth + 1),
        ExprKind::InitList(_) => Err(ExpressionError::new(
            "An initializer list cannot be evaluated while debugging.",
        )),
        ExprKind::Comma(items) => {
            for item in items {
                check_expression(tree, interner, *item, depth + 1)?;
            }
            Ok(())
        }
    }
}

fn check_call(
    tree: &SyntaxTree,
    interner: &Interner,
    callee: ExprId,
    _args: &[ExprId],
    depth: usize,
) -> Result<(), ExpressionError> {
    let Some(expr) = tree.expr(callee) else {
        return Err(ExpressionError::new("The call is incomplete."));
    };
    match &expr.kind {
        ExprKind::Ident(symbol) => check_function(interner.resolve(*symbol)),
        ExprKind::Qualified(path) => {
            let name = path
                .iter()
                .map(|symbol| interner.resolve(*symbol))
                .collect::<Vec<_>>()
                .join("::");
            check_function(&name)
        }
        ExprKind::Member { target, name, .. } => {
            let method = interner.resolve(*name);
            if matches!(method, "Length" | "Substr" | "Find" | "Compare" | "Size") {
                check_expression(tree, interner, *target, depth + 1)
            } else {
                Err(ExpressionError::new(format!(
                    "'{method}' can change a value or call script code and cannot be called while debugging."
                )))
            }
        }
        ExprKind::Template { .. } => Err(ExpressionError::new(
            "Template calls and functions of the script cannot be called while debugging.",
        )),
        _ => Err(ExpressionError::new(
            "Only read-only built-in functions can be called while debugging.",
        )),
    }
}

fn check_function(name: &str) -> Result<(), ExpressionError> {
    match BuiltinId::from_name(name) {
        Some(id) if allowed_builtin(id) => Ok(()),
        Some(_) => Err(ExpressionError::new(format!(
            "'{name}()' can change the script or its state and cannot be called while debugging."
        ))),
        None => Err(ExpressionError::new(format!(
            "'{name}' is a function of the script or is unavailable; functions cannot be called while debugging."
        ))),
    }
}

/// Built-ins that read and compute and never change the script or its state.
pub(crate) fn allowed_builtin(id: BuiltinId) -> bool {
    use BuiltinId::*;
    matches!(
        id,
        MathAbs
            | MathArccos
            | MathArcsin
            | MathArctan
            | MathArctan2
            | MathCeil
            | MathCos
            | MathExp
            | MathFloor
            | MathLog
            | MathLog10
            | MathMax
            | MathMin
            | MathMod
            | MathPow
            | MathRound
            | MathSin
            | MathSqrt
            | MathTan
            | MathIsValidNumber
            | StringLen
            | StringSubstr
            | StringFind
            | StringFormat
            | StringConcatenate
            | StringGetCharacter
            | StringBufferLen
            | StringCompare
            | DoubleToString
            | NormalizeDouble
            | IntegerToString
            | StringToInteger
            | StringToDouble
            | CharToString
            | ShortToString
            | ColorToString
            | StringToColor
            | EnumToString
            | TimeToString
            | StringToTime
            | StructToTime
            | ColorToARGB
            | ArraySize
            | ArrayRange
            | ArrayGetAsSeries
            | ArrayIsSeries
            | ArrayIsDynamic
            | ArrayBsearch
            | ArrayMaximum
            | ArrayMinimum
            | TimeCurrent
            | TimeLocal
            | TimeGMT
            | TimeTradeServer
            | TimeGMTOffset
            | TimeDaylightSavings
            | PeriodSeconds
            | GetLastError
            | GetTickCount
            | GetTickCount64
            | GetMicrosecondCount
            | IsStopped
            | UninitializeReason
            | TerminalInfoInteger
            | TerminalInfoDouble
            | TerminalInfoString
            | MQLInfoInteger
            | MQLInfoString
            | Bars
            | SeriesInfoInteger
            | ITime
            | IOpen
            | IHigh
            | ILow
            | IClose
            | ITickVolume
            | IRealVolume
            | IVolume
            | ISpread
            | IBars
            | IBarShift
            | IHighest
            | ILowest
            | Symbol
            | Period
            | Digits
            | Point
            | SymbolInfoDouble
            | SymbolInfoInteger
            | SymbolInfoString
            | ObjectFind
            | ObjectName
            | ObjectsTotal
            | ObjectGetInteger
            | ObjectGetDouble
            | ObjectGetString
            | ObjectGetTimeByValue
            | ObjectGetValueByTime
            | ChartID
            | ChartSymbol
            | ChartPeriod
            | ChartWindowOnDropped
            | ChartXOnDropped
            | ChartYOnDropped
            | ChartPriceOnDropped
            | ChartTimeOnDropped
            | ChartFirst
            | ChartNext
            | ChartWindowFind
            | ChartIndicatorsTotal
            | ChartIndicatorName
            | ChartIndicatorGet
            | ChartGetInteger
            | ChartGetDouble
            | ChartGetString
            | ChartTimePriceToXY
            | ChartXYToTimePrice
            | TextSetFont
            | TextGetSize
    )
}

/// A logpoint message with its expressions parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    parts: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq)]
enum Part {
    Text(String),
    Expression(DebugExpression),
}

impl Template {
    pub fn parse(message: &str) -> Result<Self, String> {
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut chars = message.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' if chars.peek() == Some(&'{') => {
                    chars.next();
                    text.push('{');
                }
                '}' if chars.peek() == Some(&'}') => {
                    chars.next();
                    text.push('}');
                }
                '{' => {
                    let mut inner = String::new();
                    let mut closed = false;
                    for c in chars.by_ref() {
                        if c == '}' {
                            closed = true;
                            break;
                        }
                        inner.push(c);
                    }
                    if !closed {
                        return Err("A { has no closing }.".to_owned());
                    }
                    let expression = parse(&inner)
                        .map_err(|error| format!("{{{}}}: {}", inner.trim(), error.message))?;
                    if !text.is_empty() {
                        parts.push(Part::Text(std::mem::take(&mut text)));
                    }
                    parts.push(Part::Expression(expression));
                }
                '}' => return Err("A } has no opening {.".to_owned()),
                other => text.push(other),
            }
        }
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        Ok(Self { parts })
    }

    /// The message, with each expression replaced by what `evaluate` makes of it. An expression
    /// that fails reads `‹error›` in place, so a logpoint never stops the script.
    pub fn render(
        &self,
        mut evaluate: impl FnMut(&DebugExpression) -> Result<String, String>,
    ) -> String {
        let mut message = String::new();
        for part in &self.parts {
            match part {
                Part::Text(text) => message.push_str(text),
                Part::Expression(expression) => match evaluate(expression) {
                    Ok(text) => message.push_str(&text),
                    Err(error) => {
                        message.push('‹');
                        message.push_str(&error);
                        message.push('›');
                    }
                },
            }
        }
        message
    }
}
