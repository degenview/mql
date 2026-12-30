//! Running a checked expression against a stopped MQL5 script.

use crate::check::const_eval::ConstValue;
use crate::check::table::TypeKind;
use crate::check::types::Type;
use crate::lower::{BuiltinId, StringMethodId};
use crate::runtime::value::{Value, coerce};
use crate::span::Span;
use crate::syntax::ast::TypeKind as AstTypeKind;
use crate::syntax::ast::{BinaryOp, ExprId, ExprKind, SyntaxTree, UnaryOp};

use super::expression::{DebugExpression, allowed_builtin};
use super::inspect::{self, Env};
use super::source_map::DeclarationKind;

const MAX_DEPTH: usize = 96;

/// Evaluates `expression` in `frame`.
pub(crate) fn evaluate(
    env: &mut Env<'_, '_>,
    frame: usize,
    expression: &DebugExpression,
) -> Result<Value, String> {
    let saved_rng = env.interp.rng;
    let saved_error = env.interp.last_error;
    let outcome = {
        let parsed = &expression.parsed;
        let mut evaluator = Evaluator {
            env,
            frame,
            tree: &parsed.tree,
            interner: &parsed.interner,
            span: Span::dummy(),
        };
        evaluator.eval(parsed.root, 0)
    };
    env.interp.rng = saved_rng;
    env.interp.last_error = saved_error;
    outcome
}

struct Evaluator<'a, 'e, 'h> {
    env: &'a mut Env<'e, 'h>,
    frame: usize,
    tree: &'a SyntaxTree,
    interner: &'a crate::Interner,
    span: Span,
}

impl Evaluator<'_, '_, '_> {
    fn text(&self, symbol: crate::intern::Symbol) -> &str {
        self.interner.resolve(symbol)
    }

    fn eval(&mut self, id: ExprId, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err("The expression is too deeply nested.".to_owned());
        }
        let expr = self
            .tree
            .expr(id)
            .cloned()
            .ok_or_else(|| "The expression is incomplete.".to_owned())?;
        let span = expr.span;
        self.span = span;
        match expr.kind {
            ExprKind::Error => Err("The expression could not be parsed.".to_owned()),
            ExprKind::Int(value) => Ok(if value > i64::MAX as u64 {
                Value::Uint(value)
            } else {
                Value::Int(value as i64)
            }),
            ExprKind::Float(value) => Ok(Value::Float(value)),
            ExprKind::String(symbol) => Ok(Value::String(self.text(symbol).to_owned())),
            ExprKind::Char(value) => Ok(Value::Int(i64::from(value))),
            ExprKind::Date(value) => Ok(Value::Datetime(value)),
            ExprKind::Color(value) => Ok(Value::Color(value)),
            ExprKind::Bool(value) => Ok(Value::Bool(value)),
            ExprKind::Null => Ok(Value::Null),
            ExprKind::This => Ok(self
                .env
                .interp
                .debug_frame_this(self.frame)
                .unwrap_or(Value::Null)),
            ExprKind::Ident(symbol) => {
                let name = self.text(symbol).to_owned();
                self.resolve_ident(&name)
            }
            ExprKind::Qualified(path) => {
                let names: Vec<String> = path
                    .iter()
                    .map(|symbol| self.text(*symbol).to_owned())
                    .collect();
                self.resolve_qualified(&names)
            }
            ExprKind::Template { .. } => Err(
                "Template calls and functions of the script cannot be called while debugging."
                    .to_owned(),
            ),
            ExprKind::Unary { op, operand, .. } => {
                let value = self.eval(operand, depth + 1)?;
                match op {
                    UnaryOp::Plus => Ok(value),
                    UnaryOp::Minus => Ok(match value {
                        Value::Float(float) => Value::Float(-float),
                        Value::Int(int) => Value::Int(int.wrapping_neg()),
                        Value::Uint(uint) => Value::Int((uint as i128).wrapping_neg() as i64),
                        other => Value::Int(-other.as_i128().unwrap_or(0) as i64),
                    }),
                    UnaryOp::Not => Ok(Value::Bool(!value.truthy())),
                    UnaryOp::BitNot => {
                        let int = value.as_i128().unwrap_or(0);
                        Ok(Value::Int(!(int as i64)))
                    }
                    UnaryOp::PreIncrement
                    | UnaryOp::PreDecrement
                    | UnaryOp::PostIncrement
                    | UnaryOp::PostDecrement => Err(
                        "Increment and decrement change the script and cannot be evaluated while debugging."
                            .to_owned(),
                    ),
                }
            }
            ExprKind::Binary { op, lhs, rhs, .. } => {
                if matches!(op, BinaryOp::LogAnd) {
                    let left = self.eval(lhs, depth + 1)?;
                    if !left.truthy() {
                        return Ok(Value::Bool(false));
                    }
                    let right = self.eval(rhs, depth + 1)?;
                    return Ok(Value::Bool(right.truthy()));
                }
                if matches!(op, BinaryOp::LogOr) {
                    let left = self.eval(lhs, depth + 1)?;
                    if left.truthy() {
                        return Ok(Value::Bool(true));
                    }
                    let right = self.eval(rhs, depth + 1)?;
                    return Ok(Value::Bool(right.truthy()));
                }
                let left = self.eval(lhs, depth + 1)?;
                let right = self.eval(rhs, depth + 1)?;
                let result_type = binary_result_type(op, &left, &right);
                self.env
                    .interp
                    .eval_binary(op, left, right, &result_type, span)
                    .map_err(|error| error.message)
            }
            ExprKind::Assign { .. } => Err(
                "Assignments change the script and cannot be evaluated while debugging.".to_owned(),
            ),
            ExprKind::Ternary {
                condition,
                then_value,
                else_value,
                ..
            } => {
                let condition = self.eval(condition, depth + 1)?;
                if condition.truthy() {
                    self.eval(then_value, depth + 1)
                } else {
                    self.eval(else_value, depth + 1)
                }
            }
            ExprKind::Call { callee, args } => self.eval_call(callee, &args, depth + 1),
            ExprKind::Index { target, index, .. } => {
                let target = self.eval(target, depth + 1)?;
                let index = self.eval(index, depth + 1)?;
                let raw = index
                    .as_i64()
                    .ok_or_else(|| "Array index must be an integer.".to_owned())?;
                match target {
                    Value::Array(array) => {
                        let physical = crate::runtime::interpreter::map_array_index(
                            array.as_series,
                            array.elements.len(),
                            raw,
                        )
                        .ok_or_else(|| "Array index out of range.".to_owned())?;
                        array
                            .elements
                            .get(physical)
                            .cloned()
                            .ok_or_else(|| "Array index out of range.".to_owned())
                    }
                    other => Err(format!(
                        "Cannot index a value of type {}.",
                        other.type_name()
                    )),
                }
            }
            ExprKind::Member { target, name, .. } => {
                let target = self.eval(target, depth + 1)?;
                inspect::read_field(self.env.interp, &target, self.text(name))
            }
            ExprKind::New { .. } => {
                Err("'new' allocates and cannot be used while debugging.".to_owned())
            }
            ExprKind::Cast { type_id, value } => {
                let value = self.eval(value, depth + 1)?;
                let target = self.resolve_type(type_id)?;
                coerce(value, &target).map_err(|message| format!("Cannot cast: {message}."))
            }
            ExprKind::SizeofType(type_id) => {
                let ty = self.resolve_type(type_id)?;
                let size = crate::check::checker::type_size(
                    &ty,
                    &self.env.interp.lowered.program.table,
                    &self.env.interp.lowered.program.info.layouts,
                )
                .unwrap_or(0);
                Ok(Value::Int(size as i64))
            }
            ExprKind::SizeofExpr(value) => {
                let value = self.eval(value, depth + 1)?;
                let size = match value {
                    Value::Bool(_) => 1,
                    Value::Int(_) | Value::Uint(_) | Value::Float(_) | Value::Color(_) => 4,
                    Value::Datetime(_) => 8,
                    Value::String(text) => text.len() + 1,
                    Value::StringUtf16(units) => units.len().saturating_mul(2) + 2,
                    _ => 0,
                };
                Ok(Value::Int(size as i64))
            }
            ExprKind::InitList(_) => {
                Err("An initializer list cannot be evaluated while debugging.".to_owned())
            }
            ExprKind::Comma(items) => {
                let mut last = Value::Void;
                for item in items {
                    last = self.eval(item, depth + 1)?;
                }
                Ok(last)
            }
        }
    }

    fn frame_offset(&self) -> Option<usize> {
        self.env
            .frames
            .get(self.frame)
            .and_then(|frame| frame.location)
            .map(|location| location.offset as usize)
    }

    fn resolve_ident(&mut self, name: &str) -> Result<Value, String> {
        if let Some(offset) = self.frame_offset()
            && let Some(entry) = self
                .env
                .map
                .visible(offset)
                .into_iter()
                .find(|entry| entry.name == name)
        {
            return self
                .env
                .interp
                .debug_read_local(self.frame, entry.local)
                .ok_or_else(|| match entry.kind {
                    DeclarationKind::Parameter
                    | DeclarationKind::Local
                    | DeclarationKind::StaticLocal => {
                        format!("'{name}' has not been assigned yet.")
                    }
                });
        }
        if let Some(global) = self.global_named(name) {
            return self
                .env
                .interp
                .debug_read_global(global)
                .ok_or_else(|| format!("Global '{name}' is not available."));
        }
        if let Some(value) = inspect::predefined_value(self.env.interp, name) {
            return Ok(value);
        }
        if let Some((_, const_value)) = self
            .env
            .interp
            .lowered
            .program
            .table
            .lookup_builtin_value(name)
        {
            return Ok(inspect::const_to_value(self.env.interp, &const_value));
        }
        if let Some(value) = self.enum_member(&[name.to_owned()]) {
            return Ok(value);
        }
        // A field of `this` in a method or constructor.
        if let Ok(this) = inspect::read_field(
            self.env.interp,
            &self
                .env
                .interp
                .debug_frame_this(self.frame)
                .unwrap_or(Value::Null),
            name,
        ) {
            return Ok(this);
        }
        Err(format!("Unknown identifier '{name}'."))
    }

    fn resolve_qualified(&mut self, path: &[String]) -> Result<Value, String> {
        let joined = path.join("::");
        if let Some((_, const_value)) = self
            .env
            .interp
            .lowered
            .program
            .table
            .lookup_builtin_value(&joined)
        {
            return Ok(inspect::const_to_value(self.env.interp, &const_value));
        }
        if let Some(value) = self.enum_member(path) {
            return Ok(value);
        }
        let last = path
            .last()
            .ok_or_else(|| "The qualified name is incomplete.".to_owned())?;
        if let Some(global) = self.global_named(last)
            && let Some(global_def) = self
                .env
                .interp
                .lowered
                .program
                .table
                .globals
                .get(global as usize)
        {
            let namespace: Vec<String> = global_def
                .namespace
                .iter()
                .map(|symbol| {
                    self.env
                        .interp
                        .lowered
                        .program
                        .interner
                        .resolve(*symbol)
                        .to_owned()
                })
                .collect();
            let qualifier: Vec<String> = path
                .get(..path.len().saturating_sub(1))
                .unwrap_or(&[])
                .to_vec();
            if namespace.ends_with(&qualifier) || namespace.is_empty() {
                return self
                    .env
                    .interp
                    .debug_read_global(global)
                    .ok_or_else(|| format!("Global '{joined}' is not available."));
            }
        }
        Err(format!("Unknown identifier '{joined}'."))
    }

    fn global_named(&self, name: &str) -> Option<u32> {
        let table = &self.env.interp.lowered.program.table;
        let program_interner = &self.env.interp.lowered.program.interner;
        let function_ns: Vec<String> = self
            .env
            .interp
            .debug_frame_function(self.frame)
            .and_then(|id| table.functions.get(id as usize))
            .map(|func| {
                func.namespace
                    .iter()
                    .map(|symbol| program_interner.resolve(*symbol).to_owned())
                    .collect()
            })
            .unwrap_or_default();
        let mut fallback = None;
        for global in &table.globals {
            if program_interner.resolve(global.name) != name {
                continue;
            }
            let namespace: Vec<String> = global
                .namespace
                .iter()
                .map(|symbol| program_interner.resolve(*symbol).to_owned())
                .collect();
            if namespace.is_empty() || namespace == function_ns || namespace.ends_with(&function_ns)
            {
                return Some(global.id);
            }
            fallback.get_or_insert(global.id);
        }
        fallback
    }

    fn enum_member(&self, path: &[String]) -> Option<Value> {
        let table = &self.env.interp.lowered.program.table;
        let program_interner = &self.env.interp.lowered.program.interner;
        let member = path.last()?;
        let wanted_type = if path.len() >= 2 {
            path.get(path.len() - 2).map(String::as_str)
        } else {
            None
        };
        for def in &table.type_defs {
            let TypeKind::Enum(info) = &def.kind else {
                continue;
            };
            let type_name = program_interner.resolve(def.name);
            if let Some(wanted) = wanted_type
                && type_name != wanted
            {
                continue;
            }
            for entry in &info.members {
                if program_interner.resolve(entry.name) == member {
                    let value = ConstValue::Int(entry.value);
                    return Some(inspect::const_to_value(self.env.interp, &value));
                }
            }
        }
        None
    }

    fn eval_call(
        &mut self,
        callee: ExprId,
        args: &[ExprId],
        depth: usize,
    ) -> Result<Value, String> {
        let Some(callee_expr) = self.tree.expr(callee).cloned() else {
            return Err("The call is incomplete.".to_owned());
        };
        match &callee_expr.kind {
            ExprKind::Ident(symbol) => {
                let name = self.text(*symbol).to_owned();
                self.call_builtin(&name, args, depth)
            }
            ExprKind::Qualified(path) => {
                let name = path
                    .iter()
                    .map(|symbol| self.text(*symbol))
                    .collect::<Vec<_>>()
                    .join("::");
                self.call_builtin(&name, args, depth)
            }
            ExprKind::Member { target, name, .. } => {
                let receiver = self.eval(*target, depth + 1)?;
                let method_name = self.text(*name).to_owned();
                let mut values = Vec::with_capacity(args.len());
                for arg in args {
                    values.push(self.eval(*arg, depth + 1)?);
                }
                let receiver = match receiver {
                    Value::String(text) => {
                        Value::StringUtf16(crate::runtime::value::encode_units(&text))
                    }
                    other => other,
                };
                match receiver {
                    Value::StringUtf16(mut text) => {
                        let Some(method) = StringMethodId::from_name(&method_name) else {
                            return Err(format!("Unknown string method '{method_name}'."));
                        };
                        if !matches!(
                            method,
                            StringMethodId::Length
                                | StringMethodId::Substr
                                | StringMethodId::Find
                                | StringMethodId::Compare
                        ) {
                            return Err(format!(
                                "'{method_name}' can change a value and cannot be called while debugging."
                            ));
                        }
                        let mut call_args: Vec<crate::runtime::CallArg> = values
                            .into_iter()
                            .map(|value| crate::runtime::CallArg {
                                value,
                                lvalue: None,
                            })
                            .collect();
                        crate::runtime::builtins::string_method(
                            self.env.interp,
                            method,
                            &mut text,
                            &mut call_args,
                            self.span,
                        )
                        .map_err(|error| error.message)
                    }
                    Value::Array(array) => {
                        if method_name == "Size" && values.is_empty() {
                            Ok(Value::Int(array.elements.len() as i64))
                        } else {
                            Err("Methods of the script cannot be called while debugging."
                                .to_owned())
                        }
                    }
                    _ => Err(format!(
                        "'{method_name}' is a method of the script or does not apply to this value; methods cannot be called while debugging."
                    )),
                }
            }
            _ => Err(
                "Functions and methods of the script cannot be called while debugging.".to_owned(),
            ),
        }
    }

    fn call_builtin(&mut self, name: &str, args: &[ExprId], depth: usize) -> Result<Value, String> {
        let Some(id) = BuiltinId::from_name(name) else {
            return Err(format!(
                "'{name}' is a function of the script or is unavailable; functions cannot be called while debugging."
            ));
        };
        if !allowed_builtin(id)
            || crate::runtime::builtins::ref_args(id)
                .iter()
                .any(|index| *index < args.len())
        {
            return Err(format!(
                "'{name}()' can change the script or its state and cannot be called while debugging."
            ));
        }
        let mut call_args = Vec::with_capacity(args.len());
        for arg in args {
            call_args.push(crate::runtime::CallArg {
                value: self.eval(*arg, depth + 1)?,
                lvalue: None,
            });
        }
        crate::runtime::builtins::invoke(self.env.interp, id, &mut call_args, self.span)
            .map_err(|error| error.message)
    }

    fn resolve_type(&self, type_id: crate::syntax::ast::TypeId) -> Result<Type, String> {
        let Some(type_expr) = self.tree.type_expr(type_id) else {
            return Err("The cast type is missing.".to_owned());
        };
        match &type_expr.kind {
            AstTypeKind::Primitive(primitive) => Ok(Type::from_primitive(*primitive)),
            AstTypeKind::Named(path) => {
                let names: Vec<String> = path
                    .iter()
                    .map(|symbol| self.text(*symbol).to_owned())
                    .collect();
                self.resolve_type_name(&names)
            }
            AstTypeKind::Template { path, args, .. } => {
                let head = path.first().map(|symbol| self.text(*symbol));
                if head == Some("array")
                    && args.len() == 1
                    && let Some(arg) = args.first()
                {
                    let element = self.resolve_type(*arg)?;
                    return Ok(Type::Array(Box::new(element)));
                }
                let names: Vec<String> = path
                    .iter()
                    .map(|symbol| self.text(*symbol).to_owned())
                    .collect();
                self.resolve_type_name(&names)
            }
            AstTypeKind::FunctionPointer { .. } | AstTypeKind::Error => {
                Err("Unknown type in cast.".to_owned())
            }
        }
    }

    fn resolve_type_name(&self, names: &[String]) -> Result<Type, String> {
        let Some(last) = names.last() else {
            return Err("Unknown type in cast.".to_owned());
        };
        if let Some(builtin) = crate::check::builtins::builtin_type(last) {
            return Ok(builtin);
        }
        let table = &self.env.interp.lowered.program.table;
        let program_interner = &self.env.interp.lowered.program.interner;
        let wanted = names.get(names.len().saturating_sub(2));
        for def in &table.type_defs {
            if program_interner.resolve(def.name) != last {
                continue;
            }
            if let Some(prefix) = wanted {
                let def_name = program_interner.resolve(def.name);
                let namespace: Vec<String> = def
                    .namespace
                    .iter()
                    .map(|symbol| program_interner.resolve(*symbol).to_owned())
                    .collect();
                if def_name != *prefix && !namespace.iter().any(|part| part == prefix) {
                    continue;
                }
            }
            return Ok(match &def.kind {
                TypeKind::Enum(_) => Type::Enum(def.id),
                TypeKind::Struct(_) | TypeKind::Typedef(_) => Type::Struct(def.id),
            });
        }
        Err(format!("Unknown type '{}'.", last))
    }
}

fn binary_result_type(op: BinaryOp, left: &Value, right: &Value) -> Type {
    match op {
        BinaryOp::Eq
        | BinaryOp::Ne
        | BinaryOp::Lt
        | BinaryOp::Le
        | BinaryOp::Gt
        | BinaryOp::Ge
        | BinaryOp::LogAnd
        | BinaryOp::LogOr => Type::Bool,
        BinaryOp::Add
            if matches!(left, Value::String(_) | Value::StringUtf16(_))
                || matches!(right, Value::String(_) | Value::StringUtf16(_)) =>
        {
            Type::String
        }
        BinaryOp::Div | BinaryOp::Mod | BinaryOp::Mul | BinaryOp::Sub | BinaryOp::Add => {
            if matches!(left, Value::Float(_)) || matches!(right, Value::Float(_)) {
                Type::Double
            } else if matches!(left, Value::Uint(_)) || matches!(right, Value::Uint(_)) {
                Type::Ulong
            } else {
                Type::Int
            }
        }
        BinaryOp::Shl | BinaryOp::Shr | BinaryOp::BitAnd | BinaryOp::BitXor | BinaryOp::BitOr => {
            if matches!(left, Value::Uint(_)) || matches!(right, Value::Uint(_)) {
                Type::Ulong
            } else {
                Type::Int
            }
        }
    }
}
