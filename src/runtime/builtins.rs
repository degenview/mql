//! Built-in functions implemented by the stage 3 runtime.

use super::interpreter::{CallArg, Interpreter, RuntimeOutput, runtime_error};
use super::value::*;
use crate::diagnostic::{Code, Diagnostic};
use crate::lower::{BuiltinId, StringMethodId};
use crate::runtime::value::patch_exponent;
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
        | BuiltinId::StringInit
        | BuiltinId::StringTrimLeft
        | BuiltinId::StringTrimRight
        | BuiltinId::StringToLower
        | BuiltinId::StringToUpper => &[0],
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

fn set_array_value(target: &mut Value, elements: Vec<Value>) {
    let (dynamic, default_element) = match target {
        Value::Array(array) => (array.dynamic, (*array.default_element).clone()),
        _ => (true, Value::String(String::new())),
    };
    *target = Value::Array(ArrayValue {
        elements,
        as_series: false,
        dynamic,
        default_element: Box::new(default_element),
    });
}

fn set_text(target: &mut Value, text: String) {
    *target = Value::String(text);
}

fn color_component(text: &str) -> i64 {
    let trimmed = text.trim_start();
    let bytes = trimmed.as_bytes();
    let mut index = 0usize;
    let mut negative = false;
    if let Some(first) = bytes.first() {
        if *first == b'+' {
            index = 1;
        } else if *first == b'-' {
            negative = true;
            index = 1;
        }
    }
    let rest = trimmed.get(index..).unwrap_or("");
    let lower = rest.to_ascii_lowercase();
    if lower.starts_with("0x") {
        let mut value: u64 = 0;
        let mut digits = 0usize;
        for ch in rest.get(2..).unwrap_or("").chars() {
            let Some(digit) = ch.to_digit(16) else { break };
            value = value.saturating_mul(16).saturating_add(u64::from(digit));
            digits += 1;
        }
        if digits == 0 {
            return 0;
        }
        return if negative {
            -(value as i64)
        } else {
            value as i64
        };
    }
    let mut value: u64 = 0;
    let mut digits = 0usize;
    for ch in rest.chars() {
        let Some(digit) = ch.to_digit(10) else { break };
        value = value.saturating_mul(10).saturating_add(u64::from(digit));
        digits += 1;
    }
    if digits == 0 {
        return 0;
    }
    if negative {
        -(value as i64)
    } else {
        value as i64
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
        MathSqrt => {
            let value = number(args, 0, span)?;
            Ok(Value::Float(if value < 0.0 {
                -f64::NAN
            } else {
                value.sqrt()
            }))
        }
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
                set_array_value(value_mut(args, 2, span)?, parts);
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
        StringTrimLeft => {
            let text = string(args, 0, span)?;
            let trimmed = text.trim_start();
            let removed = text.chars().count().saturating_sub(trimmed.chars().count()) as i64;
            set_text(value_mut(args, 0, span)?, trimmed.to_owned());
            Ok(Value::Int(removed))
        }
        StringTrimRight => {
            let text = string(args, 0, span)?;
            let trimmed = text.trim_end();
            let removed = text.chars().count().saturating_sub(trimmed.chars().count()) as i64;
            set_text(value_mut(args, 0, span)?, trimmed.to_owned());
            Ok(Value::Int(removed))
        }
        StringToLower => {
            let text = string(args, 0, span)?;
            set_text(value_mut(args, 0, span)?, text.to_lowercase());
            Ok(Value::Bool(true))
        }
        StringToUpper => {
            let text = string(args, 0, span)?;
            set_text(value_mut(args, 0, span)?, text.to_uppercase());
            Ok(Value::Bool(true))
        }
        StringGetCharacter => {
            let text = string(args, 0, span)?;
            let index = integer(args, 1, span)?.max(0) as usize;
            let code = text.chars().nth(index).map_or(0, |ch| ch as u32);
            Ok(Value::Int(i64::from(code as u16)))
        }
        StringSetCharacter => {
            let text = string(args, 0, span)?;
            let index = integer(args, 1, span)?.max(0) as usize;
            let code = integer(args, 2, span)?.max(0) as u32;
            let mut chars: Vec<char> = text.chars().collect();
            if index < chars.len() {
                if let Some(slot) = chars.get_mut(index) {
                    *slot = char::from_u32(code).unwrap_or('\u{FFFD}');
                }
                let updated: String = chars.into_iter().collect();
                set_text(value_mut(args, 0, span)?, updated);
                Ok(Value::Int(1))
            } else {
                Ok(Value::Int(0))
            }
        }
        // MQL's StringBufferLen reports allocator capacity, which is not reproducible in this
        // engine; return 0 for literal-like strings and byte length is documented as an approximation.
        StringBufferLen => Ok(Value::Int(string(args, 0, span)?.len() as i64)),
        StringFill => {
            let text = string(args, 0, span)?;
            let ch = char::from_u32(integer(args, 1, span)?.max(0) as u32).unwrap_or('\u{FFFD}');
            let count = text.chars().count();
            let filled: String = std::iter::repeat_n(ch, count.min(10_000_000)).collect();
            set_text(value_mut(args, 0, span)?, filled);
            Ok(Value::Bool(true))
        }
        StringReserve => Ok(Value::Bool(true)),
        StringInit => {
            let count = integer(args, 1, span)?.max(0) as usize;
            let ch = if args.len() > 2 {
                char::from_u32(integer(args, 2, span)?.max(0) as u32).unwrap_or('\u{FFFD}')
            } else {
                '\0'
            };
            let text: String = std::iter::repeat_n(ch, count.min(10_000_000)).collect();
            set_text(value_mut(args, 0, span)?, text);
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
            Ok(Value::Int(
                match compare_mql_strings(&a, &b, case_sensitive) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
            ))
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
            parse_i64_prefix_saturating(&string(args, 0, span)?).unwrap_or(0),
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
                set_array_value(value_mut(args, 1, span)?, chars);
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
            let named = args.len() > 1 && value_at(args, 1, span)?.truthy();
            Ok(Value::String(crate::colors::color_to_string(color, named)))
        }
        StringToColor => {
            let text = string(args, 0, span)?;
            if let Some(named) = crate::colors::color_from_name(&text) {
                return Ok(Value::Color(named));
            }
            let mut components = [0i64; 3];
            for (index, part) in text.split(',').take(3).enumerate() {
                let parsed = color_component(part);
                // The measured MT5 parser treats a negative first component by magnitude while
                // later negative components wrap through a byte conversion.
                let component = if parsed < 0 {
                    if index == 0 {
                        parsed.saturating_neg()
                    } else {
                        parsed & 0xFF
                    }
                } else {
                    parsed
                };
                if let Some(slot) = components.get_mut(index) {
                    *slot = component;
                }
            }
            let r = components.first().copied().unwrap_or(0) as u32;
            let g = components.get(1).copied().unwrap_or(0) as u32;
            let b = components.get(2).copied().unwrap_or(0) as u32;
            Ok(Value::Color(crate::colors::rgb(r, g, b)))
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
            let flags = optional_integer(args, 1, 3, span)?;
            Ok(Value::String(format_datetime(time, flags)))
        }
        StringToTime => {
            let text = string(args, 0, span)?;
            let now = interp.host_now_ms().div_euclid(1000);
            Ok(Value::Datetime(parse_datetime(&text, now)))
        }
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
            if !array.dynamic {
                interp.set_last_error(4007);
                return Ok(Value::Int(-1));
            }
            if !(0..=10_000_000).contains(&new_size) {
                interp.set_last_error(4011);
                return Ok(Value::Int(-1));
            }
            let target = new_size as usize;
            if target > array.elements.len() {
                let fill = (*array.default_element).clone();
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
            let array = array_mut(args, 0, span)?;
            if !array.dynamic {
                return Ok(Value::Bool(false));
            }
            array.as_series = flag;
            Ok(Value::Bool(true))
        }
        ArrayIsSeries => Ok(Value::Bool(array_ref(args, 0, span)?.as_series)),
        ArrayIsDynamic => Ok(Value::Bool(array_ref(args, 0, span)?.dynamic)),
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
            let requested = optional_integer(args, 4, -1, span)?;
            let available = source.len().saturating_sub(src_start);
            let wanted = if requested < 0 {
                available
            } else {
                (requested as usize).min(available)
            };
            let array = array_mut(args, 0, span)?;
            let destination_room = if array.dynamic {
                usize::MAX
            } else {
                array.elements.len().saturating_sub(dst_start)
            };
            let count = wanted.min(destination_room);
            let needed = dst_start.saturating_add(count);
            if array.dynamic && array.elements.len() < needed {
                let fill = (*array.default_element).clone();
                array.elements.resize(needed, fill);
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
            let len = array.elements.len();
            if len == 0 {
                return Ok(Value::Int(-1));
            }
            let mut low: usize = 0;
            let mut high: isize = len as isize - 1;
            let mut best: Option<usize> = None;
            let mut last_mid = 0usize;
            while (low as isize) <= high {
                let mid = low + ((high as usize - low) / 2);
                last_mid = mid;
                let Some(element) = array.elements.get(mid) else {
                    break;
                };
                match compare_sort(element, needle) {
                    std::cmp::Ordering::Equal => {
                        best = Some(mid);
                        if mid == 0 {
                            high = -1;
                        } else {
                            high = mid as isize - 1;
                        }
                    }
                    std::cmp::Ordering::Less => {
                        low = mid + 1;
                    }
                    std::cmp::Ordering::Greater => {
                        high = mid as isize - 1;
                    }
                }
            }
            Ok(Value::Int(best.unwrap_or(last_mid) as i64))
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
            if array.dynamic {
                array.elements.clear();
            }
            Ok(Value::Void)
        }

        // ------------------------------------------------------------------ date and time
        TimeCurrent | TimeLocal | TimeGMT | TimeTradeServer => {
            Ok(Value::Datetime(interp.host_now_ms().div_euclid(1000)))
        }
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

pub(crate) fn format_datetime(seconds: i64, flags: i64) -> String {
    if flags == 0 {
        return seconds.to_string();
    }
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = day_seconds / 3600;
    let minute = (day_seconds % 3600) / 60;
    let second = day_seconds % 60;
    let date = format!("{year:04}.{month:02}.{day:02}");
    let time = if flags & 4 != 0 {
        format!("{hour:02}:{minute:02}:{second:02}")
    } else {
        format!("{hour:02}:{minute:02}")
    };
    let show_date = flags & 1 != 0;
    let show_time = flags & 6 != 0;
    match (show_date, show_time) {
        (true, true) => format!("{date} {time}"),
        (true, false) => date,
        (false, true) => time,
        (false, false) => seconds.to_string(),
    }
}

fn parse_number_groups(text: &str) -> Vec<i64> {
    let mut groups = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            current.push(ch);
        } else if !current.is_empty() {
            if let Ok(value) = current.parse::<i64>() {
                groups.push(value);
            }
            current.clear();
        }
    }
    if !current.is_empty()
        && let Ok(value) = current.parse::<i64>()
    {
        groups.push(value);
    }
    groups
}

fn parse_date_token(token: &str, fallback: (i64, i64, i64)) -> (i64, i64, i64) {
    if token.chars().all(|ch| ch.is_ascii_digit())
        && token.len() == 8
        && let (Some(y), Some(m), Some(d)) = (
            token.get(0..4).and_then(|part| part.parse::<i64>().ok()),
            token.get(4..6).and_then(|part| part.parse::<i64>().ok()),
            token.get(6..8).and_then(|part| part.parse::<i64>().ok()),
        )
    {
        return (y, m, d);
    }
    let numbers = parse_number_groups(token);
    match numbers.as_slice() {
        [a, b, c, ..] => {
            if *a > 31 && *c >= 100 {
                (*a, *b, *c)
            } else if *c >= 100 && *a <= 31 && *b <= 31 {
                (*c, *b, *a)
            } else {
                (*a, *b, *c)
            }
        }
        [a, b] => {
            if *a >= 100 {
                (*a, *b, 1)
            } else {
                (fallback.0, *a, *b)
            }
        }
        [a] => (*a, fallback.1, fallback.2),
        _ => fallback,
    }
}

fn parse_time_token(token: &str) -> (i64, i64, i64) {
    if !token.contains(':') && token.chars().all(|ch| ch.is_ascii_digit()) {
        return match token.len() {
            1 | 2 => (token.parse::<i64>().unwrap_or(0), 0, 0),
            3 => (
                token
                    .get(0..1)
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(0),
                token
                    .get(1..3)
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(0),
                0,
            ),
            4 => (
                token
                    .get(0..2)
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(0),
                token
                    .get(2..4)
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(0),
                0,
            ),
            6 => (
                token
                    .get(0..2)
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(0),
                token
                    .get(2..4)
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(0),
                token
                    .get(4..6)
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(0),
            ),
            _ => (0, 0, 0),
        };
    }
    let groups = parse_number_groups(token);
    (
        groups.first().copied().unwrap_or(0),
        groups.get(1).copied().unwrap_or(0),
        groups.get(2).copied().unwrap_or(0),
    )
}

/// Parses the common MQL string forms (`YYYY.MM.DD`, `YYYY/MM/DD`, `YYYY-MM-DD`, compact
/// `YYYYMMDD`, optional ` HH[:MM[:SS]]`) into a UTC epoch. The date defaults to `YYMMDD` from
/// the host clock for time-only input, and non-empty unparseable input falls back to today's
/// midnight, as measured. Empty input is 0.
pub(crate) fn parse_datetime(text: &str, now_secs: i64) -> i64 {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0;
    }
    let (current_year, current_month, current_day) = civil_from_days(now_secs.div_euclid(86_400));
    let fallback = (current_year, current_month, current_day);
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    let mut date_token: Option<&str> = None;
    let mut time_token: Option<&str> = None;
    if parts.len() == 1 {
        let token = parts.first().copied().unwrap_or("");
        if token.contains(':') {
            time_token = Some(token);
        } else if token.chars().all(|ch| ch.is_ascii_digit()) {
            match token.len() {
                8 => date_token = Some(token),
                14 => {
                    if let (Some(date), Some(time)) = (token.get(0..8), token.get(8..14)) {
                        date_token = Some(date);
                        time_token = Some(time);
                    }
                }
                4 | 6 => time_token = Some(token),
                _ => date_token = Some(token),
            }
        } else if token.chars().any(|ch| ch.is_ascii_digit()) {
            date_token = Some(token);
        }
    } else {
        for part in &parts {
            if part.contains(':') {
                if time_token.is_none() {
                    time_token = Some(part);
                }
            } else if part.chars().all(|ch| ch.is_ascii_digit()) {
                let compact_date = part.len() == 8 || part.len() == 14;
                if compact_date && date_token.is_none() {
                    date_token = Some(part);
                } else if time_token.is_none() {
                    time_token = Some(part);
                } else if date_token.is_none() {
                    date_token = Some(part);
                }
            } else if part.chars().any(|ch| ch.is_ascii_digit()) && date_token.is_none() {
                date_token = Some(part);
            }
        }
    }
    let (year, month, day) = match date_token {
        Some(token) => parse_date_token(token, fallback),
        None => fallback,
    };
    let month_zero = month - 1;
    let year_extra = month_zero.div_euclid(12);
    let normalized_month = month_zero.rem_euclid(12) + 1;
    let normalized_year = year + year_extra;
    let days = days_from_civil(normalized_year, normalized_month, 1) + (day - 1);
    let (hour, minute, second) = time_token.map(parse_time_token).unwrap_or((0, 0, 0));
    days * 86_400 + hour * 3600 + minute * 60 + second
}

/// Compares strings with the ordering measured from MT5: case-sensitive order ranks lowercase
/// characters before uppercase ones, case-insensitive order lowercases both sides first.
fn compare_mql_strings(a: &str, b: &str, case_sensitive: bool) -> std::cmp::Ordering {
    let lower_a = a.to_lowercase();
    let lower_b = b.to_lowercase();
    let primary = lower_a.cmp(&lower_b);
    if !case_sensitive || primary != std::cmp::Ordering::Equal {
        return primary;
    }
    // Case-insensitively equal: MT5 ranks lowercase before uppercase at the first case
    // difference (measured: "Abc" > "abc", "AB" > "ab", "aB" < "Ab").
    let mut left = a.chars();
    let mut right = b.chars();
    loop {
        match (left.next(), right.next()) {
            (Some(x), Some(y)) => {
                if x != y {
                    let rank = |ch: char| -> (u32, u32) {
                        let high = u32::from(ch.is_uppercase());
                        (high, u32::from(ch))
                    };
                    let ordering = rank(x).cmp(&rank(y));
                    if ordering != std::cmp::Ordering::Equal {
                        return ordering;
                    }
                }
            }
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
        }
    }
}

fn pad_formatted(prefix: &str, body: &str, width: usize, left: bool, zero: bool) -> String {
    let len = prefix.chars().count() + body.chars().count();
    if len >= width {
        return format!("{prefix}{body}");
    }
    let pad = width - len;
    if left {
        format!("{prefix}{body}{}", " ".repeat(pad))
    } else if zero {
        format!("{prefix}{}{body}", "0".repeat(pad))
    } else {
        format!("{}{prefix}{body}", " ".repeat(pad))
    }
}

fn special_float_text(negative: bool, nan: bool, uppercase: bool) -> String {
    let word = if nan {
        if uppercase { "NAN" } else { "nan" }
    } else if uppercase {
        "INF"
    } else {
        "inf"
    };
    if negative {
        format!("-{word}")
    } else {
        word.to_owned()
    }
}

fn format_general_float(value: f64, precision: usize, uppercase: bool) -> String {
    if value.is_nan() || value.is_infinite() {
        return special_float_text(value.is_sign_negative(), value.is_nan(), uppercase);
    }
    let negative = value.is_sign_negative();
    let magnitude = value.abs();
    let precision = if precision == 0 { 1 } else { precision };
    if magnitude == 0.0 {
        return if negative { "-0" } else { "0" }.to_owned();
    }
    let scientific = format!("{:.*e}", precision.saturating_sub(1), magnitude);
    let Some((mantissa, exponent_text)) = scientific.split_once('e') else {
        return scientific;
    };
    let digits: String = mantissa.chars().filter(|ch| *ch != '.').collect();
    let exponent = exponent_text.parse::<i32>().unwrap_or(0);
    let body = if exponent < -4 || exponent >= precision as i32 {
        let trimmed = digits.trim_end_matches('0');
        let mut chars = trimmed.chars();
        let first = chars.next().unwrap_or('0');
        let rest: String = chars.collect();
        let mantissa_out = if rest.is_empty() {
            first.to_string()
        } else {
            format!("{first}.{rest}")
        };
        let suffix = format_exponent_pair(exponent);
        if uppercase {
            format!("{mantissa_out}E{suffix}")
        } else {
            format!("{mantissa_out}e{suffix}")
        }
    } else {
        let decimal_position = exponent + 1;
        let raw = if decimal_position <= 0 {
            format!(
                "0.{}{}",
                "0".repeat(decimal_position.unsigned_abs() as usize),
                digits
            )
        } else if decimal_position as usize >= digits.chars().count() {
            let zeros = decimal_position as usize - digits.chars().count();
            format!("{digits}{}", "0".repeat(zeros))
        } else {
            let split = decimal_position as usize;
            let left: String = digits.chars().take(split).collect();
            let right: String = digits.chars().skip(split).collect();
            format!("{left}.{right}")
        };
        if let Some((whole, fraction)) = raw.split_once('.') {
            let fraction = fraction.trim_end_matches('0');
            if fraction.is_empty() {
                whole.to_owned()
            } else {
                format!("{whole}.{fraction}")
            }
        } else {
            raw
        }
    };
    if negative { format!("-{body}") } else { body }
}

fn format_exponent_pair(exponent: i32) -> String {
    let sign = if exponent < 0 { '-' } else { '+' };
    let digits = exponent.unsigned_abs().to_string();
    if digits.len() < 2 {
        format!("{sign}0{digits}")
    } else {
        format!("{sign}{digits}")
    }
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
        let mut plus = false;
        let mut space = false;
        let mut alternate = false;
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
                Some('+') => {
                    plus = true;
                    index += 1;
                }
                Some(' ') => {
                    space = true;
                    index += 1;
                }
                Some('#') => {
                    alternate = true;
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
            precision = Some(digits.parse::<usize>().unwrap_or(0));
        }
        let Some(kind) = chars.get(index).copied() else {
            break;
        };
        index += 1;
        let value = args.get(arg_index);
        let width_value = width.parse::<usize>().unwrap_or(0);
        let mut used_arg = true;
        let rendered = match kind {
            'd' | 'i' => {
                let number = value.and_then(Value::as_i64).unwrap_or(0);
                let negative = number < 0;
                let magnitude = number.unsigned_abs().to_string();
                let digits = match precision {
                    Some(p) if magnitude.len() < p => {
                        format!("{}{magnitude}", "0".repeat(p - magnitude.len()))
                    }
                    _ => magnitude,
                };
                let sign = if negative {
                    "-"
                } else if plus {
                    "+"
                } else if space {
                    " "
                } else {
                    ""
                };
                pad_formatted(sign, &digits, width_value, left, zero && !left)
            }
            'u' | 'x' | 'X' | 'o' => {
                let number = value.and_then(Value::as_i64).unwrap_or(0) as u32;
                let raw = match kind {
                    'u' => number.to_string(),
                    'o' => format!("{number:o}"),
                    'x' => format!("{number:x}"),
                    'X' => format!("{number:X}"),
                    _ => String::new(),
                };
                let digits = match precision {
                    Some(p) if raw.len() < p => format!("{}{raw}", "0".repeat(p - raw.len())),
                    _ => raw,
                };
                let prefix = if alternate {
                    match kind {
                        'x' if number != 0 => "0x",
                        'X' if number != 0 => "0X",
                        'o' if !digits.starts_with('0') => "0",
                        _ => "",
                    }
                } else {
                    ""
                };
                pad_formatted(prefix, &digits, width_value, left, zero && !left)
            }
            'c' => {
                let code = value.and_then(Value::as_i64).unwrap_or(0);
                let text = char::from_u32((code as u32) & 0xFFFF)
                    .map_or_else(String::new, |ch| ch.to_string());
                pad_formatted("", &text, width_value, left, false)
            }
            's' => {
                let mut text = value
                    .map(|value| match value {
                        Value::String(text) => text.clone(),
                        other => other.to_string_for_format(),
                    })
                    .unwrap_or_default();
                if let Some(p) = precision {
                    text = text.chars().take(p).collect();
                }
                pad_formatted("", &text, width_value, left, false)
            }
            'f' | 'F' | 'e' | 'E' | 'g' | 'G' => {
                let number = value.and_then(Value::as_f64).unwrap_or(0.0);
                let uppercase = matches!(kind, 'F' | 'E' | 'G');
                let negative = number.is_sign_negative() && !number.is_nan();
                let magnitude = number.abs();
                let body = if number.is_nan() || number.is_infinite() {
                    special_float_text(negative, number.is_nan(), uppercase)
                } else {
                    match kind {
                        'f' | 'F' => {
                            let p = precision.unwrap_or(6);
                            let mut text = format!("{magnitude:.p$}");
                            if alternate && p == 0 {
                                text.push('.');
                            }
                            text
                        }
                        'e' | 'E' => {
                            let p = precision.unwrap_or(6);
                            let raw = format!("{magnitude:.p$e}");
                            let patched = patch_exponent(&raw);
                            if uppercase {
                                patched.replace('e', "E")
                            } else {
                                patched
                            }
                        }
                        _ => format_general_float(magnitude, precision.unwrap_or(6), uppercase),
                    }
                };
                let sign = if number.is_nan() || number.is_infinite() {
                    ""
                } else if negative {
                    "-"
                } else if plus {
                    "+"
                } else if space {
                    " "
                } else {
                    ""
                };
                pad_formatted(sign, &body, width_value, left, zero && !left)
            }
            other => {
                out.push('%');
                out.push(other);
                used_arg = false;
                String::new()
            }
        };
        if used_arg {
            arg_index += 1;
        }
        out.push_str(&rendered);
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
            Self::Color(value) => crate::colors::color_to_string(*value, true),
            Self::Datetime(value) => value.to_string(),
            Self::Null | Self::Void => String::new(),
            other => other.type_name().to_owned(),
        }
    }
}

pub(crate) fn string_method_ref_args(method: StringMethodId) -> &'static [usize] {
    match method {
        StringMethodId::Split => &[1],
        _ => &[],
    }
}

pub(crate) fn string_method_mutates_receiver(method: StringMethodId) -> bool {
    matches!(
        method,
        StringMethodId::Replace
            | StringMethodId::TrimLeft
            | StringMethodId::TrimRight
            | StringMethodId::Init
            | StringMethodId::Fill
    )
}

pub(crate) fn string_method(
    interp: &mut Interpreter<'_>,
    method: StringMethodId,
    text: &mut String,
    args: &mut [CallArg],
    _span: Span,
) -> Result<Value, Diagnostic> {
    use StringMethodId::*;
    let _ = interp;
    let int_at = |args: &[CallArg], index: usize, default: i64| -> i64 {
        args.get(index)
            .and_then(|arg| arg.value.as_i64())
            .unwrap_or(default)
    };
    Ok(match method {
        Length => Value::Uint(text.chars().count() as u64),
        Substr => {
            let start = int_at(args, 0, 0);
            let length = int_at(args, 1, -1);
            let chars: Vec<char> = text.chars().collect();
            if start < 0 || start as usize >= chars.len() {
                Value::String(String::new())
            } else {
                let start_index = start as usize;
                let end = if length < 0 {
                    chars.len()
                } else {
                    start_index.saturating_add(length as usize).min(chars.len())
                };
                Value::String(chars.get(start_index..end).unwrap_or(&[]).iter().collect())
            }
        }
        Find => {
            let needle = args
                .first()
                .map(|arg| match &arg.value {
                    Value::String(text) => text.clone(),
                    other => other.as_text().unwrap_or("").to_owned(),
                })
                .unwrap_or_default();
            let start = int_at(args, 1, 0).max(0) as usize;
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
            let find = args
                .first()
                .map(|arg| match &arg.value {
                    Value::String(text) => text.clone(),
                    other => other.as_text().unwrap_or("").to_owned(),
                })
                .unwrap_or_default();
            let replacement = args
                .get(1)
                .map(|arg| match &arg.value {
                    Value::String(text) => text.clone(),
                    other => other.as_text().unwrap_or("").to_owned(),
                })
                .unwrap_or_default();
            if find.is_empty() {
                Value::Int(0)
            } else {
                let count = text.matches(&find).count() as i64;
                *text = text.replace(&find, &replacement);
                Value::Int(count)
            }
        }
        Split => {
            let separator_value = args.first().map(|arg| &arg.value);
            let separator = separator_value.map(separator_text).unwrap_or_default();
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
            if let Some(target) = args.get_mut(1) {
                set_array_value(&mut target.value, parts);
            }
            Value::Int(count)
        }
        TrimLeft => {
            let trimmed = text.trim_start();
            let removed = text.chars().count().saturating_sub(trimmed.chars().count()) as u64;
            *text = trimmed.to_owned();
            Value::Uint(removed)
        }
        TrimRight => {
            let trimmed = text.trim_end();
            let removed = text.chars().count().saturating_sub(trimmed.chars().count()) as u64;
            *text = trimmed.to_owned();
            Value::Uint(removed)
        }
        Init => {
            let count = int_at(args, 0, 0).max(0) as usize;
            let code = int_at(args, 1, 0).max(0) as u32;
            let ch = char::from_u32(code).unwrap_or('\u{FFFD}');
            *text = std::iter::repeat_n(ch, count.min(10_000_000)).collect();
            Value::Bool(true)
        }
        Fill => {
            let code = int_at(args, 0, 0).max(0) as u32;
            let ch = char::from_u32(code).unwrap_or('\u{FFFD}');
            let count = text.chars().count();
            *text = std::iter::repeat_n(ch, count.min(10_000_000)).collect();
            Value::Bool(true)
        }
        Reserve => {
            let _size = int_at(args, 0, 0);
            Value::Bool(true)
        }
        Compare => {
            let other = args
                .first()
                .map(|arg| match &arg.value {
                    Value::String(text) => text.clone(),
                    value => value.as_text().unwrap_or("").to_owned(),
                })
                .unwrap_or_default();
            let case_sensitive = args.get(1).map(|arg| arg.value.truthy()).unwrap_or(true);
            Value::Int(match compare_mql_strings(text, &other, case_sensitive) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            })
        }
    })
}
