//! Built-in functions implemented by the stage 3 runtime.

use super::interpreter::{CallArg, Interpreter, RuntimeOutput, runtime_error};
use super::value::*;
use crate::diagnostic::{Code, Diagnostic};
use crate::lower::{BuiltinId, StringMethodId};
use crate::span::Span;

pub(crate) fn ref_args(id: BuiltinId) -> &'static [usize] {
    match id {
        BuiltinId::ArrayResize
        | BuiltinId::ArraySetAsSeries
        | BuiltinId::ArrayInitialize
        | BuiltinId::ArrayFill
        | BuiltinId::ArraySort
        | BuiltinId::ArrayInsert
        | BuiltinId::ArrayRemove
        | BuiltinId::ArrayReverse
        | BuiltinId::ArraySwap
        | BuiltinId::ArrayFree => &[0],
        BuiltinId::ArrayCopy => &[0],
        BuiltinId::StringReplace
        | BuiltinId::StringSetCharacter
        | BuiltinId::StringFill
        | BuiltinId::StringReserve
        | BuiltinId::StringInit => &[0],
        BuiltinId::StringSplit => &[2],
        BuiltinId::StringToCharArray | BuiltinId::StringToShortArray | BuiltinId::TimeToStruct => {
            &[1]
        }
        BuiltinId::CharArrayToString | BuiltinId::ShortArrayToString => &[],
        BuiltinId::ColorToPRGB => &[1, 2, 3],
        _ => &[],
    }
}

fn invalid(span: Span, message: impl Into<String>) -> Diagnostic {
    runtime_error(Code::RuntimeInvalidArguments, span, message)
}

fn value_at(args: &[CallArg], index: usize, span: Span) -> Result<&Value, Diagnostic> {
    args.get(index)
        .map(|arg| &arg.value)
        .ok_or_else(|| invalid(span, format!("missing argument {}", index + 1)))
}

fn value_mut(args: &mut [CallArg], index: usize, span: Span) -> Result<&mut Value, Diagnostic> {
    args.get_mut(index)
        .map(|arg| &mut arg.value)
        .ok_or_else(|| invalid(span, format!("missing argument {}", index + 1)))
}

fn number(args: &[CallArg], index: usize, span: Span) -> Result<f64, Diagnostic> {
    value_at(args, index, span)?
        .as_f64()
        .ok_or_else(|| invalid(span, format!("argument {} must be numeric", index + 1)))
}

fn integer(args: &[CallArg], index: usize, span: Span) -> Result<i64, Diagnostic> {
    value_at(args, index, span)?
        .as_i64()
        .ok_or_else(|| invalid(span, format!("argument {} must be an integer", index + 1)))
}

fn optional_integer(
    args: &[CallArg],
    index: usize,
    default: i64,
    span: Span,
) -> Result<i64, Diagnostic> {
    if index < args.len() {
        integer(args, index, span)
    } else {
        Ok(default)
    }
}

fn string(args: &[CallArg], index: usize, span: Span) -> Result<String, Diagnostic> {
    match value_at(args, index, span)? {
        Value::String(text) => Ok(text.clone()),
        Value::Null | Value::Void => Ok(String::new()),
        other => Ok(other.as_text().unwrap_or("").to_owned()),
    }
}

fn array_mut(
    args: &mut [CallArg],
    index: usize,
    span: Span,
) -> Result<&mut ArrayValue, Diagnostic> {
    match args.get_mut(index).map(|arg| &mut arg.value) {
        Some(Value::Array(array)) => Ok(array),
        _ => Err(invalid(
            span,
            format!("argument {} must be an array", index + 1),
        )),
    }
}

fn array_ref(args: &[CallArg], index: usize, span: Span) -> Result<&ArrayValue, Diagnostic> {
    match value_at(args, index, span)? {
        Value::Array(array) => Ok(array),
        _ => Err(invalid(
            span,
            format!("argument {} must be an array", index + 1),
        )),
    }
}

pub(crate) fn invoke(
    interp: &mut Interpreter<'_>,
    id: BuiltinId,
    args: &mut [CallArg],
    span: Span,
) -> Result<Value, Diagnostic> {
    use BuiltinId::*;
    match id {
        // ------------------------------------------------------------------ math
        MathAbs => Ok(Value::Float(number(args, 0, span)?.abs())),
        MathArccos => Ok(Value::Float(number(args, 0, span)?.acos())),
        MathArcsin => Ok(Value::Float(number(args, 0, span)?.asin())),
        MathArctan => Ok(Value::Float(number(args, 0, span)?.atan())),
        MathCeil => Ok(Value::Float(number(args, 0, span)?.ceil())),
        MathCos => Ok(Value::Float(number(args, 0, span)?.cos())),
        MathExp => Ok(Value::Float(number(args, 0, span)?.exp())),
        MathFloor => Ok(Value::Float(number(args, 0, span)?.floor())),
        MathLog => Ok(Value::Float(number(args, 0, span)?.ln())),
        MathLog10 => Ok(Value::Float(number(args, 0, span)?.log10())),
        MathMax => Ok(Value::Float(
            number(args, 0, span)?.max(number(args, 1, span)?),
        )),
        MathMin => Ok(Value::Float(
            number(args, 0, span)?.min(number(args, 1, span)?),
        )),
        MathMod => {
            let a = number(args, 0, span)?;
            let b = number(args, 1, span)?;
            Ok(Value::Float(if b == 0.0 { f64::NAN } else { a % b }))
        }
        MathPow => Ok(Value::Float(
            number(args, 0, span)?.powf(number(args, 1, span)?),
        )),
        MathRand => Ok(Value::Int((interp.next_random() % 32768) as i64)),
        MathRound => Ok(Value::Float(number(args, 0, span)?.round())),
        MathSin => Ok(Value::Float(number(args, 0, span)?.sin())),
        MathSqrt => Ok(Value::Float(number(args, 0, span)?.sqrt())),
        MathSrand => {
            let seed = integer(args, 0, span)?;
            interp.set_random_seed(seed as u64);
            Ok(Value::Void)
        }
        MathTan => Ok(Value::Float(number(args, 0, span)?.tan())),
        MathIsValidNumber => Ok(Value::Bool(number(args, 0, span)?.is_finite())),

        // ------------------------------------------------------------------ strings
        StringLen => Ok(Value::Int(string(args, 0, span)?.chars().count() as i64)),
        StringSubstr => {
            let text = string(args, 0, span)?;
            let start = integer(args, 1, span)?;
            let length = optional_integer(args, 2, -1, span)?;
            let chars: Vec<char> = text.chars().collect();
            if start < 0 || start as usize >= chars.len() {
                return Ok(Value::String(String::new()));
            }
            let start_index = start as usize;
            let end = if length < 0 {
                chars.len()
            } else {
                start_index.saturating_add(length as usize).min(chars.len())
            };
            let result: String = chars.get(start_index..end).unwrap_or(&[]).iter().collect();
            Ok(Value::String(result))
        }
        StringFind => {
            let text = string(args, 0, span)?;
            let needle = string(args, 1, span)?;
            let start = optional_integer(args, 2, 0, span)?.max(0) as usize;
            let text_chars: Vec<char> = text.chars().collect();
            let needle_chars: Vec<char> = needle.chars().collect();
            if needle_chars.is_empty() {
                return Ok(Value::Int(start.min(text_chars.len()) as i64));
            }
            let mut found = -1i64;
            if start < text_chars.len() && needle_chars.len() <= text_chars.len() {
                for index in start..=text_chars.len().saturating_sub(needle_chars.len()) {
                    if text_chars
                        .get(index..index.saturating_add(needle_chars.len()))
                        .is_some_and(|slice| slice == needle_chars.as_slice())
                    {
                        found = index as i64;
                        break;
                    }
                }
            }
            Ok(Value::Int(found))
        }
        StringReplace => {
            let text = string(args, 0, span)?;
            let find = string(args, 1, span)?;
            let replacement = string(args, 2, span)?;
            if find.is_empty() {
                return Ok(Value::Int(0));
            }
            let count = text.matches(&find).count() as i64;
            let replaced = text.replace(&find, &replacement);
            *value_mut(args, 0, span)? = Value::String(replaced);
            Ok(Value::Int(count))
        }
        StringSplit => {
            let text = string(args, 0, span)?;
            let separator = separator_text(value_at(args, 1, span)?);
            let parts: Vec<Value> = if separator.is_empty() {
                text.chars()
                    .map(|ch| Value::String(ch.to_string()))
                    .collect()
            } else {
                text.split(&separator)
                    .map(|part| Value::String(part.to_owned()))
                    .collect()
            };
            let count = parts.len() as i64;
            if args.len() > 2 {
                *value_mut(args, 2, span)? = Value::array(parts);
            }
            Ok(Value::Int(count))
        }
        StringFormat => {
            let format = string(args, 0, span)?;
            let values: Vec<Value> = args.iter().skip(1).map(|arg| arg.value.clone()).collect();
            Ok(Value::String(format_mql(&format, &values, span)?))
        }
        StringConcatenate => {
            let mut out = String::new();
            for arg in args.iter() {
                out.push_str(&interp.value_to_string(&arg.value)?);
            }
            Ok(Value::String(out))
        }
        StringTrimLeft => Ok(Value::String(
            string(args, 0, span)?.trim_start().to_owned(),
        )),
        StringTrimRight => Ok(Value::String(string(args, 0, span)?.trim_end().to_owned())),
        StringToLower => Ok(Value::String(string(args, 0, span)?.to_lowercase())),
        StringToUpper => Ok(Value::String(string(args, 0, span)?.to_uppercase())),
        StringGetCharacter => {
            let text = string(args, 0, span)?;
            let index = integer(args, 1, span)?.max(0) as usize;
            let code = text.chars().nth(index).map_or(0, |ch| ch as u32);
            Ok(Value::Int(i64::from(code as u16)))
        }
        StringSetCharacter => {
            let mut text = string(args, 0, span)?;
            let index = integer(args, 1, span)?.max(0) as usize;
            let code = integer(args, 2, span)?.max(0) as u32;
            let mut chars: Vec<char> = text.chars().collect();
            if index < chars.len() {
                if let Some(slot) = chars.get_mut(index) {
                    *slot = char::from_u32(code).unwrap_or('\u{FFFD}');
                }
                text = chars.into_iter().collect();
                *value_mut(args, 0, span)? = Value::String(text);
                Ok(Value::Bool(true))
            } else {
                Ok(Value::Bool(false))
            }
        }
        StringBufferLen => Ok(Value::Int(string(args, 0, span)?.len() as i64)),
        StringFill => {
            let ch = char::from_u32(integer(args, 1, span)?.max(0) as u32).unwrap_or('\u{FFFD}');
            let count = optional_integer(args, 2, 1, span)?.max(0) as usize;
            let text: String = std::iter::repeat_n(ch, count.min(10_000_000)).collect();
            *value_mut(args, 0, span)? = Value::String(text);
            Ok(Value::Bool(true))
        }
        StringReserve => Ok(Value::Bool(true)),
        StringInit => {
            let count = integer(args, 1, span)?.max(0) as usize;
            let ch = if args.len() > 2 {
                char::from_u32(integer(args, 2, span)?.max(0) as u32).unwrap_or('\u{FFFD}')
            } else {
                ' '
            };
            let text: String = std::iter::repeat_n(ch, count.min(10_000_000)).collect();
            *value_mut(args, 0, span)? = Value::String(text);
            Ok(Value::Bool(true))
        }
        StringCompare => {
            let a = string(args, 0, span)?;
            let b = string(args, 1, span)?;
            let case_sensitive = if args.len() > 2 {
                value_at(args, 2, span)?.truthy()
            } else {
                true
            };
            let ordering = if case_sensitive {
                a.cmp(&b)
            } else {
                a.to_lowercase().cmp(&b.to_lowercase())
            };
            Ok(Value::Int(match ordering {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }))
        }

        // ------------------------------------------------------------------ conversion
        DoubleToString => {
            let value = number(args, 0, span)?;
            let digits = optional_integer(args, 1, 8, span)? as i32;
            Ok(Value::String(double_to_string(value, digits)))
        }
        NormalizeDouble => {
            let value = number(args, 0, span)?;
            let digits = optional_integer(args, 1, 0, span)? as i32;
            Ok(Value::Float(normalize_double(value, digits)))
        }
        IntegerToString => {
            let value = integer(args, 0, span)?;
            let length = optional_integer(args, 1, 0, span)?.max(0) as usize;
            let fill = if args.len() > 2 {
                char::from_u32(integer(args, 2, span)?.max(0) as u32).unwrap_or(' ')
            } else {
                ' '
            };
            let mut text = value.to_string();
            if length > text.len() {
                let padding = length.saturating_sub(text.len());
                let mut padded: String = std::iter::repeat_n(fill, padding.min(1000)).collect();
                padded.push_str(&text);
                text = padded;
            }
            Ok(Value::String(text))
        }
        StringToInteger => Ok(Value::Int(
            parse_i128_prefix(&string(args, 0, span)?)
                .and_then(|value| i64::try_from(value).ok())
                .unwrap_or(0),
        )),
        StringToDouble => Ok(Value::Float(
            parse_number_prefix(&string(args, 0, span)?).unwrap_or(0.0),
        )),
        CharToString | ShortToString => {
            let code = integer(args, 0, span)?;
            let ch = char::from_u32((code as u32) & 0xFFFF).unwrap_or('\u{FFFD}');
            Ok(Value::String(ch.to_string()))
        }
        StringToCharArray | StringToShortArray => {
            let text = string(args, 0, span)?;
            let start = optional_integer(args, 2, 0, span)?.max(0) as usize;
            let count = optional_integer(args, 3, -1, span)?;
            let mut chars: Vec<Value> = text
                .chars()
                .skip(start)
                .map(|ch| Value::Int(i64::from(ch as u32)))
                .collect();
            if count >= 0 {
                chars.truncate(count as usize);
            }
            let total = chars.len() as i64;
            if args.len() > 1 {
                *value_mut(args, 1, span)? = Value::array(chars);
            }
            Ok(Value::Int(total))
        }
        CharArrayToString | ShortArrayToString => {
            let array = array_ref(args, 0, span)?;
            let start = optional_integer(args, 1, 0, span)?.max(0) as usize;
            let count = optional_integer(args, 2, -1, span)?;
            let iter = array.elements.iter().skip(start);
            let iter: Box<dyn Iterator<Item = &Value>> = if count >= 0 {
                Box::new(iter.take(count as usize))
            } else {
                Box::new(iter)
            };
            let text: String = iter
                .filter_map(|value| value.as_i64())
                .filter_map(|code| char::from_u32((code as u32) & 0xFFFF))
                .collect();
            Ok(Value::String(text))
        }
        ColorToString => {
            let color = integer(args, 0, span)? as u32;
            let mode = args.len() > 1 && value_at(args, 1, span)?.truthy();
            let text = if mode {
                format!("0x00{:06X}", color)
            } else {
                format!(
                    "{},{},{}",
                    color & 0xFF,
                    (color >> 8) & 0xFF,
                    (color >> 16) & 0xFF
                )
            };
            Ok(Value::String(text))
        }
        StringToColor => {
            let text = string(args, 0, span)?;
            let trimmed = text.trim();
            let value = if let Some(hex) = trimmed
                .strip_prefix("0x")
                .or_else(|| trimmed.strip_prefix("0X"))
            {
                u32::from_str_radix(hex, 16).unwrap_or(0)
            } else {
                let parts: Vec<&str> = trimmed.split(',').collect();
                if parts.len() >= 3 {
                    let r = parts
                        .first()
                        .and_then(|p| p.trim().parse::<u32>().ok())
                        .unwrap_or(0);
                    let g = parts
                        .get(1)
                        .and_then(|p| p.trim().parse::<u32>().ok())
                        .unwrap_or(0);
                    let b = parts
                        .get(2)
                        .and_then(|p| p.trim().parse::<u32>().ok())
                        .unwrap_or(0);
                    ((b & 0xFF) << 16) | ((g & 0xFF) << 8) | (r & 0xFF)
                } else {
                    trimmed.parse::<u32>().unwrap_or(0)
                }
            };
            Ok(Value::Color(value))
        }
        EnumToString => {
            let value = integer(args, 0, span)?;
            let mut found: Option<String> = None;
            for def in &interp.lowered.program.table.type_defs {
                if let crate::check::table::TypeKind::Enum(info) = &def.kind {
                    for member in &info.members {
                        if member.value == i128::from(value) {
                            found = Some(interp.interner_resolve(member.name).to_owned());
                            break;
                        }
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            Ok(Value::String(found.unwrap_or_else(|| value.to_string())))
        }
        TimeToString => {
            let time = integer(args, 0, span)?;
            let mode = optional_integer(args, 1, 3, span)?;
            let date_only = mode == 1;
            let time_only = mode == 2;
            let formatted = format_datetime(time, date_only, time_only);
            Ok(Value::String(formatted))
        }
        StringToTime => Ok(Value::Datetime(parse_datetime(&string(args, 0, span)?))),
        TimeToStruct => {
            let time = integer(args, 0, span)?;
            let fields = time_struct_values(time);
            if args.len() > 1 {
                *value_mut(args, 1, span)? = Value::Struct(0, fields);
            }
            Ok(Value::Bool(true))
        }
        StructToTime => {
            let fields = match value_at(args, 0, span)? {
                Value::Struct(_, fields) => fields.clone(),
                _ => return Err(invalid(span, "StructToTime expects MqlDateTime")),
            };
            let value =
                |index: usize| -> i64 { fields.get(index).and_then(Value::as_i64).unwrap_or(0) };
            let days = days_from_civil(value(0), value(1), value(2));
            let seconds = days * 86_400 + value(3) * 3600 + value(4) * 60 + value(5);
            Ok(Value::Datetime(seconds))
        }
        ColorToARGB => {
            let color = integer(args, 0, span)? as u32;
            let alpha = if args.len() > 1 && value_at(args, 1, span)?.truthy() {
                0xFFu32
            } else {
                (color >> 24) & 0xFF
            };
            let argb = (alpha << 24)
                | (((color >> 16) & 0xFF) << 16)
                | (((color >> 8) & 0xFF) << 8)
                | (color & 0xFF);
            Ok(Value::Uint(u64::from(argb)))
        }
        ColorToPRGB => {
            let color = integer(args, 0, span)? as u32;
            let r = color & 0xFF;
            let g = (color >> 8) & 0xFF;
            let b = (color >> 16) & 0xFF;
            for (offset, component) in [r, g, b].into_iter().enumerate() {
                if let Some(arg) = args.get_mut(offset + 1) {
                    arg.value = Value::Int(i64::from(component));
                }
            }
            Ok(Value::Int(1))
        }

        // ------------------------------------------------------------------ arrays
        ArrayResize => {
            let new_size = integer(args, 1, span)?;
            let array = array_mut(args, 0, span)?;
            if !(0..=10_000_000).contains(&new_size) {
                interp.set_last_error(4006);
                return Ok(Value::Int(-1));
            }
            let target = new_size as usize;
            if target > array.elements.len() {
                let fill = Value::Int(0);
                array.elements.resize(target, fill);
            } else {
                array.elements.truncate(target);
            }
            Ok(Value::Int(new_size))
        }
        ArraySize => Ok(Value::Int(array_ref(args, 0, span)?.elements.len() as i64)),
        ArrayRange => {
            let array = array_ref(args, 0, span)?;
            let range = integer(args, 1, span)?.max(1) as usize;
            let mut current: &[Value] = &array.elements;
            for _ in 1..range {
                if let Some(Value::Array(inner)) = current.first() {
                    current = &inner.elements;
                } else {
                    return Ok(Value::Int(0));
                }
            }
            Ok(Value::Int(current.len() as i64))
        }
        ArrayGetAsSeries => Ok(Value::Bool(array_ref(args, 0, span)?.as_series)),
        ArraySetAsSeries => {
            let flag = value_at(args, 1, span)?.truthy();
            array_mut(args, 0, span)?.as_series = flag;
            Ok(Value::Bool(true))
        }
        ArrayIsSeries => Ok(Value::Bool(array_ref(args, 0, span)?.as_series)),
        ArrayIsDynamic => Ok(Value::Bool(true)),
        ArrayInitialize => {
            let value = value_at(args, 1, span)?.clone();
            let array = array_mut(args, 0, span)?;
            for element in &mut array.elements {
                *element = value.clone();
            }
            Ok(Value::Int(array.elements.len() as i64))
        }
        ArrayFill => {
            let start = integer(args, 1, span)?.max(0) as usize;
            let count = integer(args, 2, span)?.max(0) as usize;
            let value = value_at(args, 3, span)?.clone();
            let array = array_mut(args, 0, span)?;
            for index in start..start.saturating_add(count).min(array.elements.len()) {
                if let Some(slot) = array.elements.get_mut(index) {
                    *slot = value.clone();
                }
            }
            Ok(Value::Void)
        }
        ArrayCopy => {
            let source = array_ref(args, 1, span)?.elements.clone();
            let dst_start = optional_integer(args, 2, 0, span)?.max(0) as usize;
            let src_start = optional_integer(args, 3, 0, span)?.max(0) as usize;
            let count = optional_integer(args, 4, -1, span)?;
            let available = source.len().saturating_sub(src_start);
            let count = if count < 0 {
                available
            } else {
                (count as usize).min(available)
            };
            let array = array_mut(args, 0, span)?;
            let needed = dst_start.saturating_add(count);
            if array.elements.len() < needed {
                array.elements.resize(needed, Value::Int(0));
            }
            for offset in 0..count {
                if let (Some(dst), Some(src)) = (
                    array.elements.get_mut(dst_start + offset),
                    source.get(src_start + offset),
                ) {
                    *dst = src.clone();
                }
            }
            Ok(Value::Int(count as i64))
        }
        ArraySort => {
            let array = array_mut(args, 0, span)?;
            array.elements.sort_by(compare_sort);
            Ok(Value::Bool(true))
        }
        ArrayBsearch => {
            let array = array_ref(args, 0, span)?;
            let needle = value_at(args, 1, span)?;
            let found = array
                .elements
                .iter()
                .position(|value| values_equal_for_builtin(value, needle));
            Ok(Value::Int(found.map_or(-1, |index| index as i64)))
        }
        ArrayMaximum | ArrayMinimum => {
            let array = array_ref(args, 0, span)?;
            let start = optional_integer(args, 1, 0, span)?.max(0) as usize;
            let count = optional_integer(args, 2, -1, span)?;
            let len = array.elements.len();
            if start >= len {
                return Ok(Value::Int(-1));
            }
            let end = if count < 0 {
                len
            } else {
                start.saturating_add(count as usize).min(len)
            };
            let want_max = matches!(id, ArrayMaximum);
            let mut best_index = start;
            let mut best_value = array
                .elements
                .get(start)
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            for index in start + 1..end {
                let value = array
                    .elements
                    .get(index)
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                if (want_max && value > best_value) || (!want_max && value < best_value) {
                    best_value = value;
                    best_index = index;
                }
            }
            Ok(Value::Int(best_index as i64))
        }
        ArrayInsert => {
            let position = integer(args, 1, span)?.max(0) as usize;
            let value = value_at(args, 2, span)?.clone();
            let array = array_mut(args, 0, span)?;
            if position > array.elements.len() {
                return Ok(Value::Bool(false));
            }
            array.elements.insert(position, value);
            Ok(Value::Bool(true))
        }
        ArrayRemove => {
            let position = integer(args, 1, span)?.max(0) as usize;
            let count = optional_integer(args, 2, 1, span)?.max(0) as usize;
            let array = array_mut(args, 0, span)?;
            let end = position.saturating_add(count).min(array.elements.len());
            if position >= array.elements.len() {
                return Ok(Value::Bool(false));
            }
            array.elements.drain(position..end);
            Ok(Value::Bool(true))
        }
        ArrayReverse => {
            let start = optional_integer(args, 1, 0, span)?.max(0) as usize;
            let requested = if args.len() > 2 {
                Some(optional_integer(args, 2, 0, span)?.max(0) as usize)
            } else {
                None
            };
            let array = array_mut(args, 0, span)?;
            let len = array.elements.len();
            if start < len {
                let count = requested.unwrap_or(len - start);
                let end = start.saturating_add(count).min(len);
                if let Some(slice) = array.elements.get_mut(start..end) {
                    slice.reverse();
                }
            }
            Ok(Value::Bool(true))
        }
        ArraySwap => {
            let a = integer(args, 1, span)?.max(0) as usize;
            let b = integer(args, 2, span)?.max(0) as usize;
            let array = array_mut(args, 0, span)?;
            if a < array.elements.len() && b < array.elements.len() {
                array.elements.swap(a, b);
                Ok(Value::Bool(true))
            } else {
                Ok(Value::Bool(false))
            }
        }
        ArrayFree => {
            let array = array_mut(args, 0, span)?;
            array.elements.clear();
            Ok(Value::Void)
        }

        // ------------------------------------------------------------------ date and time
        TimeCurrent | TimeLocal | TimeGMT | TimeTradeServer => {
            Ok(Value::Datetime(interp.host_now_ms().div_euclid(1000)))
        }
        TimeDay => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 2))),
        TimeDayOfWeek => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 6))),
        TimeHour => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 3))),
        TimeMinute => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 4))),
        TimeMonth => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 1))),
        TimeSeconds => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 5))),
        TimeYear => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 0))),
        TimeDayOfYear => Ok(Value::Int(datetime_part(integer(args, 0, span)?, 7))),

        // ------------------------------------------------------------------ common
        Print => {
            let mut line = String::new();
            for arg in args.iter() {
                line.push_str(&interp.value_to_string(&arg.value)?);
            }
            interp.push_output(RuntimeOutput::Print(line));
            Ok(Value::Void)
        }
        PrintFormat => {
            let format = string(args, 0, span)?;
            let values: Vec<Value> = args.iter().skip(1).map(|arg| arg.value.clone()).collect();
            let line = format_mql(&format, &values, span)?;
            interp.push_output(RuntimeOutput::Print(line));
            Ok(Value::Void)
        }
        Comment => {
            let mut line = String::new();
            for arg in args.iter() {
                line.push_str(&interp.value_to_string(&arg.value)?);
            }
            interp.push_output(RuntimeOutput::Comment(line));
            Ok(Value::Void)
        }
        Alert => {
            let mut line = String::new();
            for arg in args.iter() {
                line.push_str(&interp.value_to_string(&arg.value)?);
            }
            interp.push_output(RuntimeOutput::Alert(line));
            Ok(Value::Void)
        }
        GetLastError => Ok(Value::Int(i64::from(interp.last_error))),
        ResetLastError => {
            interp.last_error = 0;
            Ok(Value::Void)
        }
        SetUserError => {
            let code = integer(args, 0, span)?;
            if (1..=65_535).contains(&code) {
                interp.last_error = code as i32;
                Ok(Value::Bool(true))
            } else {
                Ok(Value::Bool(false))
            }
        }
        GetTickCount => Ok(Value::Int(interp.host_tick_ms() & 0xFFFF_FFFF)),
        GetTickCount64 => Ok(Value::Int(interp.host_tick_ms())),
        GetMicrosecondCount => Ok(Value::Uint(interp.host_microseconds())),
        IsStopped => Ok(Value::Bool(interp.host_stopped())),
        UninitializeReason => Ok(Value::Int(0)),
        TerminalInfoInteger | MQLInfoInteger => Ok(Value::Int(0)),
        TerminalInfoDouble => Ok(Value::Float(0.0)),
        TerminalInfoString | MQLInfoString => Ok(Value::String(String::new())),
    }
}

fn separator_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other
            .as_i64()
            .and_then(|code| char::from_u32((code as u32) & 0xFFFF))
            .map_or_else(String::new, |ch| ch.to_string()),
    }
}

fn compare_sort(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a, b) {
        (Value::String(x), Value::String(y)) => x.cmp(y),
        _ => {
            let x = a.as_f64().unwrap_or(0.0);
            let y = b.as_f64().unwrap_or(0.0);
            x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
        }
    }
}

fn values_equal_for_builtin(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(x), Value::String(y)) => x == y,
        _ => match (a.as_f64(), b.as_f64()) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        },
    }
}

pub(crate) fn format_datetime(seconds: i64, date_only: bool, time_only: bool) -> String {
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = day_seconds / 3600;
    let minute = (day_seconds % 3600) / 60;
    let second = day_seconds % 60;
    let date = format!("{year:04}.{month:02}.{day:02}");
    let time = format!("{hour:02}:{minute:02}:{second:02}");
    match (date_only, time_only) {
        (true, false) => date,
        (false, true) => time,
        _ => format!("{date} {time}"),
    }
}

pub(crate) fn parse_datetime(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let numbers: Vec<i64> = text
        .split(|ch: char| !ch.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<i64>().ok())
        .collect();
    let _ = bytes;
    let year = numbers.first().copied().unwrap_or(1970);
    let month = numbers.get(1).copied().unwrap_or(1);
    let day = numbers.get(2).copied().unwrap_or(1);
    let hour = numbers.get(3).copied().unwrap_or(0);
    let minute = numbers.get(4).copied().unwrap_or(0);
    let second = numbers.get(5).copied().unwrap_or(0);
    days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second
}

fn time_struct_values(seconds: i64) -> Vec<Value> {
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let base_days = days_from_civil(year, 1, 1);
    let day_of_year = days - base_days + 1;
    let day_of_week = (days + 4).rem_euclid(7);
    vec![
        Value::Int(year),
        Value::Int(month),
        Value::Int(day),
        Value::Int(day_seconds / 3600),
        Value::Int((day_seconds % 3600) / 60),
        Value::Int(day_seconds % 60),
        Value::Int(day_of_week),
        Value::Int(day_of_year),
    ]
}

fn datetime_part(seconds: i64, part: usize) -> i64 {
    time_struct_values(seconds)
        .get(part)
        .and_then(Value::as_i64)
        .unwrap_or(0)
}

pub(crate) fn format_mql(format: &str, args: &[Value], span: Span) -> Result<String, Diagnostic> {
    let mut out = String::new();
    let chars: Vec<char> = format.chars().collect();
    let mut index = 0usize;
    let mut arg_index = 0usize;
    while let Some(ch) = chars.get(index).copied() {
        index += 1;
        if ch != '%' {
            out.push(ch);
            continue;
        }
        let Some(spec_start) = chars.get(index).copied() else {
            break;
        };
        if spec_start == '%' {
            out.push('%');
            index += 1;
            continue;
        }
        let mut left = false;
        let mut zero = false;
        loop {
            match chars.get(index).copied() {
                Some('-') => {
                    left = true;
                    index += 1;
                }
                Some('0') => {
                    zero = true;
                    index += 1;
                }
                Some('+') | Some(' ') | Some('#') => {
                    index += 1;
                }
                _ => break,
            }
        }
        let mut width = String::new();
        while chars.get(index).is_some_and(char::is_ascii_digit) {
            if let Some(ch) = chars.get(index).copied() {
                width.push(ch);
            }
            index += 1;
        }
        let mut precision: Option<usize> = None;
        if chars.get(index) == Some(&'.') {
            index += 1;
            let mut digits = String::new();
            while chars.get(index).is_some_and(char::is_ascii_digit) {
                if let Some(ch) = chars.get(index).copied() {
                    digits.push(ch);
                }
                index += 1;
            }
            precision = digits.parse::<usize>().ok();
        }
        let Some(kind) = chars.get(index).copied() else {
            break;
        };
        index += 1;
        let value = args.get(arg_index);
        let text = match kind {
            'd' | 'i' => {
                let number = value.and_then(Value::as_i64).unwrap_or(0);
                number.to_string()
            }
            'u' => {
                let number = value.and_then(Value::as_i64).unwrap_or(0) as u64;
                number.to_string()
            }
            'x' | 'X' => {
                let number = value.and_then(Value::as_i64).unwrap_or(0) as u64;
                if kind == 'x' {
                    format!("{number:x}")
                } else {
                    format!("{number:X}")
                }
            }
            'f' | 'g' | 'e' | 'E' => {
                let number = value.and_then(Value::as_f64).unwrap_or(0.0);
                let digits = precision.unwrap_or(6);
                match kind {
                    'f' => format!("{number:.digits$}"),
                    'e' => format!("{number:.digits$e}"),
                    'E' => format!("{number:.digits$E}"),
                    _ => format!("{number}"),
                }
            }
            's' => value
                .map(|value| match value {
                    Value::String(text) => text.clone(),
                    other => other.to_string_for_format(),
                })
                .unwrap_or_default(),
            'c' => value
                .and_then(Value::as_i64)
                .and_then(|code| char::from_u32((code as u32) & 0xFFFF))
                .map_or_else(String::new, |ch| ch.to_string()),
            other => {
                out.push('%');
                out.push(other);
                continue;
            }
        };
        arg_index += 1;
        let width_value = width.parse::<usize>().unwrap_or(0);
        if width_value > text.len() {
            let pad = width_value - text.len();
            let fill = if zero && !left { '0' } else { ' ' };
            let padding: String = std::iter::repeat_n(fill, pad.min(10_000)).collect();
            if left {
                out.push_str(&text);
                out.push_str(&padding);
            } else {
                out.push_str(&padding);
                out.push_str(&text);
            }
        } else {
            out.push_str(&text);
        }
        let _ = span;
    }
    Ok(out)
}

impl Value {
    fn to_string_for_format(&self) -> String {
        match self {
            Self::String(text) => text.clone(),
            Self::Bool(flag) => flag.to_string(),
            Self::Int(value) => value.to_string(),
            Self::Uint(value) => value.to_string(),
            Self::Float(value) => format_double_default(*value),
            Self::Color(value) => value.to_string(),
            Self::Datetime(value) => value.to_string(),
            Self::Null | Self::Void => String::new(),
            other => other.type_name().to_owned(),
        }
    }
}

impl Interpreter<'_> {
    pub(crate) fn string_method(
        &mut self,
        method: StringMethodId,
        text: &str,
        values: &[Value],
        span: Span,
    ) -> Result<Value, Diagnostic> {
        use StringMethodId::*;
        let int_at = |index: usize, default: i64| -> i64 {
            values.get(index).and_then(Value::as_i64).unwrap_or(default)
        };
        let result =
            match method {
                Len => Value::Int(text.chars().count() as i64),
                Substr => {
                    let start = int_at(0, 0).max(0) as usize;
                    let length = int_at(1, -1);
                    let chars: Vec<char> = text.chars().collect();
                    if start >= chars.len() {
                        Value::String(String::new())
                    } else {
                        let end = if length < 0 {
                            chars.len()
                        } else {
                            start.saturating_add(length as usize).min(chars.len())
                        };
                        Value::String(chars.get(start..end).unwrap_or(&[]).iter().collect())
                    }
                }
                Find => {
                    let needle = values
                        .first()
                        .map(|value| match value {
                            Value::String(text) => text.clone(),
                            other => other.to_string_for_format(),
                        })
                        .unwrap_or_default();
                    let start = int_at(1, 0).max(0) as usize;
                    let chars: Vec<char> = text.chars().collect();
                    let needle_chars: Vec<char> = needle.chars().collect();
                    let found = if needle_chars.is_empty() {
                        Some(start.min(chars.len()))
                    } else if start < chars.len() && needle_chars.len() <= chars.len() {
                        (start..=chars.len().saturating_sub(needle_chars.len())).find(|index| {
                            chars
                                .get(*index..index.saturating_add(needle_chars.len()))
                                .is_some_and(|slice| slice == needle_chars.as_slice())
                        })
                    } else {
                        None
                    };
                    Value::Int(found.map_or(-1, |index| index as i64))
                }
                Replace => {
                    let find = values
                        .first()
                        .and_then(|value| value.as_text())
                        .unwrap_or("")
                        .to_owned();
                    let replacement = values
                        .get(1)
                        .and_then(|value| value.as_text())
                        .unwrap_or("")
                        .to_owned();
                    Value::String(if find.is_empty() {
                        text.to_owned()
                    } else {
                        text.replace(&find, &replacement)
                    })
                }
                Split => Value::Int(values.first().and_then(Value::as_text).map_or(
                    0,
                    |separator| {
                        if separator.is_empty() {
                            text.chars().count() as i64
                        } else {
                            text.split(separator).count() as i64
                        }
                    },
                )),
                ToLower => Value::String(text.to_lowercase()),
                ToUpper => Value::String(text.to_uppercase()),
                Trim => Value::String(text.trim().to_owned()),
                TrimLeft => Value::String(text.trim_start().to_owned()),
                TrimRight => Value::String(text.trim_end().to_owned()),
                Double => Value::Float(parse_number_prefix(text).unwrap_or(0.0)),
                Integer => Value::Int(
                    parse_i128_prefix(text)
                        .and_then(|value| i64::try_from(value).ok())
                        .unwrap_or(0),
                ),
                Time => Value::Datetime(parse_datetime(text)),
            };
        let _ = span;
        Ok(result)
    }
}
