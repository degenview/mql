//! Reading a stopped MQL5 script's values.
//!
//! Nothing here keeps a pointer into the interpreter. A value the person can expand is named by a
//! [`ValueRef`]: the stop it belongs to, a frame, and a path of steps from a variable, global, or
//! watch expression. Expanding re-walks the path, so a reference whose script has since moved on
//! fails as stale instead of reading something else.

use std::collections::{HashMap, HashSet};

use crate::check::const_eval::ConstValue;
use crate::check::types::{BuiltinStruct, GlobalId, LocalId, Type, TypeDefId};
use crate::runtime::Interpreter;
use crate::runtime::value::{
    BUILTIN_STRUCT_ID, Value, builtin_struct_field_index, format_double_default,
};

use super::evaluate;
use super::expression::DebugExpression;
use super::frames::Frame;
use super::source_map::{DeclarationKind, SourceMap};

/// Longest value text shown in a row; the rest is in [`Variable::full`].
const SUMMARY_LIMIT: usize = 120;
/// Longest value text copied.
const FULL_LIMIT: usize = 4_096;
/// Most rows one expansion returns.
pub const PAGE_LIMIT: usize = 200;
/// Deepest path an expansion will follow.
const DEPTH_LIMIT: usize = 24;

/// Predefined MQL5 variables shown under Built-in.
const BUILTINS: &[&str] = &[
    "_Symbol",
    "_Period",
    "_Digits",
    "_Point",
    "_LastError",
    "_Bars",
    "_AppliedTo",
    "_UninitReason",
    "_IsX64",
    "_RandomSeed",
    "_StopFlag",
];

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Step {
    Local(LocalId),
    Global(GlobalId),
    Expression(String),
    Index(usize),
    Field(String),
}

/// A handle to something that can be expanded. Cheap to hold and to compare; useless once the
/// script resumes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ValueRef {
    generation: u64,
    frame: usize,
    path: Vec<Step>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    Local,
    Global,
    Persistent,
    BuiltIn,
}

impl Group {
    pub fn title(self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::Global => "Global",
            Self::Persistent => "Persistent",
            Self::BuiltIn => "Built-in",
        }
    }
}

/// One row of the variables panel, a watch result, or an expanded value.
#[derive(Clone, Debug, PartialEq)]
pub struct Variable {
    pub name: String,
    /// Shortened for a row.
    pub value: String,
    /// Everything, up to a limit, for copying and tooltips.
    pub full: String,
    pub type_name: String,
    pub is_na: bool,
    /// False for a name in scope whose declaration has not run yet.
    pub assigned: bool,
    /// Different from the last stop that was inspected.
    pub changed: bool,
    pub declaration: Option<DeclarationKind>,
    /// Press to see the parts.
    pub expand: Option<ValueRef>,
    /// For a row of a series; unused for MQL5.
    pub age: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VariableGroup {
    pub group: Group,
    pub variables: Vec<Variable>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub total: usize,
    pub start: usize,
    pub items: Vec<Variable>,
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum InspectError {
    /// The script has resumed since this reference was made.
    #[error("The script has moved on.")]
    Stale,
    /// The value is no longer there.
    #[error("The value is no longer available.")]
    Gone,
    #[error("{0}")]
    Failed(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Watched {
    Value(Variable),
    Error(String),
}

/// What inspecting needs of the stopped script.
pub(crate) struct Env<'a, 'h> {
    pub interp: &'a mut Interpreter<'h>,
    pub map: &'a SourceMap,
    pub frames: &'a [Frame],
    pub generation: u64,
}

impl Env<'_, '_> {
    fn frame_offset(&self, frame: usize) -> Option<usize> {
        self.frames
            .get(frame)?
            .location
            .map(|location| location.offset as usize)
    }

    fn read_local(&self, frame: usize, local: LocalId) -> Option<Value> {
        self.interp.debug_read_local(frame, local)
    }
}

// MARK: Listing

pub(crate) fn variables(
    env: &mut Env<'_, '_>,
    frame: usize,
    previous: &HashMap<String, String>,
) -> Vec<VariableGroup> {
    let Some(offset) = env.frame_offset(frame) else {
        return Vec::new();
    };
    let entries: Vec<&super::source_map::ScopeEntry> = env.map.visible(offset);
    let mut groups: [Vec<Variable>; 4] = Default::default();
    let mut shadowed: HashSet<String> = HashSet::new();
    for entry in entries.into_iter().rev() {
        let info = env
            .interp
            .lowered
            .program
            .bindings
            .locals
            .get(entry.local as usize);
        let static_type = info.and_then(|info| {
            (!matches!(info.type_, Type::Error | Type::Template(_))).then(|| {
                env.interp
                    .lowered
                    .program
                    .table
                    .display_type(&info.type_, &env.interp.lowered.program.interner)
            })
        });
        let value = env.read_local(frame, entry.local);
        let assigned = match entry.kind {
            DeclarationKind::Parameter => value.is_some(),
            DeclarationKind::Local | DeclarationKind::StaticLocal => value.is_some(),
        };
        let mut variable = match (&value, assigned) {
            (Some(value), true) => describe(
                env,
                &entry.name,
                value,
                static_type,
                frame,
                vec![Step::Local(entry.local)],
            ),
            _ => unassigned(&entry.name, static_type),
        };
        variable.declaration = Some(entry.kind);
        variable.changed = assigned
            && previous
                .get(&entry.name)
                .is_some_and(|old| *old != variable.full);
        shadowed.insert(entry.name.clone());
        let group = if entry.kind.is_static() {
            Group::Persistent
        } else {
            Group::Local
        };
        if let Some(slot) = groups.get_mut(group_index(group)) {
            slot.push(variable);
        }
    }

    let globals: Vec<(GlobalId, String, String, Value)> = env
        .interp
        .lowered
        .program
        .table
        .globals
        .iter()
        .filter_map(|global| {
            let name = env
                .interp
                .lowered
                .program
                .interner
                .resolve(global.name)
                .to_owned();
            let value = env.interp.debug_read_global(global.id)?;
            let type_name = env
                .interp
                .lowered
                .program
                .table
                .display_type(&global.type_, &env.interp.lowered.program.interner);
            Some((global.id, name, type_name, value))
        })
        .collect();
    for (id, name, type_name, value) in globals {
        let mut variable = describe(
            env,
            &name,
            &value,
            Some(type_name),
            frame,
            vec![Step::Global(id)],
        );
        variable.changed = previous.get(&name).is_some_and(|old| *old != variable.full);
        if let Some(slot) = groups.get_mut(group_index(Group::Global)) {
            slot.push(variable);
        }
    }

    let builtins: Vec<(String, Value)> = BUILTINS
        .iter()
        .filter(|name| !shadowed.contains(**name))
        .filter_map(|name| {
            predefined_value(env.interp, name).map(|value| ((*name).to_owned(), value))
        })
        .collect();
    for (name, value) in builtins {
        let mut variable = describe(env, &name, &value, None, frame, Vec::new());
        variable.changed = previous.get(&name).is_some_and(|old| *old != variable.full);
        if let Some(slot) = groups.get_mut(group_index(Group::BuiltIn)) {
            slot.push(variable);
        }
    }

    [
        (Group::Local, 0usize),
        (Group::Global, 1usize),
        (Group::Persistent, 2usize),
        (Group::BuiltIn, 3usize),
    ]
    .into_iter()
    .filter_map(|(group, index)| {
        let variables = std::mem::take(groups.get_mut(index)?);
        (!variables.is_empty()).then_some(VariableGroup { group, variables })
    })
    .collect()
}

fn group_index(group: Group) -> usize {
    match group {
        Group::Local => 0,
        Group::Global => 1,
        Group::Persistent => 2,
        Group::BuiltIn => 3,
    }
}

fn unassigned(name: &str, type_name: Option<String>) -> Variable {
    let text = "not assigned yet";
    Variable {
        name: name.to_owned(),
        value: text.to_owned(),
        full: text.to_owned(),
        type_name: type_name.unwrap_or_default(),
        is_na: false,
        assigned: false,
        changed: false,
        declaration: None,
        expand: None,
        age: None,
    }
}

fn describe(
    env: &Env<'_, '_>,
    name: &str,
    value: &Value,
    static_type: Option<String>,
    frame: usize,
    mut path: Vec<Step>,
) -> Variable {
    let full = summarize(env, value, 0);
    let type_name = static_type.unwrap_or_else(|| value_type_name(env, value));
    let expand = is_compound(value).then(|| {
        if path.is_empty() {
            path.push(Step::Expression(name.to_owned()));
        }
        ValueRef {
            generation: env.generation,
            frame,
            path,
        }
    });
    Variable {
        name: name.to_owned(),
        value: shortened(&full),
        full: truncate(&full, FULL_LIMIT),
        type_name,
        is_na: false,
        assigned: true,
        changed: false,
        declaration: None,
        expand,
        age: None,
    }
}

pub(crate) fn watch(env: &mut Env<'_, '_>, frame: usize, expression: &DebugExpression) -> Watched {
    match evaluate::evaluate(env, frame, expression) {
        Ok(value) => {
            let variable = describe(
                env,
                expression.source(),
                &value,
                None,
                frame,
                vec![Step::Expression(expression.source().to_owned())],
            );
            Watched::Value(variable)
        }
        Err(message) => Watched::Error(message),
    }
}

fn is_compound(value: &Value) -> bool {
    matches!(
        value,
        Value::Array(_) | Value::Struct(_, _) | Value::Object(_)
    )
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(limit).collect();
    cut.push('…');
    cut
}

fn shortened(text: &str) -> String {
    let single_line = text.replace('\n', "⏎");
    truncate(&single_line, SUMMARY_LIMIT)
}

// MARK: Formatting

pub(crate) fn summarize(env: &Env<'_, '_>, value: &Value, depth: usize) -> String {
    match value {
        Value::Void => "void".to_owned(),
        Value::Null => "NULL".to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Int(number) => number.to_string(),
        Value::Uint(number) => number.to_string(),
        Value::Float(number) => format_double_default(*number),
        Value::String(text) => format!("\"{text}\""),
        Value::StringUtf16(units) => format!(
            "\"{}\"",
            crate::runtime::value::units_to_lossy_string(units)
        ),
        Value::Color(color) => format_color(*color),
        Value::Datetime(time) => format_datetime(*time),
        Value::Function(id) => format!("<function {id}>"),
        Value::Array(array) => format!("size {}", array.elements.len()),
        Value::Struct(id, fields) => {
            if depth >= 2 {
                return "{…}".to_owned();
            }
            let parts: Vec<String> = if *id == BUILTIN_STRUCT_ID {
                let names = builtin_struct_candidate(fields)
                    .map(builtin_field_names)
                    .unwrap_or_else(|| vec![String::new(); fields.len()]);
                names
                    .iter()
                    .zip(fields.iter())
                    .take(3)
                    .map(|(name, field)| format!("{name}: {}", summarize(env, field, depth + 1)))
                    .collect()
            } else {
                let names: Vec<String> = env
                    .interp
                    .lowered
                    .fields(*id)
                    .iter()
                    .take(3)
                    .map(|(symbol, _)| {
                        env.interp
                            .lowered
                            .program
                            .interner
                            .resolve(*symbol)
                            .to_owned()
                    })
                    .collect();
                names
                    .iter()
                    .zip(fields.iter())
                    .map(|(name, field)| format!("{name}: {}", summarize(env, field, depth + 1)))
                    .collect()
            };
            let mut text = format!("{{ {} }}", parts.join(", "));
            if fields.len() > 3 {
                text = text.trim_end_matches(" }").to_owned() + ", … }";
            }
            text
        }
        Value::Object(object) => {
            let instance = object.borrow();
            if !instance.alive {
                return "(deleted)".to_owned();
            }
            if depth >= 2 {
                return "{…}".to_owned();
            }
            let names: Vec<String> = env
                .interp
                .lowered
                .fields(instance.class_id)
                .iter()
                .take(3)
                .map(|(symbol, _)| {
                    env.interp
                        .lowered
                        .program
                        .interner
                        .resolve(*symbol)
                        .to_owned()
                })
                .collect();
            let parts: Vec<String> = names
                .iter()
                .zip(instance.fields.iter())
                .map(|(name, field)| format!("{name}: {}", summarize(env, field, depth + 1)))
                .collect();
            let mut text = format!("{{ {} }}", parts.join(", "));
            if instance.fields.len() > 3 {
                text = text.trim_end_matches(" }").to_owned() + ", … }";
            }
            text
        }
    }
}

/// Plain text for a logpoint or a tooltip: strings are shown without quotes.
pub(crate) fn template_text(env: &Env<'_, '_>, value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::StringUtf16(units) => crate::runtime::value::units_to_lossy_string(units),
        other => summarize(env, other, 0),
    }
}

pub(crate) fn format_color(color: u32) -> String {
    let red = color & 0xFF;
    let green = (color >> 8) & 0xFF;
    let blue = (color >> 16) & 0xFF;
    format!("#{red:02X}{green:02X}{blue:02X}")
}

pub(crate) fn format_datetime(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let (year, month, day) = crate::runtime::value::civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

pub(crate) fn value_type_name(env: &Env<'_, '_>, value: &Value) -> String {
    match value {
        Value::Void => "void".to_owned(),
        Value::Null => "NULL".to_owned(),
        Value::Bool(_) => "bool".to_owned(),
        Value::Int(_) => "int".to_owned(),
        Value::Uint(_) => "uint".to_owned(),
        Value::Float(_) => "double".to_owned(),
        Value::String(_) | Value::StringUtf16(_) => "string".to_owned(),
        Value::Color(_) => "color".to_owned(),
        Value::Datetime(_) => "datetime".to_owned(),
        Value::Array(_) => "array".to_owned(),
        Value::Struct(id, fields) => {
            if *id == BUILTIN_STRUCT_ID {
                let name = builtin_struct_candidate(fields).map(|builtin| match builtin {
                    BuiltinStruct::MqlRates => "MqlRates",
                    BuiltinStruct::MqlTick => "MqlTick",
                    BuiltinStruct::MqlDateTime => "MqlDateTime",
                    BuiltinStruct::MqlParam => "MqlParam",
                });
                return name.unwrap_or("struct").to_owned();
            }
            env.interp
                .lowered
                .program
                .table
                .type_defs
                .get(*id as usize)
                .map(|def| {
                    env.interp
                        .lowered
                        .program
                        .interner
                        .resolve(def.name)
                        .to_owned()
                })
                .unwrap_or_else(|| "struct".to_owned())
        }
        Value::Object(object) => {
            let instance = object.borrow();
            env.interp
                .lowered
                .program
                .table
                .type_defs
                .get(instance.class_id as usize)
                .map(|def| {
                    env.interp
                        .lowered
                        .program
                        .interner
                        .resolve(def.name)
                        .to_owned()
                })
                .unwrap_or_else(|| "object".to_owned())
        }
        Value::Function(_) => "function".to_owned(),
    }
}

// MARK: Fields and predefined values

pub(crate) fn field_slot_by_name(
    interp: &Interpreter<'_>,
    class_id: TypeDefId,
    name: &str,
) -> Option<usize> {
    interp
        .lowered
        .fields(class_id)
        .iter()
        .position(|(symbol, _)| interp.lowered.program.interner.resolve(*symbol) == name)
}

pub(crate) fn builtin_field_names(builtin: BuiltinStruct) -> Vec<String> {
    let names: &[&str] = match builtin {
        BuiltinStruct::MqlRates => &[
            "time",
            "open",
            "high",
            "low",
            "close",
            "tick_volume",
            "spread",
            "real_volume",
        ],
        BuiltinStruct::MqlTick => &[
            "time",
            "bid",
            "ask",
            "last",
            "volume",
            "time_msc",
            "flags",
            "volume_real",
        ],
        BuiltinStruct::MqlDateTime => &[
            "year",
            "mon",
            "day",
            "hour",
            "min",
            "sec",
            "day_of_week",
            "day_of_year",
        ],
        BuiltinStruct::MqlParam => &["type", "integer_value", "double_value", "string_value"],
    };
    names.iter().map(|name| (*name).to_owned()).collect()
}

pub(crate) fn builtin_struct_candidate(fields: &[Value]) -> Option<BuiltinStruct> {
    [
        BuiltinStruct::MqlRates,
        BuiltinStruct::MqlTick,
        BuiltinStruct::MqlDateTime,
        BuiltinStruct::MqlParam,
    ]
    .into_iter()
    .find(|builtin| {
        let names = builtin_field_names(*builtin);
        names.len() == fields.len()
            && names.iter().zip(fields.iter()).all(|(name, value)| {
                let Some(expected) = builtin.field_type(name) else {
                    return false;
                };
                value_fits(value, &expected)
            })
    })
}

fn value_fits(value: &Value, expected: &Type) -> bool {
    matches!(
        (value, expected),
        (Value::Datetime(_), Type::Datetime)
            | (Value::Float(_), Type::Float | Type::Double)
            | (
                Value::Int(_),
                Type::Int | Type::Long | Type::Color | Type::Bool | Type::Enum(_)
            )
            | (Value::Uint(_), Type::Uint | Type::Ulong)
            | (Value::String(_), Type::String)
            | (Value::Bool(_), Type::Bool)
    )
}

pub(crate) fn read_field(
    interp: &Interpreter<'_>,
    value: &Value,
    name: &str,
) -> Result<Value, String> {
    match value {
        Value::Struct(id, fields) => {
            if *id == BUILTIN_STRUCT_ID {
                if let Some(builtin) = builtin_struct_candidate(fields)
                    && let Some(index) = builtin_struct_field_index(builtin, name)
                {
                    return fields
                        .get(index)
                        .cloned()
                        .ok_or_else(|| "The field is no longer available.".to_owned());
                }
                return Err(format!("The value has no field named '{name}'."));
            }
            let slot = field_slot_by_name(interp, *id, name)
                .ok_or_else(|| format!("The value has no field named '{name}'."))?;
            fields
                .get(slot)
                .cloned()
                .ok_or_else(|| "The field is no longer available.".to_owned())
        }
        Value::Object(object) => {
            let instance = object.borrow();
            if !instance.alive {
                return Err("The object has been deleted.".to_owned());
            }
            let slot = field_slot_by_name(interp, instance.class_id, name)
                .ok_or_else(|| format!("The object has no field named '{name}'."))?;
            instance
                .fields
                .get(slot)
                .cloned()
                .ok_or_else(|| "The field is no longer available.".to_owned())
        }
        Value::Null => Err("Member access on a NULL pointer.".to_owned()),
        other => Err(format!("A {} has no fields.", other.type_name())),
    }
}

pub(crate) fn predefined_value(interp: &Interpreter<'_>, name: &str) -> Option<Value> {
    let host = interp.host_ref();
    Some(match name {
        "_Symbol" => Value::String(host.symbol().to_owned()),
        "_Period" => Value::Int(i64::from(host.period())),
        "_Digits" => Value::Int(i64::from(host.digits())),
        "_Point" => Value::Float(host.point()),
        "_LastError" => Value::Int(i64::from(interp.last_error)),
        "_Bars" => Value::Int(
            host.bars(host.symbol(), host.period())
                .map_or(0, |bars| bars.len() as i64),
        ),
        "_AppliedTo" => Value::Int(if interp.indicator.applied_to != 0 {
            interp.indicator.applied_to
        } else {
            i64::from(interp.indicator.metadata.applied_price)
        }),
        "_UninitReason" => Value::Int(interp.indicator.uninit_reason),
        "_IsX64" => Value::Bool(true),
        "_RandomSeed" => Value::Int(interp.rng as i64),
        "_StopFlag" => Value::Bool(host.is_stopped()),
        _ => return None,
    })
}

pub(crate) fn const_to_value(interp: &Interpreter<'_>, value: &ConstValue) -> Value {
    match value {
        ConstValue::Int(v) => match i64::try_from(*v) {
            Ok(int) => Value::Int(int),
            Err(_) => Value::Uint(*v as u64),
        },
        ConstValue::Float(v) => Value::Float(*v),
        ConstValue::Bool(v) => Value::Bool(*v),
        ConstValue::String(symbol) => {
            Value::String(interp.lowered.program.interner.resolve(*symbol).to_owned())
        }
        ConstValue::Char(v) => Value::Int(i64::from(*v)),
        ConstValue::Date(v) => Value::Datetime(*v),
        ConstValue::Color(v) => Value::Color(*v),
        ConstValue::Null => Value::Null,
    }
}

// MARK: Expanding

fn resolve(env: &mut Env<'_, '_>, reference: &ValueRef) -> Result<Value, InspectError> {
    if reference.generation != env.generation {
        return Err(InspectError::Stale);
    }
    if reference.frame >= env.frames.len() || reference.path.len() > DEPTH_LIMIT {
        return Err(InspectError::Gone);
    }
    let mut steps = reference.path.iter();
    let mut value = match steps.next() {
        Some(Step::Local(local)) => env
            .interp
            .debug_read_local(reference.frame, *local)
            .ok_or(InspectError::Gone)?,
        Some(Step::Global(global)) => env
            .interp
            .debug_read_global(*global)
            .ok_or(InspectError::Gone)?,
        Some(Step::Expression(text)) => {
            let expression = super::expression::parse(text)
                .map_err(|error| InspectError::Failed(error.message))?;
            evaluate::evaluate(env, reference.frame, &expression).map_err(InspectError::Failed)?
        }
        _ => return Err(InspectError::Gone),
    };
    for step in steps {
        value = match step {
            Step::Index(index) => match value {
                Value::Array(array) => array
                    .elements
                    .get(*index)
                    .cloned()
                    .ok_or(InspectError::Gone)?,
                _ => return Err(InspectError::Gone),
            },
            Step::Field(name) => {
                read_field(env.interp, &value, name).map_err(InspectError::Failed)?
            }
            _ => return Err(InspectError::Gone),
        };
    }
    Ok(value)
}

pub(crate) fn expand(
    env: &mut Env<'_, '_>,
    reference: &ValueRef,
    start: usize,
    limit: usize,
) -> Result<Page, InspectError> {
    let value = resolve(env, reference)?;
    match value {
        Value::Array(array) => {
            let total = array.elements.len();
            let start = start.min(total);
            let end = start.saturating_add(limit).min(total);
            let mut items = Vec::new();
            for index in start..end {
                let Some(element) = array.elements.get(index) else {
                    continue;
                };
                let mut path = reference.path.clone();
                path.push(Step::Index(index));
                let mut variable = describe(
                    env,
                    &format!("[{index}]"),
                    element,
                    None,
                    reference.frame,
                    path,
                );
                variable.declaration = None;
                items.push(variable);
            }
            Ok(Page {
                total,
                start,
                items,
            })
        }
        Value::Struct(id, fields) => {
            let names: Vec<(String, Option<String>)> = if id == BUILTIN_STRUCT_ID {
                builtin_struct_candidate(&fields)
                    .map(|builtin| {
                        let names = builtin_field_names(builtin);
                        names.into_iter().map(|name| (name, None)).collect()
                    })
                    .unwrap_or_else(|| {
                        (0..fields.len())
                            .map(|index| (format!("[{index}]"), None))
                            .collect()
                    })
            } else {
                env.interp
                    .lowered
                    .fields(id)
                    .iter()
                    .map(|(symbol, ty)| {
                        (
                            env.interp
                                .lowered
                                .program
                                .interner
                                .resolve(*symbol)
                                .to_owned(),
                            Some(
                                env.interp
                                    .lowered
                                    .program
                                    .table
                                    .display_type(ty, &env.interp.lowered.program.interner),
                            ),
                        )
                    })
                    .collect()
            };
            fields_page(env, reference, &fields, &names, start, limit)
        }
        Value::Object(object) => {
            let instance = object.borrow();
            if !instance.alive {
                return Err(InspectError::Failed(
                    "The object has been deleted.".to_owned(),
                ));
            }
            let fields = instance.fields.clone();
            let class_id = instance.class_id;
            drop(instance);
            let names: Vec<(String, Option<String>)> = env
                .interp
                .lowered
                .fields(class_id)
                .iter()
                .map(|(symbol, ty)| {
                    (
                        env.interp
                            .lowered
                            .program
                            .interner
                            .resolve(*symbol)
                            .to_owned(),
                        Some(
                            env.interp
                                .lowered
                                .program
                                .table
                                .display_type(ty, &env.interp.lowered.program.interner),
                        ),
                    )
                })
                .collect();
            fields_page(env, reference, &fields, &names, start, limit)
        }
        _ => Err(InspectError::Failed(
            "This value has no parts to show.".to_owned(),
        )),
    }
}

fn fields_page(
    env: &Env<'_, '_>,
    reference: &ValueRef,
    fields: &[Value],
    names: &[(String, Option<String>)],
    start: usize,
    limit: usize,
) -> Result<Page, InspectError> {
    let total = fields.len().max(names.len());
    let start = start.min(total);
    let end = start.saturating_add(limit).min(total);
    let mut items = Vec::new();
    for index in start..end {
        let Some(value) = fields.get(index) else {
            continue;
        };
        let (name, type_name) = names
            .get(index)
            .cloned()
            .unwrap_or_else(|| (format!("[{index}]"), None));
        let mut path = reference.path.clone();
        path.push(Step::Field(name.clone()));
        let variable = describe(env, &name, value, type_name, reference.frame, path);
        items.push(variable);
    }
    Ok(Page {
        total,
        start,
        items,
    })
}
