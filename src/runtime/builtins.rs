//! Built-in functions implemented by the stage 3 runtime.

use super::chart::{
    ChartIndicator, ChartObject, chart_default_double, chart_default_integer, chart_default_string,
    chart_double_property_valid, chart_double_property_writable, chart_double_set_error,
    chart_integer_property_valid, chart_integer_property_writable, chart_integer_set_error,
    chart_property_modifier_valid, chart_property_storage_modifier, chart_string_property_valid,
    chart_string_set_error, object_default_double, object_default_integer, object_default_string,
    object_level_count, object_point, object_point_capacity, object_property_applicable,
    object_property_modifier_applicable, object_property_name, object_property_supported,
    object_type_name, object_type_supported, object_type_valid,
};
use super::host::{Bar, Host};
use super::indicator::{
    AppliedPrice, BufferBinding, CustomInstanceState, HandleStatus, IndicatorHandle, IndicatorSpec,
    custom_instance_bytes, handle_buffers_bytes,
};
use super::interpreter::{CallArg, Interpreter, RuntimeOutput, runtime_error};
use super::value::*;
use crate::check::types::Type;
use crate::diagnostic::{Code, Diagnostic};
use crate::lower::{BuiltinId, StringMethodId};
use crate::runtime::value::patch_exponent;
use crate::span::Span;
use crate::{ParseOptions, parse};

macro_rules! indicator_period {
    ($interp:expr, $args:expr, $index:expr, $default:expr, $span:expr) => {{
        let value = optional_integer($args, $index, $default, $span)?;
        if value <= 0 {
            $interp.set_last_error(4002);
            return Ok(Value::Int(-1));
        }
        value as usize
    }};
}

pub(crate) fn ref_args(id: BuiltinId) -> &'static [usize] {
    match id {
        BuiltinId::ArrayResize
        | BuiltinId::ArraySetAsSeries
        | BuiltinId::ArrayInitialize
        | BuiltinId::ArrayFill
        | BuiltinId::ArraySort
        | BuiltinId::ArrayRemove
        | BuiltinId::ArrayReverse
        | BuiltinId::ArrayFree => &[0],
        BuiltinId::ArrayInsert | BuiltinId::ArraySwap => &[0, 1],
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
        BuiltinId::TimeCurrent
        | BuiltinId::TimeLocal
        | BuiltinId::TimeGMT
        | BuiltinId::TimeTradeServer => &[0],
        BuiltinId::ColorToPRGB => &[1, 2, 3],
        BuiltinId::SetIndexBuffer => &[1],
        BuiltinId::SymbolInfoTick => &[1],
        BuiltinId::IndicatorParameters => &[1, 2],
        BuiltinId::SeriesInfoInteger => &[3],
        BuiltinId::CopySeries => &[5, 6, 7, 8, 9, 10, 11, 12],
        BuiltinId::CopyRates
        | BuiltinId::CopyTime
        | BuiltinId::CopyOpen
        | BuiltinId::CopyHigh
        | BuiltinId::CopyLow
        | BuiltinId::CopyClose
        | BuiltinId::CopyTickVolume
        | BuiltinId::CopyRealVolume
        | BuiltinId::CopySpread
        | BuiltinId::CopyBuffer => &[4],
        BuiltinId::ChartTimePriceToXY => &[4, 5],
        BuiltinId::ChartXYToTimePrice => &[3, 4, 5],
        BuiltinId::TextGetSize => &[1, 2],
        _ => &[],
    }
}

fn same_lvalue(first: Option<&LValue>, second: Option<&LValue>) -> bool {
    match (first, second) {
        (Some(LValue::Slot(a)), Some(LValue::Slot(b)))
        | (Some(LValue::TempSlot(a)), Some(LValue::TempSlot(b))) => std::rc::Rc::ptr_eq(a, b),
        (Some(LValue::ObjectField(a, ai)), Some(LValue::ObjectField(b, bi))) => {
            ai == bi && std::rc::Rc::ptr_eq(a, b)
        }
        (Some(LValue::StructField(a, ai)), Some(LValue::StructField(b, bi)))
        | (Some(LValue::Index(a, ai)), Some(LValue::Index(b, bi))) => {
            ai == bi && same_lvalue(Some(a), Some(b))
        }
        _ => false,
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
        Value::StringUtf16(units) => Ok(units_to_lossy_string(units)),
        Value::Null | Value::Void => Ok(String::new()),
        other => Ok(other.text_lossy().unwrap_or_default()),
    }
}

fn string_units(args: &[CallArg], index: usize, span: Span) -> Result<Vec<u16>, Diagnostic> {
    let value = value_at(args, index, span)?;
    if let Some(units) = value_string_units(value) {
        return Ok(units);
    }
    match value {
        Value::Null | Value::Void => Ok(Vec::new()),
        other => Ok(other
            .text_lossy()
            .map_or_else(Vec::new, |text| encode_units(&text))),
    }
}

fn value_units(value: &Value) -> Vec<u16> {
    value_string_units(value).unwrap_or_else(|| {
        value
            .text_lossy()
            .map_or_else(Vec::new, |text| encode_units(&text))
    })
}

fn units_of_text(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn set_units(target: &mut Value, units: Vec<u16>) {
    *target = string_from_units(units);
}

fn utf16_substr(text: &[u16], start: i64, length: i64) -> Vec<u16> {
    let len = i64::try_from(text.len()).unwrap_or(i64::MAX);
    let start_index = if start < 0 {
        len.saturating_add(start)
    } else {
        start
    };
    if start_index < 0 || start_index >= len {
        return Vec::new();
    }
    let end = if length < 0 {
        len
    } else {
        start_index.saturating_add(length).min(len)
    };
    if end <= start_index {
        return Vec::new();
    }
    let range = usize::try_from(start_index).unwrap_or(0)..usize::try_from(end).unwrap_or(0);
    text.get(range).unwrap_or(&[]).to_vec()
}

fn utf16_find(text: &[u16], needle: &[u16], start: i64) -> i64 {
    if needle.is_empty() || start < 0 {
        return -1;
    }
    let Ok(start) = usize::try_from(start) else {
        return -1;
    };
    if start >= text.len() || needle.len() > text.len() {
        return -1;
    }
    for index in start..=text.len().saturating_sub(needle.len()) {
        if text
            .get(index..index.saturating_add(needle.len()))
            .is_some_and(|slice| slice == needle)
        {
            return i64::try_from(index).unwrap_or(i64::MAX);
        }
    }
    -1
}

fn utf16_replace(text: &mut Vec<u16>, find: &[u16], replacement: &[u16]) -> usize {
    if find.is_empty() {
        return 0;
    }
    let mut out = Vec::with_capacity(text.len());
    let mut index = 0usize;
    let mut count = 0usize;
    while index < text.len() {
        if index + find.len() <= text.len()
            && text
                .get(index..index + find.len())
                .is_some_and(|slice| slice == find)
        {
            out.extend_from_slice(replacement);
            index += find.len();
            count += 1;
        } else if let Some(unit) = text.get(index) {
            out.push(*unit);
            index += 1;
        } else {
            break;
        }
    }
    *text = out;
    count
}

fn utf16_count(text: &[u16], find: &[u16]) -> usize {
    if find.is_empty() {
        return 0;
    }
    let mut count = 0usize;
    let mut index = 0usize;
    while index + find.len() <= text.len() {
        if text
            .get(index..index + find.len())
            .is_some_and(|slice| slice == find)
        {
            count += 1;
            index += find.len();
        } else {
            index += 1;
        }
    }
    count
}

fn utf16_split(text: &[u16], separator: &[u16]) -> Vec<Vec<u16>> {
    if separator.is_empty() {
        return vec![text.to_vec()];
    }
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index + separator.len() <= text.len() {
        if text
            .get(index..index + separator.len())
            .is_some_and(|slice| slice == separator)
        {
            parts.push(text.get(start..index).unwrap_or(&[]).to_vec());
            index += separator.len();
            start = index;
        } else {
            index += 1;
        }
    }
    parts.push(text.get(start..).unwrap_or(&[]).to_vec());
    parts
}

fn trim_left_units(units: &[u16]) -> usize {
    units
        .iter()
        .take_while(|unit| matches!(**unit, 9 | 10 | 13 | 32))
        .count()
}

fn trim_right_units(units: &[u16]) -> usize {
    units
        .iter()
        .rev()
        .take_while(|unit| matches!(**unit, 9 | 10 | 13 | 32))
        .count()
}

fn simple_case_unit(unit: u16, upper: bool) -> u16 {
    if (0xD800..=0xDFFF).contains(&unit) {
        return unit;
    }
    let Some(ch) = char::from_u32(u32::from(unit)) else {
        return unit;
    };
    let mapped: Vec<char> = if upper {
        ch.to_uppercase().collect()
    } else {
        ch.to_lowercase().collect()
    };
    match mapped.as_slice() {
        [mapped] => u16::try_from(u32::from(*mapped)).unwrap_or(unit),
        _ => unit,
    }
}

fn decoded_scalars(units: &[u16]) -> Vec<u32> {
    let mut out = Vec::with_capacity(units.len());
    let mut index = 0usize;
    while index < units.len() {
        let unit = units.get(index).copied().unwrap_or(0);
        if (0xD800..=0xDBFF).contains(&unit)
            && let Some(low) = units.get(index + 1).copied()
            && (0xDC00..=0xDFFF).contains(&low)
        {
            let scalar = 0x10000 + (((u32::from(unit) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
            out.push(scalar);
            index += 2;
            continue;
        }
        out.push(u32::from(unit));
        index += 1;
    }
    out
}

fn scalar_simple_case(scalar: u32, upper: bool) -> u32 {
    if (0xD800..=0xDFFF).contains(&scalar) {
        return scalar;
    }
    let Some(ch) = char::from_u32(scalar) else {
        return scalar;
    };
    let mapped: Vec<char> = if upper {
        ch.to_uppercase().collect()
    } else {
        ch.to_lowercase().collect()
    };
    match mapped.as_slice() {
        [mapped] => u32::from(*mapped),
        _ => scalar,
    }
}

fn compare_mql_strings(a: &[u16], b: &[u16], case_sensitive: bool) -> std::cmp::Ordering {
    let left = decoded_scalars(a);
    let right = decoded_scalars(b);
    let left_folded: Vec<u32> = left
        .iter()
        .map(|value| scalar_simple_case(*value, false))
        .collect();
    let right_folded: Vec<u32> = right
        .iter()
        .map(|value| scalar_simple_case(*value, false))
        .collect();
    let primary = left_folded.cmp(&right_folded);
    if !case_sensitive || primary != std::cmp::Ordering::Equal {
        return primary;
    }
    for (x, y) in left.iter().zip(right.iter()) {
        if x != y {
            let rank = |scalar: u32| -> (u32, u32) {
                let upper = char::from_u32(scalar).is_some_and(|ch| ch.is_uppercase());
                (u32::from(upper), scalar)
            };
            return rank(*x).cmp(&rank(*y));
        }
    }
    left.len().cmp(&right.len())
}

fn cp1252_to_unit(byte: u8) -> u16 {
    match byte {
        0x80 => 0x20AC,
        0x82 => 0x201A,
        0x83 => 0x0192,
        0x84 => 0x201E,
        0x85 => 0x2026,
        0x86 => 0x2020,
        0x87 => 0x2021,
        0x88 => 0x02C6,
        0x89 => 0x2030,
        0x8A => 0x0160,
        0x8B => 0x2039,
        0x8C => 0x0152,
        0x8E => 0x017D,
        0x91 => 0x2018,
        0x92 => 0x2019,
        0x93 => 0x201C,
        0x94 => 0x201D,
        0x95 => 0x2022,
        0x96 => 0x2013,
        0x97 => 0x2014,
        0x98 => 0x02DC,
        0x99 => 0x2122,
        0x9A => 0x0161,
        0x9B => 0x203A,
        0x9C => 0x0153,
        0x9E => 0x017E,
        0x9F => 0x0178,
        other => u16::from(other),
    }
}

fn unit_to_byte(unit: u16) -> u8 {
    match unit {
        0x20AC => 0x80,
        0x201A => 0x82,
        0x0192 => 0x83,
        0x201E => 0x84,
        0x2026 => 0x85,
        0x2020 => 0x86,
        0x2021 => 0x87,
        0x02C6 => 0x88,
        0x2030 => 0x89,
        0x0160 => 0x8A,
        0x2039 => 0x8B,
        0x0152 => 0x8C,
        0x017D => 0x8E,
        0x2018 => 0x91,
        0x2019 => 0x92,
        0x201C => 0x93,
        0x201D => 0x94,
        0x2022 => 0x95,
        0x2013 => 0x96,
        0x2014 => 0x97,
        0x02DC => 0x98,
        0x2122 => 0x99,
        0x0161 => 0x9A,
        0x203A => 0x9B,
        0x0153 => 0x9C,
        0x017E => 0x9E,
        0x0178 => 0x9F,
        0x0000..=0x007F | 0x00A0..=0x00FF => u8::try_from(unit).unwrap_or(b'?'),
        0x0100 => b'A',
        0x0101 => b'a',
        0x0102 => b'A',
        0x0103 => b'a',
        0x0104 => b'A',
        0x0105 => b'a',
        0x0106 => b'C',
        0x0107 => b'c',
        0x010C => b'C',
        0x010D => b'c',
        0x010E => b'D',
        0x010F => b'd',
        0x0110 => b'D',
        0x0111 => b'd',
        0x0112 => b'E',
        0x0113 => b'e',
        0x0118 => b'E',
        0x0119 => b'e',
        0x011A => b'E',
        0x011B => b'e',
        0x0122 => b'G',
        0x0123 => b'g',
        0x0130 => b'I',
        0x0131 => b'i',
        0x0136 => b'K',
        0x0137 => b'k',
        0x0139 => b'L',
        0x013A => b'l',
        0x013B => b'L',
        0x013C => b'l',
        0x0141 => b'L',
        0x0142 => b'l',
        0x0143 => b'N',
        0x0144 => b'n',
        0x0147 => b'N',
        0x0148 => b'n',
        0x0150 => b'O',
        0x0151 => b'o',
        0x0154 => b'R',
        0x0155 => b'r',
        0x0158 => b'R',
        0x0159 => b'r',
        0x015A => b'S',
        0x015B => b's',
        0x015E => b'S',
        0x015F => b's',
        0x0162 => b'T',
        0x0163 => b't',
        0x0164 => b'T',
        0x0165 => b't',
        0x016E => b'U',
        0x016F => b'u',
        0x0170 => b'U',
        0x0171 => b'u',
        0x0172 => b'U',
        0x0173 => b'u',
        0x0179 => b'Z',
        0x017A => b'z',
        0x017B => b'Z',
        0x017C => b'z',
        _ => b'?',
    }
}

fn separator_units(value: &Value) -> Vec<u16> {
    if let Some(units) = value_string_units(value) {
        return units;
    }
    value
        .as_i64()
        .map_or_else(Vec::new, |code| vec![(code & 0xFFFF) as u16])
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
    let (dynamic, is_series, as_series, is_buffer, default_element) = match target {
        Value::Array(array) => (
            array.dynamic,
            array.is_series,
            array.as_series,
            array.is_buffer,
            (*array.default_element).clone(),
        ),
        _ => (true, false, false, false, Value::String(String::new())),
    };
    *target = Value::Array(ArrayValue {
        elements,
        is_series,
        as_series,
        dynamic,
        is_buffer,
        default_element: Box::new(default_element),
    });
}

fn set_series_array(target: &mut Value, elements: Vec<Value>, default: Value) {
    let (dynamic, is_series, as_series, is_buffer) = match target {
        Value::Array(array) => (
            array.dynamic,
            array.is_series,
            array.as_series,
            array.is_buffer,
        ),
        _ => (true, false, false, false),
    };
    *target = Value::Array(ArrayValue {
        elements,
        is_series,
        as_series,
        dynamic,
        is_buffer,
        default_element: Box::new(default),
    });
}

fn hex_color_byte(digits: &str) -> i64 {
    let mut value: u8 = 0;
    for ch in digits.chars() {
        let Some(digit) = ch.to_digit(16) else { break };
        value = value.wrapping_mul(16).wrapping_add(digit as u8);
    }
    i64::from(value)
}

/// Second/third `StringToColor` components: raw `0x` prefix hex, otherwise a decimal prefix
/// parsed like `StringToInteger` and narrowed with 32-bit clamp (the measured `atoi`-like
/// behavior), then the low byte.
fn strict_color_component(text: &str) -> i64 {
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        return hex_color_byte(hex);
    }
    let raw = parse_i64_prefix_saturating(text).unwrap_or(0);
    let clamped = raw.clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    i64::from(clamped as i32 as u8)
}

/// First `StringToColor` component: MT5 skips to the first decimal digit in the token, then reads
/// an optional `0x` hex run to a wrapping low byte, or saturating decimal digits.
fn first_color_component(text: &str) -> i64 {
    let Some((start, _)) = text.char_indices().find(|(_, ch)| ch.is_ascii_digit()) else {
        return 0;
    };
    let rest = text.get(start..).unwrap_or("");
    if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        return hex_color_byte(hex);
    }
    let mut value: i64 = 0;
    for ch in rest.chars() {
        let Some(digit) = ch.to_digit(10) else { break };
        value = value
            .saturating_mul(10)
            .saturating_add(i64::from(digit))
            .min(i64::from(i32::MAX));
    }
    i64::from(value as i32 as u8)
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
        MathArctan2 => Ok(Value::Float(
            number(args, 0, span)?.atan2(number(args, 1, span)?),
        )),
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
                INDEFINITE_NAN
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
        StringLen => Ok(Value::Int(string_units(args, 0, span)?.len() as i64)),
        StringSubstr => {
            let text = string_units(args, 0, span)?;
            let start = integer(args, 1, span)?;
            let length = optional_integer(args, 2, -1, span)?;
            Ok(string_from_units(utf16_substr(&text, start, length)))
        }
        StringFind => {
            let text = string_units(args, 0, span)?;
            let needle = string_units(args, 1, span)?;
            let start = optional_integer(args, 2, 0, span)?;
            interp.charge_work(text.len().max(needle.len()).max(1) as u64, span)?;
            Ok(Value::Int(utf16_find(&text, &needle, start)))
        }
        StringReplace => {
            let mut text = string_units(args, 0, span)?;
            let find = string_units(args, 1, span)?;
            let replacement = string_units(args, 2, span)?;
            if find.is_empty() {
                return Ok(Value::Int(0));
            }
            let count = utf16_count(&text, &find);
            let new_len = text
                .len()
                .saturating_sub(count.saturating_mul(find.len()))
                .saturating_add(count.saturating_mul(replacement.len()));
            let old_bytes = text.len();
            let new_bytes = new_len;
            if !interp.memory_fits_replacement(old_bytes, new_bytes) {
                interp.set_last_error(4004);
                return Ok(Value::Int(-1));
            }
            interp.charge_work(old_bytes.saturating_add(new_bytes).max(1) as u64, span)?;
            utf16_replace(&mut text, &find, &replacement);
            set_units(value_mut(args, 0, span)?, text);
            Ok(Value::Int(count as i64))
        }
        StringSplit => {
            let text = string_units(args, 0, span)?;
            let separator = separator_units(value_at(args, 1, span)?);
            interp.charge_work(text.len().max(1) as u64, span)?;
            let parts = utf16_split(&text, &separator);
            let part_count = parts.len();
            let new_bytes = part_count
                .saturating_mul(std::mem::size_of::<Value>())
                .saturating_add(text.len());
            let old_bytes = if args.len() > 2 {
                value_bytes(value_at(args, 2, span)?)
            } else {
                0
            };
            if !interp.memory_fits_replacement(old_bytes, new_bytes) {
                interp.set_last_error(4004);
                return Ok(Value::Int(0));
            }
            let values: Vec<Value> = parts.into_iter().map(string_from_units).collect();
            if args.len() > 2 {
                set_array_value(value_mut(args, 2, span)?, values);
            }
            Ok(Value::Int(part_count as i64))
        }
        StringFormat => {
            let format = string_units(args, 0, span)?;
            let values: Vec<Value> = args.iter().skip(1).map(|arg| arg.value.clone()).collect();
            let allowance = interp
                .limits
                .max_memory_bytes
                .saturating_sub(interp.budget.borrow().used());
            let formatted = format_mql_units(&format, &values, span, allowance)?;
            interp.charge_work(
                format.len().saturating_add(formatted.len()).max(1) as u64,
                span,
            )?;
            Ok(string_from_units(formatted))
        }
        StringConcatenate => {
            let mut out = Vec::<u16>::new();
            for arg in args.iter() {
                let piece = if let Some(units) = value_string_units(&arg.value) {
                    units
                } else {
                    units_of_text(&interp.value_to_string(&arg.value)?)
                };
                let old_bytes = out.len();
                let new_bytes = out.len().saturating_add(piece.len());
                if !interp.memory_fits_replacement(old_bytes, new_bytes) {
                    return Err(runtime_error(
                        Code::RuntimeLimitExceeded,
                        span,
                        format!(
                            "memory limit of {} bytes exceeded",
                            interp.limits.max_memory_bytes
                        ),
                    ));
                }
                interp.charge_work(piece.len().max(1) as u64, span)?;
                out.extend_from_slice(&piece);
            }
            Ok(string_from_units(out))
        }
        StringTrimLeft => {
            let units = string_units(args, 0, span)?;
            let removed = trim_left_units(&units);
            let trimmed = units.get(removed..).unwrap_or(&[]).to_vec();
            set_units(value_mut(args, 0, span)?, trimmed);
            Ok(Value::Int(removed as i64))
        }
        StringTrimRight => {
            let units = string_units(args, 0, span)?;
            let removed = trim_right_units(&units);
            let keep = units.len().saturating_sub(removed);
            let trimmed = units.get(..keep).unwrap_or(&[]).to_vec();
            set_units(value_mut(args, 0, span)?, trimmed);
            Ok(Value::Int(removed as i64))
        }
        StringToLower | StringToUpper => {
            let upper = matches!(id, StringToUpper);
            let units = string_units(args, 0, span)?;
            let mapped: Vec<u16> = units
                .iter()
                .map(|unit| simple_case_unit(*unit, upper))
                .collect();
            let old_bytes = value_bytes(value_at(args, 0, span)?);
            let new_bytes = mapped.len();
            if !interp.memory_fits_replacement(old_bytes, new_bytes) {
                interp.set_last_error(4004);
                return Ok(Value::Bool(false));
            }
            interp.charge_work(units.len().max(1) as u64, span)?;
            set_units(value_mut(args, 0, span)?, mapped);
            Ok(Value::Bool(true))
        }
        StringGetCharacter => {
            let units = string_units(args, 0, span)?;
            let index = integer(args, 1, span)?;
            let code = if index < 0 {
                0
            } else {
                usize::try_from(index)
                    .ok()
                    .and_then(|index| units.get(index).copied())
                    .map_or(0, i64::from)
            };
            Ok(Value::Int(code))
        }
        StringSetCharacter => {
            let mut units = string_units(args, 0, span)?;
            let index = integer(args, 1, span)?;
            let code = (integer(args, 2, span)? & 0xFFFF) as u16;
            if index < 0 {
                return Ok(Value::Int(0));
            }
            let Ok(index) = usize::try_from(index) else {
                return Ok(Value::Int(0));
            };
            if index >= units.len() {
                return Ok(Value::Int(0));
            }
            if code == 0 {
                units.truncate(index);
            } else if let Some(slot) = units.get_mut(index) {
                *slot = code;
            }
            set_units(value_mut(args, 0, span)?, units);
            Ok(Value::Int(1))
        }
        StringBufferLen => {
            let bytes = value_bytes(value_at(args, 0, span)?);
            Ok(Value::Int(bytes as i64))
        }
        StringFill => {
            let units = string_units(args, 0, span)?;
            let code = (integer(args, 1, span)? & 0xFFFF) as u16;
            let count = units.len();
            let filled = if code == 0 {
                Vec::new()
            } else {
                vec![code; count]
            };
            let old_bytes = value_bytes(value_at(args, 0, span)?);
            let new_bytes = filled.len();
            if new_bytes > interp.limits.max_memory_bytes
                || !interp.memory_fits_replacement(old_bytes, new_bytes)
            {
                interp.set_last_error(4004);
                return Ok(Value::Bool(false));
            }
            interp.charge_work(count.max(1) as u64, span)?;
            set_units(value_mut(args, 0, span)?, filled);
            Ok(Value::Bool(true))
        }
        StringReserve => Ok(Value::Bool(true)),
        StringInit => {
            let count = integer(args, 1, span)?.max(0) as usize;
            let code = if args.len() > 2 {
                (integer(args, 2, span)? & 0xFFFF) as u16
            } else {
                0
            };
            let text = if code == 0 {
                Vec::new()
            } else {
                vec![code; count.min(10_000_000)]
            };
            let old_bytes = value_bytes(value_at(args, 0, span)?);
            let new_bytes = count;
            if count > 10_000_000
                || new_bytes > interp.limits.max_memory_bytes
                || !interp.memory_fits_replacement(old_bytes, new_bytes)
            {
                interp.set_last_error(4004);
                return Ok(Value::Bool(false));
            }
            interp.charge_work(count.max(1) as u64, span)?;
            set_units(value_mut(args, 0, span)?, text);
            Ok(Value::Bool(true))
        }
        StringCompare => {
            let a = string_units(args, 0, span)?;
            let b = string_units(args, 1, span)?;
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
        CharToString => {
            let byte = (integer(args, 0, span)? & 0xFF) as u8;
            if byte == 0 {
                Ok(Value::String(String::new()))
            } else {
                Ok(string_from_units(vec![u16::from(byte)]))
            }
        }
        ShortToString => {
            let unit = (integer(args, 0, span)? & 0xFFFF) as u16;
            Ok(string_from_units(vec![unit]))
        }
        StringToCharArray | StringToShortArray => {
            let is_short = matches!(id, StringToShortArray);
            let units = string_units(args, 0, span)?;
            let source: Vec<u16> = if is_short {
                units
            } else {
                units
                    .iter()
                    .map(|unit| u16::from(unit_to_byte(*unit)))
                    .collect()
            };
            let start = optional_integer(args, 2, 0, span)?.max(0) as usize;
            let requested = optional_integer(args, 3, -1, span)?;
            let available = source.len().saturating_add(1);
            let copy_len = if requested < 0 {
                available
            } else {
                usize::try_from(requested).unwrap_or(0).min(available)
            };
            let mut values: Vec<Value> = vec![Value::Int(0); start];
            for index in 0..copy_len {
                let value = if index < source.len() {
                    source.get(index).copied().unwrap_or(0)
                } else {
                    0
                };
                values.push(Value::Int(if is_short {
                    i64::from(value)
                } else {
                    i64::from(value & 0xFF)
                }));
            }
            if args.len() > 1 {
                set_array_value(value_mut(args, 1, span)?, values);
            }
            Ok(Value::Int(copy_len as i64))
        }
        CharArrayToString | ShortArrayToString => {
            let is_char = matches!(id, CharArrayToString);
            let array = array_ref(args, 0, span)?;
            let start = optional_integer(args, 1, 0, span)?.max(0) as usize;
            let count = optional_integer(args, 2, -1, span)?;
            let mut iter = array.elements.iter().skip(start);
            let mut units = Vec::new();
            let limit = if count < 0 {
                usize::MAX
            } else {
                usize::try_from(count).unwrap_or(0)
            };
            let mut taken = 0usize;
            while taken < limit
                && let Some(value) = iter.next()
            {
                let raw = value.as_i64().unwrap_or(0);
                if is_char {
                    let byte = (raw & 0xFF) as u8;
                    if byte == 0 {
                        break;
                    }
                    units.push(cp1252_to_unit(byte));
                } else {
                    let unit = (raw & 0xFFFF) as u16;
                    if unit == 0 {
                        break;
                    }
                    units.push(unit);
                }
                taken += 1;
            }
            Ok(string_from_units(units))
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
            let mut tokens = text
                .split(',')
                .skip_while(|token| !token.chars().any(|ch| ch.is_ascii_digit()));
            if let Some(first) = tokens.next() {
                let r = first_color_component(first) as u32;
                let g = tokens.next().map_or(0, strict_color_component) as u32;
                let b = tokens.next().map_or(0, strict_color_component) as u32;
                Ok(Value::Color(crate::colors::rgb(r, g, b)))
            } else {
                Ok(Value::Color(0))
            }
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
            let local_now = interp
                .host_now_ms()
                .div_euclid(1000)
                .saturating_add(interp.host_ref().time_zone().local_offset_secs);
            Ok(Value::Datetime(parse_datetime(&text, local_now)))
        }
        TimeToStruct => {
            let time = integer(args, 0, span)?;
            let fields = time_struct_values(time);
            if args.len() > 1 {
                *value_mut(args, 1, span)? = Value::Struct(BUILTIN_STRUCT_ID, fields);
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
            let old_bytes = value_bytes(value_at(args, 0, span)?);
            let existing = array_ref(args, 0, span)?;
            let (dynamic, is_buffer, old_len, default_bytes) = (
                existing.dynamic,
                existing.is_buffer,
                existing.elements.len(),
                value_bytes(&existing.default_element),
            );
            if !dynamic || is_buffer {
                interp.set_last_error(4007);
                return Ok(Value::Int(-1));
            }
            if !(0..=10_000_000).contains(&new_size) {
                interp.set_last_error(4011);
                return Ok(Value::Int(-1));
            }
            let target = new_size as usize;
            let mut new_bytes = target.saturating_mul(std::mem::size_of::<Value>());
            if let Ok(Value::Array(array)) = value_at(args, 0, span) {
                for element in array.elements.iter().take(target) {
                    new_bytes = new_bytes.saturating_add(value_bytes(element));
                }
            }
            if target > old_len {
                new_bytes = new_bytes
                    .saturating_add(target.saturating_sub(old_len).saturating_mul(default_bytes));
            }
            if new_bytes > interp.limits.max_memory_bytes
                || !interp.memory_fits_replacement(old_bytes, new_bytes)
            {
                interp.set_last_error(4004);
                return Ok(Value::Int(-1));
            }
            interp.charge_work(target.abs_diff(old_len).max(1) as u64, span)?;
            let array = array_mut(args, 0, span)?;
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
        ArrayIsSeries => Ok(Value::Bool(array_ref(args, 0, span)?.is_series)),
        ArrayIsDynamic => Ok(Value::Bool(array_ref(args, 0, span)?.dynamic)),
        ArrayInitialize => {
            let value = value_at(args, 1, span)?.clone();
            let len = array_ref(args, 0, span)?.elements.len();
            interp.charge_work(len.max(1) as u64, span)?;
            let array = array_mut(args, 0, span)?;
            for element in &mut array.elements {
                *element = value.clone();
            }
            Ok(Value::Int(array.elements.len() as i64))
        }
        ArrayFill => {
            let start = integer(args, 1, span)?;
            let count = integer(args, 2, span)?;
            let value = value_at(args, 3, span)?.clone();
            let len = array_ref(args, 0, span)?.elements.len();
            let len = i64::try_from(len).unwrap_or(i64::MAX);
            if start < 0 || count < 0 || start > len || count > len.saturating_sub(start) {
                return Err(runtime_error(
                    Code::RuntimeArrayOutOfBounds,
                    span,
                    "ArrayFill range is outside the array",
                ));
            }
            let start = start as usize;
            let count = count as usize;
            interp.charge_work(count.max(1) as u64, span)?;
            let array = array_mut(args, 0, span)?;
            for offset in 0..count {
                if let Some(slot) = array.elements.get_mut(start + offset) {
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
            interp.charge_work(count.max(1) as u64, span)?;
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
            let array = array_ref(args, 0, span)?;
            if is_string_value(&array.default_element) || array.elements.iter().any(is_string_value)
            {
                interp.set_last_error(5054);
                return Ok(Value::Bool(false));
            }
            let len = array.elements.len();
            let rounds = usize::BITS
                .saturating_sub(len.max(1).leading_zeros())
                .max(1);
            interp.charge_work((len as u64).saturating_mul(u64::from(rounds)).max(1), span)?;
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
            let needle_number = needle.as_f64().unwrap_or(0.0);
            let mut low: usize = 0;
            let mut high: isize = len as isize - 1;
            let mut best: Option<usize> = None;
            let mut nearest: Option<usize> = None;
            let mut nearest_distance = f64::INFINITY;
            let mut last_mid = 0usize;
            while (low as isize) <= high {
                let mid = low + ((high as usize - low) / 2);
                last_mid = mid;
                let Some(element) = array.elements.get(mid) else {
                    break;
                };
                let distance = (element.as_f64().unwrap_or(0.0) - needle_number).abs();
                if distance <= nearest_distance {
                    nearest_distance = distance;
                    nearest = Some(mid);
                }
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
            Ok(Value::Int(best.or(nearest).unwrap_or(last_mid) as i64))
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
            interp.charge_work(end.saturating_sub(start).max(1) as u64, span)?;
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
            let Some(first) = args.first() else {
                return Err(invalid(span, "missing argument 1"));
            };
            let Some(second) = args.get(1) else {
                return Err(invalid(span, "missing argument 2"));
            };
            if same_lvalue(first.lvalue.as_ref(), second.lvalue.as_ref()) {
                interp.set_last_error(4006);
                return Ok(Value::Bool(false));
            }
            let (dest_len, dest_dynamic) = match &first.value {
                Value::Array(array) => (array.elements.len(), array.dynamic),
                _ => return Err(invalid(span, "ArrayInsert expects arrays")),
            };
            let source_len = match &second.value {
                Value::Array(array) => array.elements.len(),
                _ => return Err(invalid(span, "ArrayInsert expects arrays")),
            };
            let dst_index = integer(args, 2, span)?;
            let src_index = if args.len() > 3 {
                integer(args, 3, span)?
            } else {
                0
            };
            let requested = if args.len() > 4 {
                integer(args, 4, span)?
            } else {
                -1
            };
            let dest_len_i = i64::try_from(dest_len).unwrap_or(i64::MAX);
            let source_len_i = i64::try_from(source_len).unwrap_or(i64::MAX);
            if dst_index < 0 || dst_index > dest_len_i {
                interp.set_last_error(5052);
                return Ok(Value::Bool(false));
            }
            if src_index < 0 || src_index > source_len_i {
                interp.set_last_error(5052);
                return Ok(Value::Bool(false));
            }
            let count = if requested < 0 {
                source_len_i.saturating_sub(src_index)
            } else {
                requested
            };
            if count > source_len_i.saturating_sub(src_index) {
                interp.set_last_error(5052);
                return Ok(Value::Bool(false));
            }
            let dst_index_usize = dst_index as usize;
            let src_index_usize = src_index as usize;
            let count_usize = count as usize;
            if !dest_dynamic && dst_index_usize.saturating_add(count_usize) > dest_len {
                interp.set_last_error(5052);
                return Ok(Value::Bool(false));
            }
            if count_usize == 0 {
                return Ok(Value::Bool(true));
            }
            let inserted: Vec<Value> = match &second.value {
                Value::Array(array) => array
                    .elements
                    .iter()
                    .skip(src_index_usize)
                    .take(count_usize)
                    .cloned()
                    .collect(),
                _ => Vec::new(),
            };
            let old_bytes = value_bytes(&first.value);
            let added_bytes = count_usize
                .saturating_mul(std::mem::size_of::<Value>())
                .saturating_add(
                    inserted
                        .iter()
                        .map(value_bytes)
                        .fold(0usize, usize::saturating_add),
                );
            if !interp.memory_fits_replacement(old_bytes, old_bytes.saturating_add(added_bytes)) {
                interp.set_last_error(4004);
                return Ok(Value::Bool(false));
            }
            let default_element = match &first.value {
                Value::Array(array) => (*array.default_element).clone(),
                _ => Value::Int(0),
            };
            interp.charge_work((dest_len.saturating_add(count_usize)).max(1) as u64, span)?;
            let array = array_mut(args, 0, span)?;
            let old_len = array.elements.len();
            if array.dynamic {
                array
                    .elements
                    .resize(old_len.saturating_add(count_usize), default_element);
                if dst_index_usize < old_len {
                    for index in (dst_index_usize..old_len).rev() {
                        if let Some(value) = array.elements.get(index).cloned()
                            && let Some(slot) = array.elements.get_mut(index + count_usize)
                        {
                            *slot = value;
                        }
                    }
                }
            } else {
                let keep_end = old_len.saturating_sub(count_usize);
                if dst_index_usize < keep_end {
                    for index in (dst_index_usize..keep_end).rev() {
                        if let Some(value) = array.elements.get(index).cloned()
                            && let Some(slot) = array.elements.get_mut(index + count_usize)
                        {
                            *slot = value;
                        }
                    }
                }
            }
            for (offset, value) in inserted.into_iter().enumerate() {
                if let Some(slot) = array.elements.get_mut(dst_index_usize + offset) {
                    *slot = value;
                }
            }
            Ok(Value::Bool(true))
        }
        ArrayRemove => {
            let start = integer(args, 1, span)?;
            let requested = if args.len() > 2 {
                integer(args, 2, span)?
            } else {
                -1
            };
            let array = array_ref(args, 0, span)?;
            let len = array.elements.len();
            let dynamic = array.dynamic;
            let len_i = i64::try_from(len).unwrap_or(i64::MAX);
            if start < 0 || start >= len_i {
                interp.set_last_error(5052);
                return Ok(Value::Bool(false));
            }
            let start = start as usize;
            if !dynamic && requested < 0 {
                return Ok(Value::Bool(true));
            }
            let count = if requested < 0 {
                len_i.saturating_sub(start as i64)
            } else {
                requested
            };
            if count > len_i.saturating_sub(start as i64) {
                interp.set_last_error(4003);
                return Ok(Value::Bool(false));
            }
            if count == 0 {
                return Ok(Value::Bool(true));
            }
            let count = count as usize;
            interp.charge_work(len.max(1) as u64, span)?;
            let array = array_mut(args, 0, span)?;
            if array.dynamic {
                let end = start.saturating_add(count);
                array.elements.drain(start..end);
            } else {
                let keep_end = len.saturating_sub(count);
                if start < keep_end {
                    for index in start..keep_end {
                        if let Some(value) = array.elements.get(index + count).cloned()
                            && let Some(slot) = array.elements.get_mut(index)
                        {
                            *slot = value;
                        }
                    }
                }
            }
            Ok(Value::Bool(true))
        }
        ArrayReverse => {
            let start = if args.len() > 1 {
                integer(args, 1, span)?
            } else {
                0
            };
            let requested = if args.len() > 2 {
                integer(args, 2, span)?
            } else {
                -1
            };
            let len = array_ref(args, 0, span)?.elements.len();
            let len_i = i64::try_from(len).unwrap_or(i64::MAX);
            if start < 0 || start >= len_i {
                interp.set_last_error(5052);
                return Ok(Value::Bool(false));
            }
            let start = start as usize;
            let count = if requested < 0 {
                len_i.saturating_sub(start as i64)
            } else {
                requested
            };
            if count == 0 || count > len_i.saturating_sub(start as i64) {
                interp.set_last_error(4003);
                return Ok(Value::Bool(false));
            }
            let count = count as usize;
            interp.charge_work(count.max(1) as u64, span)?;
            let array = array_mut(args, 0, span)?;
            let end = start.saturating_add(count);
            if let Some(slice) = array.elements.get_mut(start..end) {
                slice.reverse();
            }
            Ok(Value::Bool(true))
        }
        ArraySwap => {
            let Some((first, rest)) = args.split_first_mut() else {
                return Err(invalid(span, "missing argument 1"));
            };
            let Some(second) = rest.first_mut() else {
                return Err(invalid(span, "missing argument 2"));
            };
            let lengths = match (&first.value, &second.value) {
                (Value::Array(a), Value::Array(b)) if a.dynamic && b.dynamic => {
                    (a.elements.len(), b.elements.len())
                }
                _ => {
                    interp.set_last_error(4006);
                    return Ok(Value::Bool(false));
                }
            };
            interp.charge_work((lengths.0 + lengths.1).max(1) as u64, span)?;
            if let (Value::Array(a), Value::Array(b)) = (&mut first.value, &mut second.value) {
                std::mem::swap(&mut a.elements, &mut b.elements);
            }
            Ok(Value::Bool(true))
        }
        ArrayFree => {
            let array = array_mut(args, 0, span)?;
            if array.dynamic {
                array.elements.clear();
            }
            Ok(Value::Void)
        }

        // ------------------------------------------------------------------ date and time
        TimeCurrent => {
            let seconds = interp.host_ref().last_server_time_secs();
            time_result(args, seconds, span)
        }
        TimeLocal => {
            let seconds = interp
                .host_now_ms()
                .div_euclid(1000)
                .saturating_add(interp.host_ref().time_zone().local_offset_secs);
            time_result(args, seconds, span)
        }
        TimeGMT => {
            let seconds = interp.host_now_ms().div_euclid(1000);
            time_result(args, seconds, span)
        }
        TimeTradeServer => {
            let seconds = interp
                .host_now_ms()
                .div_euclid(1000)
                .saturating_add(interp.host_ref().time_zone().server_offset_secs);
            time_result(args, seconds, span)
        }
        TimeGMTOffset => {
            let offset = interp
                .host_ref()
                .time_zone()
                .local_offset_secs
                .saturating_neg();
            Ok(Value::Int(offset))
        }
        TimeDaylightSavings => {
            let offset = interp
                .host_ref()
                .time_zone()
                .daylight_savings_secs
                .saturating_neg();
            Ok(Value::Int(offset))
        }
        PeriodSeconds => {
            let period = if args.is_empty() {
                interp.host_ref().period()
            } else {
                integer(args, 0, span)? as i32
            };
            Ok(Value::Int(period_seconds(interp, period)))
        }
        // ------------------------------------------------------------------ indicator host (stage 4)
        SetIndexBuffer => {
            let index = integer(args, 0, span)?;
            if !(0..=512).contains(&index) {
                interp.set_last_error(4006);
                return Ok(Value::Bool(false));
            }
            let declared = interp.indicator.metadata.buffer_count;
            if declared > 0 && index as usize >= declared {
                return Ok(Value::Bool(false));
            }
            let Some(lvalue) = args.get(1).and_then(|arg| arg.lvalue.clone()) else {
                return Ok(Value::Bool(false));
            };
            let is_dynamic = matches!(args.get(1).map(|arg| &arg.value), Some(Value::Array(array)) if array.dynamic);
            if !is_dynamic {
                return Ok(Value::Bool(false));
            }
            if let Some(Value::Array(array)) = args.get_mut(1).map(|arg| &mut arg.value) {
                array.is_buffer = true;
            }
            let kind = if args.len() > 2 {
                integer(args, 2, span)?
            } else {
                0
            };
            interp.indicator.ensure_buffer_slot(index as usize);
            if let Some(slot) = interp.indicator.buffers.get_mut(index as usize) {
                *slot = Some(BufferBinding {
                    kind: kind as i32,
                    lvalue,
                });
            }
            if interp.indicator.metadata.buffer_count <= index as usize {
                interp.indicator.metadata.buffer_count = index as usize + 1;
            }
            Ok(Value::Bool(true))
        }
        PlotIndexSetInteger => {
            let plot_index = integer(args, 0, span)?;
            let property = integer(args, 1, span)?;
            let (modifier, value) = if args.len() >= 4 {
                (Some(integer(args, 2, span)?), integer(args, 3, span)?)
            } else {
                (None, integer(args, 2, span)?)
            };
            let Some(plot) = usize::try_from(plot_index)
                .ok()
                .and_then(|index| interp.indicator.metadata.plots.get_mut(index))
            else {
                interp.set_last_error(4603);
                return Ok(Value::Bool(false));
            };
            match property {
                0 => plot.arrow = value as i32,
                1 => plot.arrow_shift = value as i32,
                2 => plot.draw_begin = value as i32,
                3 => {
                    plot.draw_type = value as i32;
                    if matches!(plot.draw_type, 3 | 12) {
                        plot.arrow = 159;
                    }
                }
                5 => plot.show_data = value != 0,
                7 => plot.shift = value as i32,
                8 => plot.style = value as i32,
                9 => plot.width = value as i32,
                10 => {
                    let count = value.max(0) as usize;
                    plot.color_indexes = count;
                    plot.colors.resize(count, 0);
                }
                11 => {
                    let Some(color_index) = modifier else {
                        if plot.color_indexes == 0 {
                            plot.color_indexes = 1;
                            plot.colors.resize(1, 0);
                        }
                        if let Some(slot) = plot.colors.first_mut() {
                            *slot = value as u32;
                        }
                        return Ok(Value::Bool(true));
                    };
                    let Some(color_index) = usize::try_from(color_index).ok() else {
                        interp.set_last_error(4603);
                        return Ok(Value::Bool(false));
                    };
                    if color_index >= plot.color_indexes {
                        interp.set_last_error(4603);
                        return Ok(Value::Bool(false));
                    }
                    if plot.colors.len() <= color_index {
                        plot.colors.resize(color_index + 1, 0);
                    }
                    if let Some(slot) = plot.colors.get_mut(color_index) {
                        *slot = value as u32;
                    }
                }
                _ => {
                    interp.set_last_error(4603);
                    return Ok(Value::Bool(false));
                }
            }
            Ok(Value::Bool(true))
        }
        PlotIndexSetDouble => {
            let plot_index = integer(args, 0, span)?;
            let property = integer(args, 1, span)?;
            let value = number(args, 2, span)?;
            let Some(plot) = usize::try_from(plot_index)
                .ok()
                .and_then(|index| interp.indicator.metadata.plots.get_mut(index))
            else {
                interp.set_last_error(4603);
                return Ok(Value::Bool(false));
            };
            match property {
                4 => plot.empty_value = value,
                _ => {
                    interp.set_last_error(4603);
                    return Ok(Value::Bool(false));
                }
            }
            Ok(Value::Bool(true))
        }
        PlotIndexSetString => {
            let plot_index = integer(args, 0, span)?;
            let property = integer(args, 1, span)?;
            let value = string(args, 2, span)?;
            let Some(plot) = usize::try_from(plot_index)
                .ok()
                .and_then(|index| interp.indicator.metadata.plots.get_mut(index))
            else {
                interp.set_last_error(4603);
                return Ok(Value::Bool(false));
            };
            match property {
                6 => plot.labels = value.split(';').map(str::to_owned).collect(),
                _ => {
                    interp.set_last_error(4603);
                    return Ok(Value::Bool(false));
                }
            }
            Ok(Value::Bool(true))
        }
        PlotIndexGetInteger => {
            let plot_index = integer(args, 0, span)?;
            let property = integer(args, 1, span)?;
            let modifier = if args.len() > 2 {
                Some(integer(args, 2, span)?)
            } else {
                None
            };
            let Some(plot) = usize::try_from(plot_index)
                .ok()
                .and_then(|index| interp.indicator.metadata.plots.get(index))
            else {
                interp.set_last_error(4603);
                return Ok(Value::Int(0));
            };
            let value = match property {
                0 => i64::from(plot.arrow),
                1 => i64::from(plot.arrow_shift),
                2 => i64::from(plot.draw_begin),
                3 => i64::from(plot.draw_type),
                5 => i64::from(plot.show_data),
                7 => i64::from(plot.shift),
                8 => i64::from(plot.style),
                9 => i64::from(plot.width),
                10 => plot.color_indexes as i64,
                11 => {
                    let index = modifier.unwrap_or(0);
                    let Some(index) = usize::try_from(index).ok() else {
                        interp.set_last_error(4603);
                        return Ok(Value::Int(0));
                    };
                    let Some(color) = plot.colors.get(index) else {
                        interp.set_last_error(4603);
                        return Ok(Value::Int(0));
                    };
                    i64::from(*color)
                }
                _ => {
                    interp.set_last_error(4603);
                    return Ok(Value::Int(0));
                }
            };
            Ok(Value::Int(value))
        }
        IndicatorSetInteger => {
            if !crate::indicator::has_indicator_context(&interp.lowered.program) {
                interp.set_last_error(4014);
                return Ok(Value::Bool(false));
            }
            let property = integer(args, 0, span)?;
            let (modifier, value) = if args.len() >= 3 {
                (Some(integer(args, 1, span)?), integer(args, 2, span)?)
            } else {
                (None, integer(args, 1, span)?)
            };
            let metadata = &mut interp.indicator.metadata;
            match property {
                0 => metadata.digits = Some(value as i32),
                4 => {
                    let count = value.max(0) as usize;
                    metadata
                        .levels
                        .resize_with(count, || crate::indicator::IndicatorLevel {
                            value: 0.0,
                            color: metadata.level_color,
                            style: metadata.level_style,
                            width: metadata.level_width,
                        });
                    metadata.levels.truncate(count);
                }
                5..=7 => {
                    let Some(level) = level_at(metadata, modifier.unwrap_or(0)) else {
                        interp.set_last_error(4603);
                        return Ok(Value::Bool(false));
                    };
                    match property {
                        5 => level.color = value as u32,
                        6 => level.style = value as i32,
                        _ => level.width = value as i32,
                    }
                }
                10 => metadata.height = Some(value as i32),
                _ => return Ok(Value::Bool(false)),
            }
            Ok(Value::Bool(true))
        }
        IndicatorSetDouble => {
            if !crate::indicator::has_indicator_context(&interp.lowered.program) {
                interp.set_last_error(4014);
                return Ok(Value::Bool(false));
            }
            let property = integer(args, 0, span)?;
            let (modifier, value) = if args.len() >= 3 {
                (Some(integer(args, 1, span)?), number(args, 2, span)?)
            } else {
                (None, number(args, 1, span)?)
            };
            let metadata = &mut interp.indicator.metadata;
            match property {
                2 => metadata.minimum = Some(value),
                3 => metadata.maximum = Some(value),
                8 => {
                    let Some(level) = level_at(metadata, modifier.unwrap_or(0)) else {
                        interp.set_last_error(4603);
                        return Ok(Value::Bool(false));
                    };
                    level.value = value;
                }
                _ => return Ok(Value::Bool(false)),
            }
            Ok(Value::Bool(true))
        }
        IndicatorSetString => {
            if !crate::indicator::has_indicator_context(&interp.lowered.program) {
                interp.set_last_error(4014);
                return Ok(Value::Bool(false));
            }
            let property = integer(args, 0, span)?;
            let value = string(args, args.len().saturating_sub(1), span)?;
            match property {
                1 => interp.indicator.metadata.short_name = value,
                _ => return Ok(Value::Bool(false)),
            }
            Ok(Value::Bool(true))
        }
        IndicatorParameters => {
            let handle_id = integer(args, 0, span)?;
            let Some((indicator_type, params)) = indicator_parameters_for_handle(interp, handle_id)
            else {
                interp.set_last_error(4807);
                return Ok(Value::Int(-1));
            };
            let count = params.len() as i64;
            interp.charge_work(count.max(1) as u64, span)?;
            let param_values: Vec<Value> = params.into_iter().map(param_to_value).collect();
            *value_mut(args, 1, span)? = Value::Int(i64::from(indicator_type));
            let target = value_mut(args, 2, span)?;
            match target {
                Value::Array(array) if array.dynamic => {
                    set_array_value(target, param_values);
                }
                Value::Array(array) => {
                    let count = array.elements.len().min(param_values.len());
                    for (slot, value) in array
                        .elements
                        .iter_mut()
                        .take(count)
                        .zip(param_values.into_iter().take(count))
                    {
                        *slot = value;
                    }
                }
                _ => return Err(invalid(span, "IndicatorParameters expects an array")),
            }
            Ok(Value::Int(count))
        }
        IndicatorRelease => {
            let handle = integer(args, 0, span)?;
            let Some(removed) = interp.indicator.handles.remove(&handle) else {
                interp.set_last_error(4807);
                return Ok(Value::Bool(false));
            };
            release_handle_memory(interp, &removed);
            Ok(Value::Bool(true))
        }
        CopyBuffer => {
            let handle = integer(args, 0, span)?;
            let buffer_number = integer(args, 1, span)?;
            let start = value_at(args, 2, span)?.clone();
            let count = integer(args, 3, span)?;
            if !interp.indicator.handles.contains_key(&handle) {
                interp.set_last_error(4807);
                return Ok(Value::Int(-1));
            }
            if buffer_number < 0 {
                interp.set_last_error(4806);
                return Ok(Value::Int(-1));
            }
            if count <= 0 {
                interp.set_last_error(4003);
                return Ok(Value::Int(-1));
            }
            match refresh_handle(interp, handle, span)? {
                RefreshOutcome::Ready => {}
                RefreshOutcome::InvalidCustom | RefreshOutcome::Failed => {
                    interp.set_last_error(4802);
                    return Ok(Value::Int(-1));
                }
                RefreshOutcome::Unavailable => return Ok(Value::Int(-1)),
            }
            let selection = {
                let Some(handle_data) = interp.indicator.handles.get(&handle) else {
                    interp.set_last_error(4807);
                    return Ok(Value::Int(-1));
                };
                let Some(buffer) = handle_data.buffers.get(buffer_number as usize) else {
                    interp.set_last_error(4806);
                    return Ok(Value::Int(-1));
                };
                let bars = interp
                    .host_ref()
                    .bars(&handle_data.symbol, handle_data.period);
                let Some(selection) =
                    select_handle_range(buffer.len(), handle_data.shift, bars, &start, count)
                else {
                    interp.set_last_error(4806);
                    return Ok(Value::Int(-1));
                };
                selection
            };
            let copy_len = selection.len();
            let transient_bytes = copy_len.saturating_mul(
                std::mem::size_of::<f64>().saturating_add(std::mem::size_of::<Value>()),
            );
            let Some(_reservation) = interp.try_reserve_transient(transient_bytes) else {
                interp.set_last_error(4004);
                return Ok(Value::Int(-1));
            };
            interp.charge_work(copy_len.max(1) as u64, span)?;
            if interp
                .indicator
                .handles
                .get(&handle)
                .is_some_and(|handle| handle.custom.is_some() && handle.calculated == 0)
            {
                interp.set_last_error(4806);
                return Ok(Value::Int(-1));
            }
            let values = {
                let Some(handle_data) = interp.indicator.handles.get(&handle) else {
                    return Ok(Value::Int(-1));
                };
                let Some(buffer) = handle_data.buffers.get(buffer_number as usize) else {
                    return Ok(Value::Int(-1));
                };
                selection.copy_from(buffer, handle_data.shift)
            };
            let date_start = selection.date_start;
            let source_len = selection.source_len;
            let copied = values.len() as i64;
            if args.len() > 4 {
                let target = value_mut(args, 4, span)?;
                if matches!(target, Value::Array(array) if array.is_buffer) {
                    write_indicator_buffer_copy(target, &values, &start, date_start, source_len);
                } else {
                    let elements: Vec<Value> = values.into_iter().map(Value::Float).collect();
                    set_series_array(target, elements, Value::Float(0.0));
                }
            }
            Ok(Value::Int(copied))
        }
        BarsCalculated => {
            let handle = integer(args, 0, span)?;
            if !interp.indicator.handles.contains_key(&handle) {
                interp.set_last_error(4807);
                return Ok(Value::Int(-1));
            }
            let count = match refresh_handle(interp, handle, span)? {
                RefreshOutcome::Ready => interp
                    .indicator
                    .handles
                    .get(&handle)
                    .map_or(0, |handle| handle.calculated as i64),
                RefreshOutcome::InvalidCustom | RefreshOutcome::Failed => {
                    interp.set_last_error(4802);
                    return Ok(Value::Int(-1));
                }
                RefreshOutcome::Unavailable => return Ok(Value::Int(-1)),
            };
            Ok(Value::Int(count))
        }
        Bars | IBars => {
            let (symbol, period) = if args.len() >= 2 {
                (string(args, 0, span)?, integer(args, 1, span)? as i32)
            } else {
                (
                    interp.host_ref().symbol().to_owned(),
                    interp.host_ref().period(),
                )
            };
            let count =
                fetch_series_bars(interp, &symbol, period).map_or(0, |bars| bars.len() as i64);
            Ok(Value::Int(count))
        }
        SeriesInfoInteger => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let property = integer(args, 2, span)?;
            let bars = bars_for(interp, &symbol, period);
            let known_property = matches!(property, 0 | 1 | 2 | 4 | 5);
            let failure = if bars.is_none() {
                Some(series_failure_code(interp, &symbol, period))
            } else if !known_property {
                Some(4401)
            } else {
                None
            };
            if let Some(code) = failure {
                interp.set_last_error(code);
                return Ok(if args.len() > 3 {
                    Value::Bool(false)
                } else {
                    Value::Int(0)
                });
            }
            let bars = bars.as_deref().unwrap_or(&[]);
            let value = match property {
                0 => bars.len() as i64,
                4 => 1,
                1 | 2 => bars.first().map_or(0, |bar| bar.time),
                5 => bars.last().map_or(0, |bar| bar.time),
                _ => 0,
            };
            if args.len() > 3 {
                *value_mut(args, 3, span)? = Value::Int(value);
                Ok(Value::Bool(true))
            } else {
                Ok(Value::Int(value))
            }
        }
        CopySeries => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let start = integer(args, 2, span)?;
            let count = integer(args, 3, span)?;
            let mask = integer(args, 4, span)?;
            if !(0..=0xFF).contains(&mask) {
                return Err(invalid(
                    span,
                    "CopySeries rates_mask must be a combination of COPY_RATES_* flags",
                ));
            }
            let field_count = mask.count_ones() as usize;
            if field_count == 0 || args.len() != 5 + field_count {
                return Err(invalid(
                    span,
                    "CopySeries needs one output array per flag in rates_mask",
                ));
            }
            let Some(bars) = bars_for(interp, &symbol, period) else {
                return Ok(Value::Int(-1));
            };
            if count <= 0 || start < 0 {
                return Ok(Value::Int(-1));
            }
            let selected = select_bars(&bars, &Value::Int(start), count);
            if selected.is_empty() {
                return Ok(Value::Int(-1));
            }
            let mut fields: Vec<(Vec<Value>, Value)> = Vec::with_capacity(field_count);
            let mut push = |values: Vec<Value>, default: Value| fields.push((values, default));
            // Array order follows the MqlRates fields, independent of the mask's bit order.
            if mask & 16 != 0 {
                push(
                    selected
                        .iter()
                        .map(|bar| Value::Datetime(bar.time))
                        .collect(),
                    Value::Datetime(0),
                );
            }
            if mask & 1 != 0 {
                push(
                    selected.iter().map(|bar| Value::Float(bar.open)).collect(),
                    Value::Float(0.0),
                );
            }
            if mask & 2 != 0 {
                push(
                    selected.iter().map(|bar| Value::Float(bar.high)).collect(),
                    Value::Float(0.0),
                );
            }
            if mask & 4 != 0 {
                push(
                    selected.iter().map(|bar| Value::Float(bar.low)).collect(),
                    Value::Float(0.0),
                );
            }
            if mask & 8 != 0 {
                push(
                    selected.iter().map(|bar| Value::Float(bar.close)).collect(),
                    Value::Float(0.0),
                );
            }
            if mask & 32 != 0 {
                push(
                    selected
                        .iter()
                        .map(|bar| Value::Int(bar.tick_volume))
                        .collect(),
                    Value::Int(0),
                );
            }
            if mask & 128 != 0 {
                push(
                    selected
                        .iter()
                        .map(|bar| Value::Int(i64::from(bar.spread)))
                        .collect(),
                    Value::Int(0),
                );
            }
            if mask & 64 != 0 {
                push(
                    selected
                        .iter()
                        .map(|bar| Value::Int(bar.real_volume))
                        .collect(),
                    Value::Int(0),
                );
            }
            for (offset, (elements, default)) in fields.into_iter().enumerate() {
                let target = value_mut(args, 5 + offset, span)?;
                set_series_array(target, elements, default);
            }
            Ok(Value::Int(selected.len() as i64))
        }
        CopyRates | CopyTime | CopyOpen | CopyHigh | CopyLow | CopyClose | CopyTickVolume
        | CopyRealVolume | CopySpread => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let start_value = value_at(args, 2, span)?;
            let count = integer(args, 3, span)?;
            let Some(bars) = fetch_series_bars(interp, &symbol, period) else {
                return Ok(Value::Int(-1));
            };
            if count <= 0 {
                interp.set_last_error(4003);
                return Ok(Value::Int(-1));
            }
            if !matches!(start_value, Value::Datetime(_))
                && start_value.as_i64().is_some_and(|start| start < 0)
            {
                interp.set_last_error(4401);
                return Ok(Value::Int(-1));
            }
            let selected = select_bars(&bars, start_value, count);
            let copied = selected.len() as i64;
            let elements: Vec<Value> = selected
                .iter()
                .map(|bar| match id {
                    CopyRates => Value::Struct(
                        BUILTIN_STRUCT_ID,
                        vec![
                            Value::Datetime(bar.time),
                            Value::Float(bar.open),
                            Value::Float(bar.high),
                            Value::Float(bar.low),
                            Value::Float(bar.close),
                            Value::Int(bar.tick_volume),
                            Value::Int(i64::from(bar.spread)),
                            Value::Int(bar.real_volume),
                        ],
                    ),
                    CopyTime => Value::Datetime(bar.time),
                    CopyOpen => Value::Float(bar.open),
                    CopyHigh => Value::Float(bar.high),
                    CopyLow => Value::Float(bar.low),
                    CopyClose => Value::Float(bar.close),
                    CopyTickVolume => Value::Int(bar.tick_volume),
                    CopyRealVolume => Value::Int(bar.real_volume),
                    CopySpread => Value::Int(i64::from(bar.spread)),
                    _ => Value::Float(0.0),
                })
                .collect();
            let default = match id {
                CopyTime => Value::Datetime(0),
                CopyOpen | CopyHigh | CopyLow | CopyClose => Value::Float(0.0),
                CopyTickVolume | CopyRealVolume | CopySpread => Value::Int(0),
                CopyRates => Value::Struct(BUILTIN_STRUCT_ID, vec![Value::Int(0); 8]),
                _ => Value::Float(0.0),
            };
            if args.len() > 4 {
                set_series_array(value_mut(args, 4, span)?, elements, default);
            }
            Ok(Value::Int(copied))
        }
        ITime | IOpen | IHigh | ILow | IClose | ITickVolume | IRealVolume | IVolume | ISpread => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let shift = integer(args, 2, span)?;
            let zero = match id {
                ITime => Value::Datetime(0),
                IOpen | IHigh | ILow | IClose => Value::Float(0.0),
                _ => Value::Int(0),
            };
            let Some(bars) = fetch_series_bars(interp, &symbol, period) else {
                return Ok(zero);
            };
            if shift < 0 || shift as usize >= bars.len() {
                interp.set_last_error(4401);
                return Ok(zero);
            }
            let Some(bar) = bars.get(bars.len() - 1 - shift as usize) else {
                return Ok(zero);
            };
            let value = match id {
                ITime => Value::Datetime(bar.time),
                IOpen => Value::Float(bar.open),
                IHigh => Value::Float(bar.high),
                ILow => Value::Float(bar.low),
                IClose => Value::Float(bar.close),
                ITickVolume | IVolume => Value::Int(bar.tick_volume),
                IRealVolume => Value::Int(bar.real_volume),
                ISpread => Value::Int(i64::from(bar.spread)),
                _ => Value::Float(0.0),
            };
            Ok(value)
        }
        IBarShift => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let target = integer(args, 2, span)?;
            let exact = args.len() > 3 && value_at(args, 3, span)?.truthy();
            let Some(bars) = fetch_series_bars(interp, &symbol, period) else {
                return Ok(Value::Int(-1));
            };
            let mut found: Option<usize> = None;
            for (index, bar) in bars.iter().enumerate() {
                if bar.time <= target {
                    found = Some(index);
                } else {
                    break;
                }
            }
            let Some(index) = found else {
                return Ok(Value::Int(-1));
            };
            if exact && bars.get(index).map(|bar| bar.time) != Some(target) {
                return Ok(Value::Int(-1));
            }
            Ok(Value::Int((bars.len() - 1 - index) as i64))
        }
        IHighest | ILowest => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let mode = integer(args, 2, span)?;
            let count = optional_integer(args, 3, -1, span)?;
            let start = optional_integer(args, 4, 0, span)?;
            let Some(bars) = fetch_series_bars(interp, &symbol, period) else {
                return Ok(Value::Int(-1));
            };
            if start < 0 || bars.is_empty() || start as usize >= bars.len() {
                interp.set_last_error(4401);
                return Ok(Value::Int(-1));
            }
            let start_index = bars.len() - 1 - start as usize;
            let available = start_index + 1;
            let count = if count <= 0 {
                available
            } else {
                (count as usize).min(available)
            };
            let want_max = matches!(id, IHighest);
            let mut best_index = start_index;
            let mut best_value = f64::NAN;
            for offset in 0..count {
                let Some(index) = start_index.checked_sub(offset) else {
                    break;
                };
                let Some(bar) = bars.get(index) else {
                    continue;
                };
                let value = match mode {
                    0 => bar.open,
                    1 => bar.low,
                    2 => bar.high,
                    3 => bar.close,
                    4 => bar.tick_volume as f64,
                    6 => f64::from(bar.spread),
                    7 => bar.real_volume as f64,
                    _ => bar.close,
                };
                if best_value.is_nan()
                    || (want_max && value > best_value)
                    || (!want_max && value < best_value)
                {
                    best_value = value;
                    best_index = index;
                }
            }
            Ok(Value::Int((bars.len() - 1 - best_index) as i64))
        }
        Symbol => Ok(Value::String(interp.host_ref().symbol().to_owned())),
        Period => Ok(Value::Int(i64::from(interp.host_ref().period()))),
        Digits => Ok(Value::Int(i64::from(interp.host_ref().digits()))),
        Point => Ok(Value::Float(interp.host_ref().point())),
        SymbolInfoDouble => {
            let symbol = resolve_series_symbol(interp, &string(args, 0, span)?);
            let property = integer(args, 1, span)? as i32;
            if !symbol_known(interp, &symbol) {
                interp.set_last_error(4301);
                return Ok(Value::Float(0.0));
            }
            if !symbol_double_property_valid(property) {
                interp.set_last_error(4303);
                return Ok(Value::Float(0.0));
            }
            let value = interp
                .host_ref()
                .symbol_info_double(&symbol, property)
                .unwrap_or_else(|| {
                    if symbol == interp.host_ref().symbol() {
                        match property {
                            16 => interp.host_ref().point(),
                            _ => 0.0,
                        }
                    } else {
                        0.0
                    }
                });
            Ok(Value::Float(value))
        }
        SymbolInfoInteger => {
            let symbol = resolve_series_symbol(interp, &string(args, 0, span)?);
            let property = integer(args, 1, span)? as i32;
            if !symbol_known(interp, &symbol) {
                interp.set_last_error(4301);
                return Ok(Value::Int(0));
            }
            if !symbol_integer_property_valid(property) {
                interp.set_last_error(4303);
                return Ok(Value::Int(0));
            }
            let value = interp
                .host_ref()
                .symbol_info_integer(&symbol, property)
                .unwrap_or_else(|| {
                    if symbol == interp.host_ref().symbol() {
                        match property {
                            17 => i64::from(interp.host_ref().digits()),
                            15 => interp
                                .host_ref()
                                .bars(interp.host_ref().symbol(), interp.host_ref().period())
                                .and_then(|bars| bars.last())
                                .map_or(0, |bar| bar.time),
                            18 => interp
                                .host_ref()
                                .bars(interp.host_ref().symbol(), interp.host_ref().period())
                                .and_then(|bars| bars.last())
                                .map_or(0, |bar| i64::from(bar.spread)),
                            0 | 76 | 88 => 1,
                            _ => 0,
                        }
                    } else {
                        0
                    }
                });
            Ok(Value::Int(value))
        }
        SymbolInfoString => {
            let symbol = resolve_series_symbol(interp, &string(args, 0, span)?);
            let property = integer(args, 1, span)? as i32;
            if !symbol_known(interp, &symbol) {
                interp.set_last_error(4301);
                return Ok(Value::String(String::new()));
            }
            if !symbol_string_property_valid(property) {
                interp.set_last_error(4303);
                return Ok(Value::String(String::new()));
            }
            let value = interp
                .host_ref()
                .symbol_info_string(&symbol, property)
                .unwrap_or_default();
            Ok(Value::String(value))
        }
        SymbolInfoTick => {
            let symbol = resolve_series_symbol(interp, &string(args, 0, span)?);
            if !symbol_known(interp, &symbol) {
                interp.set_last_error(4302);
                return Ok(Value::Bool(false));
            }
            let last = bars_for(interp, &symbol, interp.host_ref().period())
                .and_then(|bars| bars.last().copied());
            let fields = if let Some(bar) = last {
                vec![
                    Value::Datetime(bar.time),
                    Value::Float(bar.close),
                    Value::Float(bar.close),
                    Value::Float(bar.close),
                    Value::Uint(bar.tick_volume.max(0) as u64),
                    Value::Int(bar.time * 1000),
                    Value::Uint(0),
                    Value::Float(bar.real_volume as f64),
                ]
            } else {
                vec![Value::Int(0); 8]
            };
            if args.len() > 1 {
                *value_mut(args, 1, span)? = Value::Struct(BUILTIN_STRUCT_ID, fields);
            }
            Ok(Value::Bool(last.is_some()))
        }
        IMA => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            let shift = optional_integer(args, 3, 0, span)?;
            let method = optional_integer(args, 4, 0, span)? as i32;
            let price = parse_applied_price(interp, args, 5, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Ma {
                    period: ma_period,
                    shift,
                    method,
                    price,
                },
                span,
            )
        }
        IRSI => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            let price = parse_applied_price(interp, args, 3, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Rsi {
                    period: ma_period,
                    price,
                },
                span,
            )
        }
        IATR => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            let method = optional_integer(args, 3, 0, span)? as i32;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Atr {
                    period: ma_period,
                    method,
                },
                span,
            )
        }
        IMACD => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let fast = indicator_period!(interp, args, 2, 12, span);
            let slow = indicator_period!(interp, args, 3, 26, span);
            let signal = indicator_period!(interp, args, 4, 9, span);
            let price = parse_applied_price(interp, args, 5, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Macd {
                    fast,
                    slow,
                    signal,
                    price,
                },
                span,
            )
        }
        IBANDS => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 20, span);
            let shift = optional_integer(args, 3, 0, span)?;
            let deviation = if args.len() > 4 {
                number(args, 4, span)?
            } else {
                2.0
            };
            let price = parse_applied_price(interp, args, 5, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Bands {
                    period: ma_period,
                    shift,
                    deviation,
                    price,
                },
                span,
            )
        }
        ISTOCHASTIC => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let k_period = indicator_period!(interp, args, 2, 5, span);
            let d_period = indicator_period!(interp, args, 3, 3, span);
            let slowing = indicator_period!(interp, args, 4, 3, span);
            let method = optional_integer(args, 5, 0, span)? as i32;
            let price_field = optional_integer(args, 6, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Stochastic {
                    k: k_period,
                    d: d_period,
                    slowing,
                    method,
                    price_field,
                },
                span,
            )
        }
        IADX => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let adx_period = indicator_period!(interp, args, 2, 14, span);
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Adx { period: adx_period },
                span,
            )
        }
        IWPR => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let wpr_period = indicator_period!(interp, args, 2, 14, span);
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Wpr { period: wpr_period },
                span,
            )
        }
        IDEMARKER => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::DeMarker { period: ma_period },
                span,
            )
        }
        ICCI => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            let price = parse_applied_price(interp, args, 3, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Cci {
                    period: ma_period,
                    price,
                },
                span,
            )
        }
        ISTDDEV => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 20, span);
            let shift = optional_integer(args, 3, 0, span)?;
            let method = optional_integer(args, 4, 0, span)? as i32;
            let price = parse_applied_price(interp, args, 5, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::StdDev {
                    period: ma_period,
                    shift,
                    method,
                    price,
                },
                span,
            )
        }
        IMOMENTUM => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            let price = parse_applied_price(interp, args, 3, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Momentum {
                    period: ma_period,
                    price,
                },
                span,
            )
        }
        IOBV => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let volume_mode = optional_integer(args, 2, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Obv { volume_mode },
                span,
            )
        }
        IVOLUMES => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let volume_mode = optional_integer(args, 2, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Volumes { volume_mode },
                span,
            )
        }
        ISAR => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let step = if args.len() > 2 {
                number(args, 2, span)?
            } else {
                0.02
            };
            let maximum = if args.len() > 3 {
                number(args, 3, span)?
            } else {
                0.2
            };
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Sar { step, maximum },
                span,
            )
        }
        IENVELOPES => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            let shift = optional_integer(args, 3, 0, span)?;
            let method = optional_integer(args, 4, 0, span)? as i32;
            let price = parse_applied_price(interp, args, 5, 1, span)?;
            let deviation = if args.len() > 6 {
                number(args, 6, span)?
            } else {
                0.1
            };
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Envelopes {
                    period: ma_period,
                    shift,
                    method,
                    deviation,
                    price,
                },
                span,
            )
        }
        IRVI => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 10, span);
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Rvi { period: ma_period },
                span,
            )
        }
        IMFI => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 14, span);
            let volume_mode = optional_integer(args, 3, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Mfi {
                    period: ma_period,
                    volume_mode,
                },
                span,
            )
        }
        IFRACTALS => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            create_indicator_handle(interp, symbol, period, IndicatorSpec::Fractals, span)
        }
        IALLIGATOR => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let jaw_period = indicator_period!(interp, args, 2, 13, span);
            let jaw_shift = optional_integer(args, 3, 8, span)?;
            let teeth_period = indicator_period!(interp, args, 4, 8, span);
            let teeth_shift = optional_integer(args, 5, 5, span)?;
            let lips_period = indicator_period!(interp, args, 6, 5, span);
            let lips_shift = optional_integer(args, 7, 3, span)?;
            let method = optional_integer(args, 8, 2, span)? as i32;
            let price = parse_applied_price(interp, args, 9, 5, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Alligator {
                    jaw_period,
                    jaw_shift,
                    teeth_period,
                    teeth_shift,
                    lips_period,
                    lips_shift,
                    method,
                    price,
                },
                span,
            )
        }
        IAO => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            create_indicator_handle(interp, symbol, period, IndicatorSpec::Ao, span)
        }
        IAC => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            create_indicator_handle(interp, symbol, period, IndicatorSpec::Ac, span)
        }
        IGATOR => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let jaw_period = indicator_period!(interp, args, 2, 13, span);
            let jaw_shift = optional_integer(args, 3, 8, span)?;
            let teeth_period = indicator_period!(interp, args, 4, 8, span);
            let teeth_shift = optional_integer(args, 5, 5, span)?;
            let lips_period = indicator_period!(interp, args, 6, 5, span);
            let lips_shift = optional_integer(args, 7, 3, span)?;
            let method = optional_integer(args, 8, 2, span)? as i32;
            let price = parse_applied_price(interp, args, 9, 5, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Gator {
                    jaw_period,
                    jaw_shift,
                    teeth_period,
                    teeth_shift,
                    lips_period,
                    lips_shift,
                    method,
                    price,
                },
                span,
            )
        }
        IBWMFI => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let volume_mode = optional_integer(args, 2, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::BwMfi { volume_mode },
                span,
            )
        }
        IICHIMOKU => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let tenkan = indicator_period!(interp, args, 2, 9, span);
            let kijun = indicator_period!(interp, args, 3, 26, span);
            let senkou = indicator_period!(interp, args, 4, 52, span);
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Ichimoku {
                    tenkan,
                    kijun,
                    senkou,
                },
                span,
            )
        }
        IOSMA => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let fast = indicator_period!(interp, args, 2, 12, span);
            let slow = indicator_period!(interp, args, 3, 26, span);
            let signal = indicator_period!(interp, args, 4, 9, span);
            let price = parse_applied_price(interp, args, 5, 1, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::OsMa {
                    fast,
                    slow,
                    signal,
                    price,
                },
                span,
            )
        }
        IFORCE => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 13, span);
            let method = optional_integer(args, 3, 1, span)? as i32;
            let volume_mode = optional_integer(args, 4, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Force {
                    period: ma_period,
                    method,
                    volume_mode,
                },
                span,
            )
        }
        IAD => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let volume_mode = optional_integer(args, 2, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Ad { volume_mode },
                span,
            )
        }
        IBEARSPOWER => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 13, span);
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::BearsPower { period: ma_period },
                span,
            )
        }
        IBULLSPOWER => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let ma_period = indicator_period!(interp, args, 2, 13, span);
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::BullsPower { period: ma_period },
                span,
            )
        }
        ICHAIKIN => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let fast = indicator_period!(interp, args, 2, 3, span);
            let slow = indicator_period!(interp, args, 3, 10, span);
            let method = optional_integer(args, 4, 0, span)? as i32;
            let volume_mode = optional_integer(args, 5, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Chaikin {
                    fast,
                    slow,
                    method,
                    volume_mode,
                },
                span,
            )
        }
        IVIDYA => {
            let symbol = string(args, 0, span)?;
            let period = integer(args, 1, span)? as i32;
            let cmo_period = indicator_period!(interp, args, 2, 9, span);
            let ema_period = indicator_period!(interp, args, 3, 12, span);
            let price = parse_applied_price(interp, args, 4, 1, span)?;
            let volume_mode = optional_integer(args, 5, 0, span)?;
            create_indicator_handle(
                interp,
                symbol,
                period,
                IndicatorSpec::Vidya {
                    cmo_period,
                    ema_period,
                    price,
                    volume_mode,
                },
                span,
            )
        }
        ICUSTOM => {
            let symbol = resolve_series_symbol(interp, &string(args, 0, span)?);
            let period = resolve_series_period(interp, integer(args, 1, span)? as i32);
            let name = string(args, 2, span)?;
            let inputs: Vec<Value> = args.iter().skip(3).map(|arg| arg.value.clone()).collect();
            let spec = IndicatorSpec::Custom { name, inputs };
            match make_indicator_handle(interp, symbol, period, spec, span)? {
                Some(handle) => Ok(handle),
                None => Ok(Value::Int(-1)),
            }
        }
        EventSetTimer => {
            interp.indicator.timer_ms = Some(integer(args, 0, span)?.max(1).saturating_mul(1000));
            interp.indicator.timer_millisecond = false;
            Ok(Value::Bool(true))
        }
        EventSetMillisecondTimer => {
            interp.indicator.timer_ms = Some(integer(args, 0, span)?.max(1));
            interp.indicator.timer_millisecond = true;
            Ok(Value::Bool(true))
        }
        EventKillTimer => {
            interp.indicator.timer_ms = None;
            Ok(Value::Bool(true))
        }
        EventChartCustom => {
            let id = integer(args, 0, span)?.clamp(0, 65_535);
            let lparam = optional_integer(args, 1, 0, span)?;
            let dparam = if args.len() > 2 {
                number(args, 2, span)?
            } else {
                0.0
            };
            let sparam = if args.len() > 3 {
                string(args, 3, span)?
            } else {
                String::new()
            };
            interp
                .indicator
                .custom_events
                .push((1000 + id, lparam, dparam, sparam));
            Ok(Value::Bool(true))
        }

        // ------------------------------------------------------------------ chart objects (stage 5)
        ObjectCreate => {
            let (chart_id, name, mut idx) = parse_chart_and_name(interp, args, span)?;
            let object_type = integer(args, idx, span)? as i32;
            idx += 1;
            let window = optional_integer(args, idx, 0, span)? as i32;
            idx += 1;
            let mut points = Vec::new();
            while idx + 1 < args.len() {
                let time = integer(args, idx, span)?;
                let price = number(args, idx + 1, span)?;
                points.push((time, price));
                idx += 2;
            }
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            if !object_type_valid(object_type) {
                interp.set_last_error(4003);
                return Ok(Value::Bool(false));
            }
            if name.is_empty() {
                interp.set_last_error(5040);
                return Ok(Value::Bool(false));
            }
            if window < 0 {
                interp.set_last_error(4003);
                return Ok(Value::Bool(false));
            }
            if !object_type_supported(object_type) {
                push_chart_warning(
                    interp,
                    span,
                    format!(
                        "object type {} ({}) is not mapped to a DegenView drawing; stored as a neutral chart object",
                        object_type_name(object_type),
                        object_type
                    ),
                )?;
            }
            if let Some(index) = find_object_index(interp, chart_id, &name) {
                if let Some(object) = interp.chart.objects.get_mut(index) {
                    object.points = points;
                }
                interp.push_output(RuntimeOutput::ChartObjectChanged(name))?;
                return Ok(Value::Bool(true));
            }
            if !interp.host_ref().chart_has_window(chart_id, window) {
                return Ok(Value::Bool(true));
            }
            interp.chart.objects.push(ChartObject {
                name: name.clone(),
                chart_id,
                window,
                object_type,
                points,
                integer_props: std::collections::BTreeMap::new(),
                double_props: std::collections::BTreeMap::new(),
                string_props: std::collections::BTreeMap::new(),
            });
            interp.push_output(RuntimeOutput::ChartObjectChanged(name))?;
            Ok(Value::Bool(true))
        }
        ObjectDelete => {
            let (chart_id, name, _) = parse_chart_and_name(interp, args, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            if let Some(index) = find_object_index(interp, chart_id, &name) {
                interp.chart.objects.remove(index);
                interp.push_output(RuntimeOutput::ChartObjectDeleted(name))?;
            }
            Ok(Value::Bool(true))
        }
        ObjectFind => {
            let (chart_id, name, _) = parse_chart_and_name(interp, args, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(-1));
            }
            if let Some(index) = find_object_index(interp, chart_id, &name) {
                let window = interp
                    .chart
                    .objects
                    .get(index)
                    .map_or(0, |object| i64::from(object.window));
                Ok(Value::Int(window))
            } else {
                interp.set_last_error(4202);
                Ok(Value::Int(-1))
            }
        }
        ObjectName => {
            let (chart_id, position, type_filter) =
                if args.len() >= 2 && !args.first().is_some_and(|a| is_string_value(&a.value)) {
                    let filter = if args.len() >= 4 {
                        integer(args, 3, span)? as i32
                    } else {
                        -1
                    };
                    (
                        normalize_chart_id(interp, integer(args, 0, span)?),
                        integer(args, 1, span)?,
                        filter,
                    )
                } else {
                    (interp.host_ref().chart_id(), integer(args, 0, span)?, -1)
                };
            if chart_id != -1 && chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::String(String::new()));
            }
            if position < 0 {
                interp.set_last_error(4202);
                return Ok(Value::String(String::new()));
            }
            let mut names: Vec<&str> = interp
                .chart
                .objects
                .iter()
                .filter(|object| {
                    (object.chart_id == chart_id || chart_id == -1)
                        && (type_filter == -1 || object.object_type == type_filter)
                })
                .map(|object| object.name.as_str())
                .collect();
            names.sort_unstable();
            if let Some(name) = names.get(position as usize) {
                return Ok(Value::String((*name).to_owned()));
            }
            interp.set_last_error(4202);
            Ok(Value::String(String::new()))
        }
        ObjectsTotal => {
            let (chart_id, type_filter) = parse_chart_filter(interp, args, span)?;
            if chart_id != -1 && chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(0));
            }
            let count = interp
                .chart
                .objects
                .iter()
                .filter(|object| {
                    (chart_id == -1 || object.chart_id == chart_id)
                        && (type_filter == -1 || object.object_type == type_filter)
                })
                .count() as i64;
            Ok(Value::Int(count))
        }
        ObjectsDeleteAll => {
            let mut chart_id = interp.host_ref().chart_id();
            let mut prefix: Option<String> = None;
            let mut type_filter: Option<i32> = None;
            let mut idx = 0usize;
            if let Some(first) = args.first() {
                match &first.value {
                    Value::String(text) => {
                        prefix = Some(text.clone());
                        idx = 1;
                    }
                    Value::Int(_) | Value::Uint(_) => {
                        chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
                        idx = 1;
                    }
                    _ => {}
                }
            }
            if let Some(arg) = args.get(idx)
                && let Value::String(text) = &arg.value
            {
                prefix = Some(text.clone());
                idx += 1;
            }
            if let Some(arg) = args.get(idx)
                && matches!(arg.value, Value::Int(_) | Value::Uint(_))
            {
                type_filter = Some(integer(args, idx, span)? as i32);
            }
            if chart_id != -1 && chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(0));
            }
            let mut removed_names = Vec::new();
            let mut keep = Vec::new();
            for object in interp.chart.objects.drain(..) {
                let chart_match = chart_id == -1 || object.chart_id == chart_id;
                let prefix_match = prefix
                    .as_deref()
                    .is_none_or(|value| object.name.starts_with(value));
                let type_match = type_filter.is_none_or(|value| object.object_type == value);
                if chart_match && prefix_match && type_match {
                    removed_names.push(object.name);
                } else {
                    keep.push(object);
                }
            }
            interp.chart.objects = keep;
            removed_names.sort_unstable();
            let count = removed_names.len() as i64;
            for name in removed_names {
                interp.push_output(RuntimeOutput::ChartObjectDeleted(name))?;
            }
            Ok(Value::Int(count))
        }
        ObjectMove => {
            let (chart_id, name, idx) = parse_chart_and_name(interp, args, span)?;
            let point_index = integer(args, idx, span)?;
            let time = integer(args, idx + 1, span)?;
            let price = number(args, idx + 2, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let Some(index) = find_object_index(interp, chart_id, &name) else {
                return Ok(Value::Bool(true));
            };
            let Some(object) = interp.chart.objects.get(index) else {
                return Ok(Value::Bool(true));
            };
            if point_index < 0
                || point_index >= i64::from(object_point_capacity(object.object_type))
            {
                return Ok(Value::Bool(true));
            }
            let modifier = point_index as i32;
            let Some(object) = interp.chart.objects.get_mut(index) else {
                return Ok(Value::Bool(true));
            };
            set_object_point(object, modifier, Some(time), Some(price));
            interp.push_output(RuntimeOutput::ChartObjectChanged(name))?;
            Ok(Value::Bool(true))
        }
        ObjectSetInteger => Ok(Value::Bool(set_object_property(
            interp,
            args,
            span,
            PropertyKind::Integer,
        )?)),
        ObjectSetDouble => Ok(Value::Bool(set_object_property(
            interp,
            args,
            span,
            PropertyKind::Double,
        )?)),
        ObjectSetString => Ok(Value::Bool(set_object_property(
            interp,
            args,
            span,
            PropertyKind::String,
        )?)),
        ObjectGetInteger => get_object_property(interp, args, span, PropertyKind::Integer),
        ObjectGetDouble => get_object_property(interp, args, span, PropertyKind::Double),
        ObjectGetString => get_object_property(interp, args, span, PropertyKind::String),
        ObjectGetTimeByValue => {
            let (chart_id, name, idx) = parse_chart_and_name(interp, args, span)?;
            let value = number(args, idx, span)?;
            let line_id = optional_integer(args, idx + 1, 0, span)? as i32;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Datetime(0));
            }
            let Some(object) = find_object_index(interp, chart_id, &name)
                .and_then(|index| interp.chart.objects.get(index))
            else {
                interp.set_last_error(4204);
                return Ok(Value::Datetime(0));
            };
            let Some(time) = object_time_by_value(interp, object, line_id, value) else {
                interp.set_last_error(4204);
                return Ok(Value::Datetime(0));
            };
            Ok(Value::Datetime(time))
        }
        ObjectGetValueByTime => {
            let (chart_id, name, idx) = parse_chart_and_name(interp, args, span)?;
            let time = integer(args, idx, span)?;
            let line_id = optional_integer(args, idx + 1, 0, span)? as i32;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Float(0.0));
            }
            let Some(object) = find_object_index(interp, chart_id, &name)
                .and_then(|index| interp.chart.objects.get(index))
            else {
                interp.set_last_error(4205);
                return Ok(Value::Float(0.0));
            };
            let Some(value) = object_value_by_time(interp, object, line_id, time) else {
                interp.set_last_error(4205);
                return Ok(Value::Float(0.0));
            };
            Ok(Value::Float(value))
        }
        ChartID => Ok(Value::Int(interp.host_ref().chart_id())),
        ChartSymbol => {
            let chart_id = if args.is_empty() {
                interp.host_ref().chart_id()
            } else {
                normalize_chart_id(interp, integer(args, 0, span)?)
            };
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::String(String::new()));
            }
            Ok(Value::String(interp.host_ref().symbol().to_owned()))
        }
        ChartPeriod => {
            let chart_id = if args.is_empty() {
                interp.host_ref().chart_id()
            } else {
                normalize_chart_id(interp, integer(args, 0, span)?)
            };
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(0));
            }
            Ok(Value::Int(i64::from(interp.host_ref().period())))
        }
        ChartWindowOnDropped | ChartXOnDropped | ChartYOnDropped => Ok(Value::Int(0)),
        ChartPriceOnDropped => Ok(Value::Float(0.0)),
        ChartTimeOnDropped => Ok(Value::Datetime(0)),
        ChartFirst => Ok(Value::Int(interp.host_ref().chart_id())),
        ChartNext => Ok(Value::Int(-1)),
        ChartRedraw => {
            let chart_id = if args.is_empty() {
                interp.host_ref().chart_id()
            } else {
                normalize_chart_id(interp, integer(args, 0, span)?)
            };
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Void);
            }
            interp.chart.redraws = interp.chart.redraws.saturating_add(1);
            interp.push_output(RuntimeOutput::ChartRedraw)?;
            Ok(Value::Void)
        }
        ChartWindowFind => {
            if args.len() != 2 {
                interp.set_last_error(4002);
                return Ok(Value::Int(-1));
            }
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(-1));
            }
            let name = string(args, 1, span)?;
            if let Some(window) = interp
                .chart
                .chart_indicators
                .iter()
                .find(|indicator| {
                    indicator.chart_id == chart_id && indicator.window > 0 && indicator.name == name
                })
                .map(|indicator| indicator.window)
            {
                Ok(Value::Int(i64::from(window)))
            } else {
                interp.set_last_error(4113);
                Ok(Value::Int(-1))
            }
        }
        ChartIndicatorsTotal => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(0));
            }
            let window = integer(args, 1, span)? as i32;
            let windows = chart_windows_total(interp, chart_id);
            if window < 0 || window >= windows {
                interp.set_last_error(4113);
                return Ok(Value::Int(0));
            }
            let total = interp
                .chart
                .chart_indicators
                .iter()
                .filter(|indicator| indicator.chart_id == chart_id && indicator.window == window)
                .count();
            Ok(Value::Int(total as i64))
        }
        ChartIndicatorName => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::String(String::new()));
            }
            let window = integer(args, 1, span)? as i32;
            let window_count = chart_windows_total(interp, chart_id);
            let index = integer(args, 2, span)?;
            let name = if (0..window_count).contains(&window) && index >= 0 {
                usize::try_from(index).ok().and_then(|index| {
                    interp
                        .chart
                        .chart_indicators
                        .iter()
                        .filter(|indicator| {
                            indicator.chart_id == chart_id && indicator.window == window
                        })
                        .nth(index)
                        .map(|indicator| indicator.name.clone())
                })
            } else {
                None
            };
            match name {
                Some(name) => Ok(Value::String(name)),
                None => {
                    interp.set_last_error(4116);
                    Ok(Value::String(String::new()))
                }
            }
        }
        ChartIndicatorGet => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(-1));
            }
            let window = integer(args, 1, span)? as i32;
            let name = string(args, 2, span)?;
            match interp
                .chart
                .chart_indicators
                .iter()
                .find(|indicator| {
                    indicator.chart_id == chart_id
                        && indicator.window == window
                        && indicator.name == name
                })
                .map(|indicator| indicator.handle)
            {
                Some(handle) => Ok(Value::Int(handle)),
                None => {
                    interp.set_last_error(4116);
                    Ok(Value::Int(-1))
                }
            }
        }
        ChartIndicatorAdd => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let window = integer(args, 1, span)? as i32;
            let windows = chart_windows_total(interp, chart_id);
            if window < 0 || window > windows {
                interp.set_last_error(4114);
                return Ok(Value::Bool(false));
            }
            let handle_id = integer(args, 2, span)?;
            let Some((symbol, period)) = interp
                .indicator
                .handles
                .get(&handle_id)
                .map(|handle| (handle.symbol.clone(), handle.period))
            else {
                interp.set_last_error(4807);
                return Ok(Value::Bool(false));
            };
            let host_symbol = interp.host_ref().symbol().to_owned();
            let chart_symbol = resolve_series_symbol(interp, &host_symbol);
            let chart_period = resolve_series_period(interp, interp.host_ref().period());
            if symbol != chart_symbol || period != chart_period {
                interp.set_last_error(4114);
                return Ok(Value::Bool(false));
            }
            if interp.chart.chart_indicators.iter().any(|indicator| {
                indicator.chart_id == chart_id
                    && indicator.window == window
                    && indicator.handle == handle_id
            }) {
                interp.set_last_error(4114);
                return Ok(Value::Bool(false));
            }
            let Some(name) = chart_indicator_name(interp, handle_id, window) else {
                interp.set_last_error(4807);
                return Ok(Value::Bool(false));
            };
            interp.chart.chart_indicators.push(ChartIndicator {
                chart_id,
                window,
                name,
                handle: handle_id,
            });
            Ok(Value::Bool(true))
        }
        ChartIndicatorDelete => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let window = integer(args, 1, span)? as i32;
            let name = string(args, 2, span)?;
            let position = interp.chart.chart_indicators.iter().position(|indicator| {
                indicator.chart_id == chart_id
                    && indicator.window == window
                    && indicator.name == name
            });
            match position {
                Some(position) => {
                    interp.chart.chart_indicators.remove(position);
                    Ok(Value::Bool(true))
                }
                None => {
                    interp.set_last_error(4115);
                    Ok(Value::Bool(false))
                }
            }
        }
        ChartSetInteger => {
            let (chart_id, property) = chart_property_head(interp, args, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let (modifier, value_index) = if args.len() >= 4 {
                (integer(args, 2, span)? as i32, 3)
            } else {
                (0, 2)
            };
            let value = integer(args, value_index, span)?;
            if chart_integer_set_error(property) {
                interp.set_last_error(4109);
                return Ok(Value::Bool(false));
            }
            if chart_integer_property_writable(property) {
                let stored_modifier = chart_property_storage_modifier(property, modifier);
                interp
                    .chart
                    .chart_integers
                    .insert((chart_id, property, stored_modifier), value);
            }
            Ok(Value::Bool(true))
        }
        ChartSetDouble => {
            let (chart_id, property) = chart_property_head(interp, args, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let (modifier, value_index) = if args.len() >= 4 {
                (integer(args, 2, span)? as i32, 3)
            } else {
                (0, 2)
            };
            let value = number(args, value_index, span)?;
            if chart_double_set_error(property) {
                interp.set_last_error(4109);
                return Ok(Value::Bool(false));
            }
            if chart_double_property_writable(property) {
                interp
                    .chart
                    .chart_doubles
                    .insert((chart_id, property, modifier), value);
            }
            Ok(Value::Bool(true))
        }
        ChartSetString => {
            let (chart_id, property) = chart_property_head(interp, args, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let (modifier, value_index) = if args.len() >= 4 {
                (integer(args, 2, span)? as i32, 3)
            } else {
                (0, 2)
            };
            let value = string(args, value_index, span)?;
            if chart_string_set_error(property) {
                interp.set_last_error(4109);
                return Ok(Value::Bool(false));
            }
            if property == 20 {
                interp
                    .chart
                    .chart_strings
                    .insert((chart_id, property, modifier), value);
            }
            Ok(Value::Bool(true))
        }
        ChartSetSymbolPeriod => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let symbol = string(args, 1, span)?;
            let period = resolve_series_period(interp, integer(args, 2, span)? as i32);
            let ok = interp
                .host_ref()
                .chart_set_symbol_period(chart_id, &symbol, period)
                .unwrap_or(false);
            Ok(Value::Bool(ok))
        }
        ChartTimePriceToXY => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            let sub_window = integer(args, 1, span)? as i32;
            let time = integer(args, 2, span)?;
            let price = number(args, 3, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            if !interp.host_ref().chart_has_window(chart_id, sub_window) {
                interp.set_last_error(4107);
                return Ok(Value::Bool(false));
            }
            let Some((x, y)) = interp
                .host_ref()
                .chart_time_price_to_xy(chart_id, sub_window, time, price)
            else {
                interp.set_last_error(4107);
                return Ok(Value::Bool(false));
            };
            *value_mut(args, 4, span)? = Value::Int(i64::from(x));
            *value_mut(args, 5, span)? = Value::Int(i64::from(y));
            Ok(Value::Bool(true))
        }
        ChartXYToTimePrice => {
            let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
            let x = integer(args, 1, span)? as i32;
            let y = integer(args, 2, span)? as i32;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Bool(false));
            }
            let Some((sub_window, time, price)) =
                interp.host_ref().chart_xy_to_time_price(chart_id, x, y)
            else {
                interp.set_last_error(4107);
                return Ok(Value::Bool(false));
            };
            *value_mut(args, 3, span)? = Value::Int(i64::from(sub_window));
            *value_mut(args, 4, span)? = Value::Datetime(time);
            *value_mut(args, 5, span)? = Value::Float(price);
            Ok(Value::Bool(true))
        }
        TextSetFont => {
            let name = string(args, 0, span)?;
            if name.is_empty() {
                return Ok(Value::Bool(false));
            }
            let size = integer(args, 1, span)? as i32;
            let flags = integer(args, 2, span)? as u32;
            let angle = optional_integer(args, 3, 0, span)? as i32;
            interp.chart.text_font = name;
            interp.chart.text_font_size = size;
            interp.chart.text_font_flags = flags;
            interp.chart.text_font_angle = angle;
            interp.chart.text_font_set = true;
            Ok(Value::Bool(true))
        }
        TextGetSize => {
            let text = string(args, 0, span)?;
            let Some((width, height)) = interp.host_ref().text_size(
                &text,
                &interp.chart.text_font,
                interp.chart.text_font_size,
                interp.chart.text_font_flags,
                interp.chart.text_font_angle,
            ) else {
                return Ok(Value::Bool(false));
            };
            *value_mut(args, 1, span)? = Value::Uint(u64::from(width));
            *value_mut(args, 2, span)? = Value::Uint(u64::from(height));
            Ok(Value::Bool(true))
        }
        ChartGetInteger => {
            let (chart_id, property) = chart_property_head(interp, args, span)?;
            let modifier = optional_integer(args, 2, 0, span)? as i32;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Int(0));
            }
            if !chart_integer_property_valid(property)
                || !chart_property_modifier_valid(property, modifier)
            {
                interp.set_last_error(4109);
                return Ok(Value::Int(0));
            }
            let stored_modifier = chart_property_storage_modifier(property, modifier);
            let metrics = interp.host_ref().chart_metrics();
            let mut value = if let Some(value) =
                interp
                    .chart
                    .chart_integers
                    .get(&(chart_id, property, stored_modifier))
            {
                *value
            } else {
                chart_default_integer(property, modifier, &metrics)
            };
            if property == 101 {
                value = i64::from(interp.chart.windows_total(chart_id, metrics.windows_total));
            }
            Ok(Value::Int(value))
        }
        ChartGetDouble => {
            let (chart_id, property) = chart_property_head(interp, args, span)?;
            let modifier = optional_integer(args, 2, 0, span)? as i32;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::Float(0.0));
            }
            if !chart_double_property_valid(property)
                || !chart_property_modifier_valid(property, modifier)
            {
                interp.set_last_error(4109);
                return Ok(Value::Float(0.0));
            }
            let stored_modifier = chart_property_storage_modifier(property, modifier);
            let value = if let Some(value) =
                interp
                    .chart
                    .chart_doubles
                    .get(&(chart_id, property, stored_modifier))
            {
                *value
            } else {
                let metrics = interp.host_ref().chart_metrics();
                chart_default_double(property, &metrics)
            };
            Ok(Value::Float(value))
        }
        ChartGetString => {
            let (chart_id, property) = chart_property_head(interp, args, span)?;
            if chart_id != interp.host_ref().chart_id() {
                interp.set_last_error(4101);
                return Ok(Value::String(String::new()));
            }
            if !chart_string_property_valid(property) {
                interp.set_last_error(4109);
                return Ok(Value::String(String::new()));
            }
            let value = if let Some(value) = interp
                .chart
                .chart_strings
                .get(&(chart_id, property, 0))
                .cloned()
            {
                value
            } else {
                let metrics = interp.host_ref().chart_metrics();
                chart_default_string(property, &metrics).to_owned()
            };
            Ok(Value::String(value))
        }

        // ------------------------------------------------------------------ common
        Print => {
            let mut line = String::new();
            for arg in args.iter() {
                line.push_str(&interp.value_to_string(&arg.value)?);
            }
            interp.push_output(RuntimeOutput::Print(line))?;
            Ok(Value::Void)
        }
        PrintFormat => {
            let format = string_units(args, 0, span)?;
            let values: Vec<Value> = args.iter().skip(1).map(|arg| arg.value.clone()).collect();
            let allowance = interp
                .limits
                .max_memory_bytes
                .saturating_sub(interp.budget.borrow().used())
                .saturating_sub(std::mem::size_of::<RuntimeOutput>());
            let line = format_mql_units(&format, &values, span, allowance)?;
            interp.push_output(RuntimeOutput::Print(units_to_lossy_string(&line)))?;
            Ok(Value::Void)
        }
        Comment => {
            let mut line = String::new();
            for arg in args.iter() {
                line.push_str(&interp.value_to_string(&arg.value)?);
            }
            interp.push_output(RuntimeOutput::Comment(line))?;
            Ok(Value::Void)
        }
        Alert => {
            let mut line = String::new();
            for arg in args.iter() {
                line.push_str(&interp.value_to_string(&arg.value)?);
            }
            interp.push_output(RuntimeOutput::Alert(line))?;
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

fn compare_sort(a: &Value, b: &Value) -> std::cmp::Ordering {
    if let (Some(x), Some(y)) = (value_string_units(a), value_string_units(b)) {
        return x.cmp(&y);
    }
    let x = a.as_f64().unwrap_or(0.0);
    let y = b.as_f64().unwrap_or(0.0);
    x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
}

fn time_result(args: &mut [CallArg], seconds: i64, span: Span) -> Result<Value, Diagnostic> {
    if !args.is_empty() {
        let fields = time_struct_values(seconds);
        *value_mut(args, 0, span)? = Value::Struct(BUILTIN_STRUCT_ID, fields);
    }
    Ok(Value::Datetime(seconds))
}

fn time_struct_values(seconds: i64) -> Vec<Value> {
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let base_days = days_from_civil(year, 1, 1);
    // Counted from 0, as MT5 does.
    let day_of_year = days - base_days;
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
    let mut current: i64 = 0;
    let mut has_digit = false;
    for ch in text.chars() {
        if let Some(digit) = ch.to_digit(10) {
            has_digit = true;
            current = current.saturating_mul(10).saturating_add(i64::from(digit));
        } else if has_digit {
            groups.push(current);
            current = 0;
            has_digit = false;
        }
    }
    if has_digit {
        groups.push(current);
    }
    groups
}

fn parse_digits_saturating(text: &str) -> i64 {
    let mut value: i64 = 0;
    for ch in text.chars() {
        let Some(digit) = ch.to_digit(10) else {
            break;
        };
        value = value.saturating_mul(10).saturating_add(i64::from(digit));
    }
    value
}

fn year_two_digit(value: i64, compact: bool) -> i64 {
    if value < 100 {
        if value < 70 {
            if compact {
                2000 + value
            } else if value == 0 {
                2001
            } else {
                2000 + value
            }
        } else {
            1900 + value
        }
    } else {
        value
    }
}

/// Normalizes date fields through calendar arithmetic. `final_limit` reproduces compact
/// parsing returning 0 when the normalized result leaves MT5's supported year range.
fn normalize_date(
    year: i64,
    month: i64,
    day: i64,
    clamp_month_day: bool,
    initial_clamp: bool,
    final_limit: bool,
    compact_zero_fallback: Option<(i64, i64)>,
) -> Option<i64> {
    let mut year = if initial_clamp {
        year.clamp(1970, 3000)
    } else {
        year
    };
    let mut month = month;
    let mut day = day;
    if let Some((fallback_month, fallback_day)) = compact_zero_fallback {
        if month == 0 {
            month = fallback_month;
        }
        if day == 0 {
            day = fallback_day;
        }
    }
    if clamp_month_day {
        const LIMIT: i64 = 1_000_000_000;
        month = month.clamp(1, LIMIT);
        day = day.clamp(1, LIMIT);
    }
    let month_zero = month.saturating_sub(1);
    let year_extra = month_zero.div_euclid(12);
    let normalized_month = month_zero.rem_euclid(12) + 1;
    year = year.saturating_add(year_extra);
    let days = days_from_civil(year, normalized_month, 1).saturating_add(day.saturating_sub(1));
    if final_limit {
        let (normalized_year, _, _) = civil_from_days(days);
        if normalized_year > 3000 {
            return None;
        }
    }
    Some(days)
}

fn parse_date_token(token: &str, fallback: (i64, i64, i64)) -> (i64, i64, i64, bool) {
    if token.chars().all(|ch| ch.is_ascii_digit()) && token.len() >= 7 {
        let a = parse_digits_saturating(token.get(..4).unwrap_or(""));
        let b = parse_digits_saturating(token.get(4..6).unwrap_or(""));
        let c = parse_digits_saturating(token.get(6..).unwrap_or(""));
        if a > 1900 {
            return (a, b, c, false);
        }
        return (year_two_digit(c, true), b, a, false);
    }
    let numbers = parse_number_groups(token);
    match numbers.as_slice() {
        [a, b, c, ..] => {
            if *a > 1900 {
                (*a, *b, *c, false)
            } else {
                (year_two_digit(*c, false), *b, *a, false)
            }
        }
        [a, b] => {
            if *a > 1900 {
                (*a, *b, 1, false)
            } else if *b > 1900 {
                (*b, *a, 1, false)
            } else {
                // Day.month without a year keeps the current local time of day.
                (fallback.0, *b, *a, true)
            }
        }
        [a] => (*a, fallback.1, fallback.2, false),
        _ => (fallback.0, fallback.1, fallback.2, false),
    }
}

fn parse_colon_time(token: &str) -> (i64, i64, i64) {
    let mut values = [0i64; 3];
    let mut seen = 0usize;
    for (index, raw_part) in token.split(':').enumerate().take(3) {
        let mut part = raw_part.trim();
        if index == 0
            && let Some(rest) = part.strip_prefix('-')
        {
            part = rest;
        }
        if part.is_empty() {
            if index == 0 {
                return (0, 0, 0);
            }
            break;
        }
        let Some(value) = parse_digits_prefix(part) else {
            if index == 0 {
                return (0, 0, 0);
            }
            break;
        };
        if let Some(slot) = values.get_mut(index) {
            *slot = value;
        }
        seen = index + 1;
    }
    if seen == 0 {
        return (0, 0, 0);
    }
    (
        values[0].clamp(0, 23),
        values[1].clamp(0, 59),
        values[2].clamp(0, 59),
    )
}

fn parse_digits_prefix(text: &str) -> Option<i64> {
    let mut value = 0i64;
    let mut found = false;
    for ch in text.chars() {
        let Some(digit) = ch.to_digit(10) else {
            break;
        };
        found = true;
        value = value.saturating_mul(10).saturating_add(i64::from(digit));
    }
    found.then_some(value)
}

/// Parses a colon-less time token after a date token. Six-digit values keep their leading
/// zeroes as `HHMMSS`; shorter values drop leading zeroes before choosing the layout; longer
/// values use the trailing six digits, as measured.
fn parse_time_digits_after_date(digits: &str) -> (i64, i64, i64) {
    let (hour, minute, second) = if digits.len() == 6 {
        (
            parse_digits_saturating(digits.get(0..2).unwrap_or("")),
            parse_digits_saturating(digits.get(2..4).unwrap_or("")),
            parse_digits_saturating(digits.get(4..6).unwrap_or("")),
        )
    } else if digits.len() > 6 {
        let tail = digits.get(digits.len() - 6..).unwrap_or("");
        (
            parse_digits_saturating(tail.get(0..2).unwrap_or("")),
            parse_digits_saturating(tail.get(2..4).unwrap_or("")),
            parse_digits_saturating(tail.get(4..6).unwrap_or("")),
        )
    } else {
        let stripped = digits.trim_start_matches('0');
        let digits = if stripped.is_empty() { "0" } else { stripped };
        match digits.len() {
            1 | 2 => (parse_digits_saturating(digits), 0, 0),
            3 => (
                parse_digits_saturating(digits.get(0..1).unwrap_or("")),
                parse_digits_saturating(digits.get(1..3).unwrap_or("")),
                0,
            ),
            4 => (
                parse_digits_saturating(digits.get(0..2).unwrap_or("")),
                parse_digits_saturating(digits.get(2..4).unwrap_or("")),
                0,
            ),
            _ => (
                parse_digits_saturating(digits.get(0..1).unwrap_or("")),
                parse_digits_saturating(digits.get(1..3).unwrap_or("")),
                parse_digits_saturating(digits.get(3..5).unwrap_or("")),
            ),
        }
    };
    (hour.clamp(0, 23), minute.clamp(0, 59), second.clamp(0, 59))
}

fn parse_time_candidate(token: &str) -> Option<(i64, i64, i64)> {
    let token = token.trim();
    if token.is_empty() {
        return None;
    }
    if token.contains(':') {
        return Some(parse_colon_time(token));
    }
    let first = token.chars().next()?;
    if first == '+' || first == '-' {
        return None;
    }
    if !first.is_ascii_digit() {
        return None;
    }
    if token.chars().all(|ch| ch.is_ascii_digit()) {
        return Some(parse_time_digits_after_date(token));
    }
    let last = parse_number_groups(token).last().copied()?;
    Some((last.clamp(0, 23), 0, 0))
}

fn parse_time_only_compact(digits: &str) -> (i64, i64, i64) {
    let (hour, minute, second) = match digits.len() {
        0 | 1 => (parse_digits_saturating(digits), 0, 0),
        2 => (parse_digits_saturating(digits), 0, 0),
        3 => (
            parse_digits_saturating(digits.get(0..1).unwrap_or("")),
            parse_digits_saturating(digits.get(1..3).unwrap_or("")),
            0,
        ),
        4 => (
            parse_digits_saturating(digits.get(0..2).unwrap_or("")),
            parse_digits_saturating(digits.get(2..4).unwrap_or("")),
            0,
        ),
        5 => (
            parse_digits_saturating(digits.get(0..1).unwrap_or("")),
            parse_digits_saturating(digits.get(1..3).unwrap_or("")),
            parse_digits_saturating(digits.get(3..5).unwrap_or("")),
        ),
        _ => (
            parse_digits_saturating(digits.get(0..2).unwrap_or("")),
            parse_digits_saturating(digits.get(2..4).unwrap_or("")),
            parse_digits_saturating(digits.get(4..6).unwrap_or("")),
        ),
    };
    (hour.clamp(0, 23), minute.clamp(0, 59), second.clamp(0, 59))
}

enum CompactParse {
    Time(i64, i64, i64),
    Now,
    Date(Option<i64>),
}

fn parse_compact_number(value: i64, now_secs: i64) -> CompactParse {
    let digits = value.to_string();
    if digits.len() <= 6 {
        if value == 0 {
            return CompactParse::Time(1, 0, 0);
        }
        let (hour, minute, second) = parse_time_only_compact(&digits);
        return CompactParse::Time(hour, minute, second);
    }
    let (current_year, current_month, current_day) = civil_from_days(now_secs.div_euclid(86_400));
    let _ = current_year;
    let fallback_month_day = (current_month, current_day);
    if digits.len() == 7 {
        let a = parse_digits_saturating(digits.get(0..4).unwrap_or(""));
        let b = parse_digits_saturating(digits.get(4..6).unwrap_or(""));
        let c = parse_digits_saturating(digits.get(6..).unwrap_or(""));
        if a <= 1900 {
            return CompactParse::Now;
        }
        return CompactParse::Date(normalize_date(
            a,
            b,
            c,
            false,
            true,
            true,
            Some(fallback_month_day),
        ));
    }
    let a = parse_digits_saturating(digits.get(0..4).unwrap_or(""));
    let b = parse_digits_saturating(digits.get(4..6).unwrap_or(""));
    let c = parse_digits_saturating(digits.get(6..).unwrap_or(""));
    if a > 1900 {
        CompactParse::Date(normalize_date(
            a,
            b,
            c,
            false,
            true,
            true,
            Some(fallback_month_day),
        ))
    } else {
        CompactParse::Date(normalize_date(
            year_two_digit(c, true),
            b,
            a,
            false,
            true,
            true,
            Some(fallback_month_day),
        ))
    }
}

fn parse_all_digits_clamped_i32(text: &str) -> i64 {
    let max = i64::from(i32::MAX);
    let mut value: i64 = 0;
    for ch in text.chars() {
        let Some(digit) = ch.to_digit(10) else {
            break;
        };
        let digit = i64::from(digit);
        if value > (max - digit) / 10 {
            return max;
        }
        value = value * 10 + digit;
    }
    value
}

/// Parses MQL `StringToTime` forms into a wall-clock epoch. Time-only input uses the calendar
/// date of `now_secs` (callers pass local wall-clock seconds), and non-empty unparseable input
/// falls back to that date's midnight, as measured. Empty input is 0.
pub(crate) fn parse_datetime(text: &str, now_secs: i64) -> i64 {
    if text.is_empty() {
        return 0;
    }
    let trimmed = text.trim();
    let (current_year, current_month, current_day) = civil_from_days(now_secs.div_euclid(86_400));
    let fallback = (current_year, current_month, current_day);
    let local_midnight = days_from_civil(current_year, current_month, current_day) * 86_400;
    if trimmed.is_empty() {
        return local_midnight;
    }
    let first = trimmed.chars().next().unwrap_or('\0');
    if !first.is_ascii_digit() && first != ':' {
        return local_midnight;
    }
    if trimmed.chars().all(|ch| ch.is_ascii_digit()) {
        let value = parse_all_digits_clamped_i32(trimmed);
        return match parse_compact_number(value, now_secs) {
            CompactParse::Now => now_secs,
            CompactParse::Time(hour, minute, second) => {
                local_midnight + hour * 3600 + minute * 60 + second
            }
            CompactParse::Date(Some(days)) => days * 86_400,
            CompactParse::Date(None) => 0,
        };
    }
    if first == ':' {
        let (hour, minute, second) = parse_colon_time(trimmed);
        return local_midnight + hour * 3600 + minute * 60 + second;
    }
    if trimmed.chars().any(char::is_whitespace) {
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        let first_token = parts.first().copied().unwrap_or("");
        if first_token.contains('.') || first_token.contains('/') || first_token.contains('-') {
            let ws_index = trimmed
                .char_indices()
                .find_map(|(index, ch)| ch.is_whitespace().then_some(index))
                .unwrap_or(trimmed.len());
            let date_part = trimmed.get(..ws_index).unwrap_or("");
            let rest = trimmed.get(ws_index..).unwrap_or("").trim();
            let (year, month, day, _) = parse_date_token(date_part, fallback);
            let days = normalize_date(year, month, day, true, true, false, None).unwrap_or(0);
            let mut time_values = (0, 0, 0);
            let rest_first = rest.chars().next();
            if let Some(ch) = rest_first
                && (ch.is_ascii_digit() || ch == ':' || (ch == '-' && rest.contains(':')))
                && let Some(values) = parse_time_candidate(rest)
            {
                time_values = values;
            }
            let (hour, minute, second) = time_values;
            return days * 86_400 + hour * 3600 + minute * 60 + second;
        }
        let mut tokens: Vec<&str> = Vec::new();
        for token in &parts {
            if token.chars().any(|ch| ch.is_ascii_digit())
                || token.contains(':')
                || token.starts_with('-')
                || token.starts_with('+')
            {
                tokens.push(token);
            } else {
                break;
            }
        }
        if tokens.is_empty() {
            return local_midnight;
        }
        if let Some(colon_index) = tokens.iter().position(|token| token.contains(':')) {
            if colon_index == 1
                && tokens.len() == 2
                && tokens.first().is_some_and(|token| token.len() <= 2)
            {
                let joined = tokens.join(" ");
                let (hour, minute, second) = parse_colon_time(&joined);
                return local_midnight + hour * 3600 + minute * 60 + second;
            }
            let date_text = tokens
                .get(..colon_index)
                .map(|slice| slice.join(" "))
                .unwrap_or_default();
            let time_text = tokens
                .get(colon_index..)
                .map(|slice| slice.join(" "))
                .unwrap_or_default();
            let days = if date_text.is_empty() {
                days_from_civil(current_year, current_month, current_day)
            } else {
                let (year, month, day, _) = parse_date_token(&date_text, fallback);
                normalize_date(year, month, day, true, true, false, None).unwrap_or(0)
            };
            let (hour, minute, second) = parse_colon_time(&time_text);
            return days * 86_400 + hour * 3600 + minute * 60 + second;
        }
        if tokens.len() == 1 {
            return local_midnight;
        }
        let last_index = tokens.len().saturating_sub(1);
        let date_text = tokens
            .get(..last_index)
            .map(|slice| slice.join(" "))
            .unwrap_or_default();
        let time_token = tokens.get(last_index).copied().unwrap_or("");
        let (year, month, day, _) = parse_date_token(&date_text, fallback);
        let days = normalize_date(year, month, day, true, true, false, None).unwrap_or(0);
        let (hour, minute, second) = parse_time_candidate(time_token).unwrap_or((0, 0, 0));
        return days * 86_400 + hour * 3600 + minute * 60 + second;
    }
    let digit_end = trimmed
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(trimmed.len());
    if digit_end < trimmed.len() {
        let next = trimmed[digit_end..].chars().next().unwrap_or('\0');
        if next == ':' {
            if trimmed == "0:" {
                return local_midnight + 3600;
            }
            let (hour, minute, second) = parse_colon_time(trimmed);
            return local_midnight + hour * 3600 + minute * 60 + second;
        }
        if matches!(next, '.' | '/' | '-') {
            let mut date_end = digit_end;
            while let Some(ch) = trimmed[date_end..].chars().next() {
                if ch.is_ascii_digit() || matches!(ch, '.' | '/' | '-') {
                    date_end += ch.len_utf8();
                } else {
                    break;
                }
            }
            let date_text = trimmed.get(..date_end).unwrap_or("");
            if date_text.contains("..") {
                let lead = trimmed.get(..digit_end).unwrap_or("");
                let (hour, minute, second) = parse_time_digits_after_date(lead);
                return local_midnight + hour * 3600 + minute * 60 + second;
            }
            let (year, month, day, keep_time) = parse_date_token(date_text, fallback);
            let days = normalize_date(year, month, day, true, true, false, None).unwrap_or(0);
            if keep_time {
                return days * 86_400 + now_secs.rem_euclid(86_400);
            }
            return days * 86_400;
        }
        if digit_end > 0 {
            let lead = trimmed.get(..digit_end).unwrap_or("");
            let (hour, minute, second) = parse_time_digits_after_date(lead);
            return local_midnight + hour * 3600 + minute * 60 + second;
        }
    }
    local_midnight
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

fn special_float_word(nan: bool, uppercase: bool, indefinite: bool) -> &'static str {
    if nan {
        if indefinite {
            if uppercase { "NAN(IND)" } else { "nan(ind)" }
        } else if uppercase {
            "NAN"
        } else {
            "nan"
        }
    } else if uppercase {
        "INF"
    } else {
        "inf"
    }
}

fn format_general_float(value: f64, precision: usize, uppercase: bool, alternate: bool) -> String {
    let precision = if precision == 0 { 1 } else { precision };
    if value == 0.0 {
        return if alternate {
            format!("0.{}", "0".repeat(precision.saturating_sub(1)))
        } else {
            "0".to_owned()
        };
    }
    let scientific = format!("{:.*e}", precision.saturating_sub(1), value);
    let Some((mantissa, exponent_text)) = scientific.split_once('e') else {
        return scientific;
    };
    let digits: String = mantissa.chars().filter(|ch| *ch != '.').collect();
    let exponent = exponent_text.parse::<i32>().unwrap_or(0);
    if exponent < -4 || exponent >= precision as i32 {
        let trimmed = if alternate {
            digits.as_str()
        } else {
            digits.trim_end_matches('0')
        };
        let mut chars = trimmed.chars();
        let first = chars.next().unwrap_or('0');
        let rest: String = chars.collect();
        let mantissa_out = if rest.is_empty() {
            if alternate {
                format!("{first}.")
            } else {
                first.to_string()
            }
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
            let fraction = if alternate {
                fraction
            } else {
                fraction.trim_end_matches('0')
            };
            if fraction.is_empty() {
                if alternate {
                    format!("{whole}.")
                } else {
                    whole.to_owned()
                }
            } else {
                format!("{whole}.{fraction}")
            }
        } else if alternate {
            format!("{raw}.")
        } else {
            raw
        }
    }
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

fn format_limit_error(span: Span, limit: usize) -> Diagnostic {
    runtime_error(
        Code::RuntimeLimitExceeded,
        span,
        format!("memory limit of {limit} bytes exceeded while formatting output"),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FormatLength {
    None,
    Short,
    Long,
    LongLong,
    I32,
    I64,
}

impl FormatLength {
    fn bits(self) -> u32 {
        match self {
            Self::Short => 16,
            Self::LongLong | Self::I64 => 64,
            Self::None | Self::Long | Self::I32 => 32,
        }
    }
}

/// Deterministic surrogate for the address MT5 exposes through a string argument's raw slot
/// bits. Keeping it in the user-pointer range makes `%f`/`%e` see a small subnormal double, as
/// MT5's heap addresses do, while keeping `%p`/`%d`/`%c` reproducible.
fn string_pointer_bits(text: &str) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash & 0x0000_7FFF_FFFF_FFFF
}

/// The raw 64-bit argument slot MT5's formatter reads regardless of the requested specifier.
fn argument_bits(value: Option<&Value>) -> u64 {
    match value {
        Some(Value::Int(number)) => *number as u64,
        Some(Value::Uint(number)) => *number,
        Some(Value::Float(number)) => number.to_bits(),
        Some(Value::Bool(flag)) => u64::from(*flag),
        Some(Value::Color(color)) => u64::from(*color),
        Some(Value::Datetime(time)) => *time as u64,
        Some(Value::Function(id)) => u64::from(*id),
        Some(Value::String(text)) => string_pointer_bits(text),
        Some(Value::StringUtf16(units)) => string_pointer_bits(&units_to_lossy_string(units)),
        _ => 0,
    }
}

fn float_argument(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Float(number)) => *number,
        Some(Value::Int(number)) => *number as f64,
        // MT5 converts the signed 64-bit slot, so a `ulong` above `LONG_MAX` prints negative.
        Some(Value::Uint(number)) => (*number as i64) as f64,
        Some(Value::Bool(flag)) => {
            if *flag {
                1.0
            } else {
                0.0
            }
        }
        Some(Value::Color(color)) => f64::from(*color),
        Some(Value::Datetime(time)) => *time as f64,
        Some(Value::String(text)) => f64::from_bits(string_pointer_bits(text)),
        Some(Value::StringUtf16(units)) => {
            f64::from_bits(string_pointer_bits(&units_to_lossy_string(units)))
        }
        Some(Value::Function(id)) => f64::from_bits(u64::from(*id)),
        _ => 0.0,
    }
}

fn format_integer(bits: u32, raw: i128, signed: bool) -> (i64, u64) {
    let signed = if signed {
        fit_signed(raw, bits)
    } else {
        fit_unsigned(raw, bits) as i64
    };
    let unsigned = fit_unsigned(raw, bits);
    (signed, unsigned)
}

fn push_format_units(
    out: &mut Vec<u16>,
    units: &[u16],
    max_bytes: usize,
    span: Span,
) -> Result<(), Diagnostic> {
    if out.len().saturating_add(units.len()) > max_bytes {
        return Err(format_limit_error(span, max_bytes));
    }
    out.extend_from_slice(units);
    Ok(())
}

fn pad_units(prefix: &str, body: &[u16], width: usize, left: bool, zero: bool) -> Vec<u16> {
    let prefix = units_of_text(prefix);
    let len = prefix.len().saturating_add(body.len());
    if len >= width {
        let mut out = prefix;
        out.extend_from_slice(body);
        return out;
    }
    let pad = width - len;
    let mut out = Vec::with_capacity(width);
    if left {
        out.extend_from_slice(&prefix);
        out.extend_from_slice(body);
        out.extend(std::iter::repeat_n(u16::from(b' '), pad));
    } else if zero {
        out.extend_from_slice(&prefix);
        out.extend(std::iter::repeat_n(u16::from(b'0'), pad));
        out.extend_from_slice(body);
    } else {
        out.extend(std::iter::repeat_n(u16::from(b' '), pad));
        out.extend_from_slice(&prefix);
        out.extend_from_slice(body);
    }
    out
}

pub(crate) fn format_mql_units(
    format_units: &[u16],
    args: &[Value],
    span: Span,
    max_bytes: usize,
) -> Result<Vec<u16>, Diagnostic> {
    let format = units_to_lossy_string(format_units);
    let chars: Vec<char> = format.chars().collect();
    let mut out: Vec<u16> = Vec::new();
    let mut index = 0usize;
    let mut arg_index = 0usize;
    while let Some(ch) = chars.get(index).copied() {
        index += 1;
        if ch != '%' {
            let mut literal = [0u16; 2];
            let units = ch.encode_utf16(&mut literal);
            push_format_units(&mut out, units, max_bytes, span)?;
            continue;
        }
        let body_start = index;
        let Some(spec_start) = chars.get(index).copied() else {
            push_format_units(&mut out, &units_of_text("%"), max_bytes, span)?;
            break;
        };
        if spec_start == '%' {
            push_format_units(&mut out, &[u16::from(b'%')], max_bytes, span)?;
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
        let modifier_start = index;
        let mut length = FormatLength::None;
        match chars.get(index).copied() {
            Some('l') => {
                index += 1;
                if chars.get(index) == Some(&'l') {
                    index += 1;
                    length = FormatLength::LongLong;
                } else {
                    length = FormatLength::Long;
                }
            }
            Some('I') => {
                index += 1;
                if chars.get(index) == Some(&'6') && chars.get(index + 1) == Some(&'4') {
                    index += 2;
                    length = FormatLength::I64;
                } else if chars.get(index) == Some(&'3') && chars.get(index + 1) == Some(&'2') {
                    index += 2;
                    length = FormatLength::I32;
                } else {
                    length = FormatLength::I64;
                }
            }
            Some('h') => {
                index += 1;
                if chars.get(index) == Some(&'h') {
                    index = modifier_start;
                } else {
                    length = FormatLength::Short;
                }
            }
            _ => {}
        }
        let Some(kind) = chars.get(index).copied() else {
            push_format_units(&mut out, &[u16::from(b' ')], max_bytes, span)?;
            index = body_start;
            continue;
        };
        let valid = match kind {
            'd' | 'i' | 'u' | 'o' | 'x' | 'X' => true,
            'f' | 'e' | 'E' | 'g' | 'G' => {
                matches!(
                    length,
                    FormatLength::None | FormatLength::Long | FormatLength::LongLong
                )
            }
            's' | 'c' => !matches!(length, FormatLength::Short),
            'p' => length == FormatLength::None,
            _ => false,
        };
        if !valid {
            push_format_units(&mut out, &[u16::from(b' ')], max_bytes, span)?;
            index = body_start;
            continue;
        }
        index += 1;
        let value = args.get(arg_index);
        let width_value = width.parse::<usize>().unwrap_or(0);
        let remaining = max_bytes.saturating_sub(out.len());
        if width_value > remaining {
            return Err(format_limit_error(span, max_bytes));
        }
        if let Some(p) = precision
            && p > remaining.min(usize::from(u16::MAX))
        {
            return Err(format_limit_error(span, max_bytes));
        }
        let rendered_units: Vec<u16> = match kind {
            'd' | 'i' => {
                let raw = i128::from(argument_bits(value));
                let (number, _) = format_integer(length.bits(), raw, true);
                let negative = number < 0;
                let magnitude = number.unsigned_abs().to_string();
                let digits = if precision == Some(0) && number == 0 {
                    String::new()
                } else {
                    match precision {
                        Some(p) if magnitude.len() < p => {
                            format!("{}{magnitude}", "0".repeat(p - magnitude.len()))
                        }
                        _ => magnitude,
                    }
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
                units_of_text(&pad_formatted(
                    sign,
                    &digits,
                    width_value,
                    left,
                    zero && !left,
                ))
            }
            'u' | 'x' | 'X' | 'o' => {
                let raw = i128::from(argument_bits(value));
                let (_, number) = format_integer(length.bits(), raw, false);
                let raw = match kind {
                    'u' => number.to_string(),
                    'o' => format!("{number:o}"),
                    'x' => format!("{number:x}"),
                    'X' => format!("{number:X}"),
                    _ => String::new(),
                };
                let digits = if precision == Some(0) && number == 0 {
                    String::new()
                } else {
                    match precision {
                        Some(p) if raw.len() < p => format!("{}{raw}", "0".repeat(p - raw.len())),
                        _ => raw,
                    }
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
                units_of_text(&pad_formatted(
                    prefix,
                    &digits,
                    width_value,
                    left,
                    zero && !left,
                ))
            }
            'c' => {
                let unit = (argument_bits(value) & 0xFFFF) as u16;
                pad_units("", &[unit], width_value, left, false)
            }
            's' => {
                let mut units = match value {
                    Some(Value::String(_) | Value::StringUtf16(_)) => {
                        value_string_units(value.unwrap_or(&Value::Void)).unwrap_or_default()
                    }
                    Some(Value::Null | Value::Void) | None => Vec::new(),
                    Some(_) => units_of_text("(non-string passed)"),
                };
                if precision.is_none() && units.len() > remaining {
                    return Err(format_limit_error(span, max_bytes));
                }
                if let Some(p) = precision {
                    units.truncate(p);
                }
                pad_units("", &units, width_value, left, false)
            }
            'p' => {
                let bits = argument_bits(value);
                let text = format!("{bits:016X}");
                units_of_text(&pad_formatted("", &text, width_value, left, zero && !left))
            }
            'f' | 'e' | 'E' | 'g' | 'G' => {
                let number = float_argument(value);
                let uppercase = matches!(kind, 'E' | 'G');
                let special = number.is_nan() || number.is_infinite();
                let negative = number.is_sign_negative();
                let magnitude = number.abs();
                let rendered = if special {
                    let word =
                        special_float_word(number.is_nan(), uppercase, is_indefinite_nan(number));
                    let sign = if negative {
                        "-"
                    } else if plus {
                        "+"
                    } else if space {
                        " "
                    } else {
                        ""
                    };
                    let body = if alternate && precision == Some(0) && kind == 'f' {
                        if negative {
                            format!(".{word}")
                        } else {
                            let mut text = word.to_owned();
                            if text.chars().count() > 1 {
                                text.insert(1, '.');
                            }
                            text
                        }
                    } else {
                        word.to_owned()
                    };
                    pad_formatted(sign, &body, width_value, left, false)
                } else {
                    let body = match kind {
                        'f' => {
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
                            let raw = if alternate && p == 0 {
                                if let Some(split) = raw.find('e') {
                                    let (mantissa, exponent) = raw.split_at(split);
                                    format!("{mantissa}.{exponent}")
                                } else {
                                    raw
                                }
                            } else {
                                raw
                            };
                            let patched = patch_exponent(&raw);
                            if uppercase {
                                patched.replace('e', "E")
                            } else {
                                patched
                            }
                        }
                        _ => format_general_float(
                            magnitude,
                            precision.unwrap_or(6),
                            uppercase,
                            alternate,
                        ),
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
                    pad_formatted(sign, &body, width_value, left, zero && !left)
                };
                units_of_text(&rendered)
            }
            _ => Vec::new(),
        };
        arg_index += 1;
        push_format_units(&mut out, &rendered_units, max_bytes, span)?;
    }
    Ok(out)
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
    text: &mut Vec<u16>,
    args: &mut [CallArg],
    span: Span,
) -> Result<Value, Diagnostic> {
    use StringMethodId::*;
    let int_at = |args: &[CallArg], index: usize, default: i64| -> i64 {
        args.get(index)
            .and_then(|arg| arg.value.as_i64())
            .unwrap_or(default)
    };
    Ok(match method {
        Length => Value::Uint(text.len() as u64),
        Substr => {
            let start = int_at(args, 0, 0);
            let length = int_at(args, 1, -1);
            string_from_units(utf16_substr(text, start, length))
        }
        Find => {
            let needle = args
                .first()
                .map_or_else(Vec::new, |arg| value_units(&arg.value));
            let start = int_at(args, 1, 0).max(0);
            interp.charge_work(text.len().max(needle.len()).max(1) as u64, span)?;
            Value::Int(utf16_find(text, &needle, start))
        }
        Replace => {
            let find = args
                .first()
                .map_or_else(Vec::new, |arg| value_units(&arg.value));
            let replacement = args
                .get(1)
                .map_or_else(Vec::new, |arg| value_units(&arg.value));
            if find.is_empty() {
                Value::Int(0)
            } else {
                let count = utf16_count(text, &find);
                let new_len = text
                    .len()
                    .saturating_sub(count.saturating_mul(find.len()))
                    .saturating_add(count.saturating_mul(replacement.len()));
                let old_bytes = text.len().saturating_mul(2);
                let new_bytes = new_len.saturating_mul(2);
                if !interp.memory_fits_replacement(old_bytes, new_bytes) {
                    interp.set_last_error(4004);
                    return Ok(Value::Int(-1));
                }
                interp.charge_work(old_bytes.saturating_add(new_bytes).max(1) as u64, span)?;
                utf16_replace(text, &find, &replacement);
                Value::Int(count as i64)
            }
        }
        Split => {
            let separator = args
                .first()
                .map_or_else(Vec::new, |arg| separator_units(&arg.value));
            interp.charge_work(text.len().max(1) as u64, span)?;
            let parts = utf16_split(text, &separator);
            let part_count = parts.len();
            let new_bytes = part_count
                .saturating_mul(std::mem::size_of::<Value>())
                .saturating_add(text.len());
            let old_bytes = args.get(1).map(|arg| value_bytes(&arg.value)).unwrap_or(0);
            if !interp.memory_fits_replacement(old_bytes, new_bytes) {
                interp.set_last_error(4004);
                return Ok(Value::Int(0));
            }
            let values: Vec<Value> = parts.into_iter().map(string_from_units).collect();
            let count = values.len() as i64;
            if let Some(target) = args.get_mut(1) {
                set_array_value(&mut target.value, values);
            }
            Value::Int(count)
        }
        TrimLeft => {
            let removed = trim_left_units(text);
            let trimmed = text.get(removed..).unwrap_or(&[]).to_vec();
            *text = trimmed;
            Value::Uint(removed as u64)
        }
        TrimRight => {
            let removed = trim_right_units(text);
            let keep = text.len().saturating_sub(removed);
            let trimmed = text.get(..keep).unwrap_or(&[]).to_vec();
            *text = trimmed;
            Value::Uint(removed as u64)
        }
        Init => {
            let count = int_at(args, 0, 0).max(0) as usize;
            let code = (int_at(args, 1, 0) & 0xFFFF) as u16;
            let needed = count;
            if count > 10_000_000
                || needed > interp.limits.max_memory_bytes
                || !interp.memory_fits_replacement(text.len(), needed)
            {
                interp.set_last_error(4004);
                return Ok(Value::Bool(false));
            }
            interp.charge_work(count.max(1) as u64, span)?;
            *text = if code == 0 {
                Vec::new()
            } else {
                vec![code; count]
            };
            Value::Bool(true)
        }
        Fill => {
            let code = (int_at(args, 0, 0) & 0xFFFF) as u16;
            let count = text.len();
            let old_bytes = text.len();
            let new_bytes = if code == 0 { 0 } else { count };
            if new_bytes > interp.limits.max_memory_bytes
                || !interp.memory_fits_replacement(old_bytes, new_bytes)
            {
                interp.set_last_error(4004);
                return Ok(Value::Bool(false));
            }
            interp.charge_work(count.max(1) as u64, span)?;
            *text = if code == 0 {
                Vec::new()
            } else {
                vec![code; count]
            };
            Value::Bool(true)
        }
        Reserve => {
            let _size = int_at(args, 0, 0);
            Value::Bool(true)
        }
        Compare => {
            let other = args
                .first()
                .map_or_else(Vec::new, |arg| value_units(&arg.value));
            let case_sensitive = args.get(1).map(|arg| arg.value.truthy()).unwrap_or(true);
            Value::Int(match compare_mql_strings(text, &other, case_sensitive) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            })
        }
    })
}

fn level_at(
    metadata: &mut crate::indicator::IndicatorMetadata,
    index: i64,
) -> Option<&mut crate::indicator::IndicatorLevel> {
    let index = usize::try_from(index).ok()?;
    metadata.levels.get_mut(index)
}

struct IndicatorParamValue {
    kind: i32,
    integer: i64,
    double: f64,
    string: String,
}

fn param_int(kind: i32, value: i64) -> IndicatorParamValue {
    IndicatorParamValue {
        kind,
        integer: value,
        double: 0.0,
        string: String::new(),
    }
}

fn param_double(kind: i32, value: f64) -> IndicatorParamValue {
    IndicatorParamValue {
        kind,
        integer: 0,
        double: value,
        string: String::new(),
    }
}

fn param_string(value: String) -> IndicatorParamValue {
    IndicatorParamValue {
        kind: 14,
        integer: 0,
        double: 0.0,
        string: value,
    }
}

fn param_to_value(param: IndicatorParamValue) -> Value {
    Value::Struct(
        BUILTIN_STRUCT_ID,
        vec![
            Value::Int(i64::from(param.kind)),
            Value::Int(param.integer),
            Value::Float(param.double),
            Value::String(param.string),
        ],
    )
}

fn value_as_param_integer(value: &Value) -> i64 {
    match value {
        Value::Uint(value) => *value as i64,
        other => other.as_i64().unwrap_or(0),
    }
}

fn custom_input_param(ty: &Type, value: &Value) -> IndicatorParamValue {
    let kind = match ty {
        Type::Bool => 1,
        Type::Char => 2,
        Type::Uchar => 3,
        Type::Short => 4,
        Type::Ushort => 5,
        Type::Color | Type::Uint => 8,
        Type::Int | Type::Enum(_) => 7,
        Type::Long | Type::Datetime => 10,
        Type::Ulong => 11,
        Type::Float | Type::Double => 13,
        Type::String => 14,
        _ => 7,
    };
    match kind {
        13 => param_double(13, value.as_f64().unwrap_or(0.0)),
        14 => param_string(value.text_lossy().unwrap_or_default()),
        _ => param_int(kind, value_as_param_integer(value)),
    }
}

fn indicator_parameters_for_handle(
    interp: &Interpreter<'_>,
    handle_id: i64,
) -> Option<(i32, Vec<IndicatorParamValue>)> {
    let handle = interp.indicator.handles.get(&handle_id)?;
    if let IndicatorSpec::Custom { name, .. } = &handle.spec {
        let mut params = vec![param_string(format!("Indicators\\{name}.ex5"))];
        if let Some(state) = handle.custom.as_deref() {
            for definition in &state.lowered.indicator.input_definitions {
                let Some((index, global)) = state
                    .lowered
                    .program
                    .table
                    .globals
                    .iter()
                    .enumerate()
                    .find(|(_, global)| {
                        state.lowered.program.interner.resolve(global.name) == definition.id
                    })
                else {
                    continue;
                };
                let value = state
                    .globals
                    .get(index)
                    .map(|slot| slot.borrow().clone())
                    .unwrap_or(Value::Int(0));
                params.push(custom_input_param(&global.type_, &value));
            }
        }
        return Some((43, params));
    }
    let (indicator_type, params) = builtin_indicator_parameters(&handle.spec);
    Some((indicator_type, params))
}

fn price_param(price: &AppliedPrice) -> IndicatorParamValue {
    let value = match price {
        AppliedPrice::Selector(value) => i64::from(*value),
        AppliedPrice::Handle(handle) => *handle,
    };
    param_int(7, value)
}

fn builtin_indicator_parameters(spec: &IndicatorSpec) -> (i32, Vec<IndicatorParamValue>) {
    let int = |value: usize| param_int(7, value as i64);
    let shift = |value: i64| param_int(7, value);
    let method = |value: i32| param_int(7, i64::from(value));
    match spec {
        IndicatorSpec::Ma {
            period,
            shift: ma_shift,
            method: ma_method,
            price,
        } => (
            26,
            vec![
                int(*period),
                shift(*ma_shift),
                method(*ma_method),
                price_param(price),
            ],
        ),
        IndicatorSpec::Rsi { period, price } => (30, vec![int(*period), price_param(price)]),
        IndicatorSpec::Atr { period, .. } => (10, vec![int(*period)]),
        IndicatorSpec::Macd {
            fast,
            slow,
            signal,
            price,
        } => (
            23,
            vec![int(*fast), int(*slow), int(*signal), price_param(price)],
        ),
        IndicatorSpec::Bands {
            period,
            shift: bands_shift,
            deviation,
            price,
        } => (
            13,
            vec![
                int(*period),
                shift(*bands_shift),
                param_double(13, *deviation),
                price_param(price),
            ],
        ),
        IndicatorSpec::Stochastic {
            k,
            d,
            slowing,
            method: st_method,
            price_field,
        } => (
            33,
            vec![
                int(*k),
                int(*d),
                int(*slowing),
                method(*st_method),
                param_int(7, *price_field),
            ],
        ),
        IndicatorSpec::Adx { period } => (8, vec![int(*period)]),
        IndicatorSpec::Wpr { period } => (35, vec![int(*period)]),
        IndicatorSpec::DeMarker { period } => (16, vec![int(*period)]),
        IndicatorSpec::Cci { period, price } => (15, vec![int(*period), price_param(price)]),
        IndicatorSpec::StdDev {
            period,
            shift: sd_shift,
            method: sd_method,
            price,
        } => (
            32,
            vec![
                int(*period),
                shift(*sd_shift),
                method(*sd_method),
                price_param(price),
            ],
        ),
        IndicatorSpec::Momentum { period, price } => (24, vec![int(*period), price_param(price)]),
        IndicatorSpec::Obv { volume_mode } => (28, vec![param_int(7, *volume_mode)]),
        IndicatorSpec::Volumes { volume_mode } => (34, vec![param_int(7, *volume_mode)]),
        IndicatorSpec::Sar { step, maximum } => (
            29,
            vec![param_double(13, *step), param_double(13, *maximum)],
        ),
        IndicatorSpec::Envelopes {
            period,
            shift: env_shift,
            method: env_method,
            deviation,
            price,
        } => (
            17,
            vec![
                int(*period),
                shift(*env_shift),
                method(*env_method),
                price_param(price),
                param_double(13, *deviation),
            ],
        ),
        IndicatorSpec::Rvi { period } => (31, vec![int(*period)]),
        IndicatorSpec::Mfi {
            period,
            volume_mode,
        } => (25, vec![int(*period), param_int(7, *volume_mode)]),
        IndicatorSpec::Fractals => (19, Vec::new()),
        IndicatorSpec::Alligator {
            jaw_period,
            jaw_shift,
            teeth_period,
            teeth_shift,
            lips_period,
            lips_shift,
            method: ali_method,
            price,
        } => (
            7,
            vec![
                int(*jaw_period),
                shift(*jaw_shift),
                int(*teeth_period),
                shift(*teeth_shift),
                int(*lips_period),
                shift(*lips_shift),
                method(*ali_method),
                price_param(price),
            ],
        ),
        IndicatorSpec::Ao => (11, Vec::new()),
        IndicatorSpec::Ac => (5, Vec::new()),
        IndicatorSpec::Gator {
            jaw_period,
            jaw_shift,
            teeth_period,
            teeth_shift,
            lips_period,
            lips_shift,
            method: gat_method,
            price,
        } => (
            20,
            vec![
                int(*jaw_period),
                shift(*jaw_shift),
                int(*teeth_period),
                shift(*teeth_shift),
                int(*lips_period),
                shift(*lips_shift),
                method(*gat_method),
                price_param(price),
            ],
        ),
        IndicatorSpec::BwMfi { volume_mode } => (22, vec![param_int(7, *volume_mode)]),
        IndicatorSpec::Ichimoku {
            tenkan,
            kijun,
            senkou,
        } => (21, vec![int(*tenkan), int(*kijun), int(*senkou)]),
        IndicatorSpec::OsMa {
            fast,
            slow,
            signal,
            price,
        } => (
            27,
            vec![int(*fast), int(*slow), int(*signal), price_param(price)],
        ),
        IndicatorSpec::Force {
            period,
            method: force_method,
            volume_mode,
        } => (
            18,
            vec![
                int(*period),
                method(*force_method),
                param_int(7, *volume_mode),
            ],
        ),
        IndicatorSpec::Ad { volume_mode } => (6, vec![param_int(7, *volume_mode)]),
        IndicatorSpec::BearsPower { period } => (12, vec![int(*period)]),
        IndicatorSpec::BullsPower { period } => (14, vec![int(*period)]),
        IndicatorSpec::Chaikin {
            fast,
            slow,
            method: ch_method,
            volume_mode,
        } => (
            41,
            vec![
                int(*fast),
                int(*slow),
                method(*ch_method),
                param_int(7, *volume_mode),
            ],
        ),
        IndicatorSpec::Vidya {
            cmo_period,
            ema_period,
            price,
            volume_mode,
        } => (
            42,
            vec![
                int(*cmo_period),
                int(*ema_period),
                price_param(price),
                param_int(7, *volume_mode),
            ],
        ),
        IndicatorSpec::Custom { name, .. } => {
            (43, vec![param_string(format!("Indicators\\{name}.ex5"))])
        }
    }
}

fn select_bars(bars: &[Bar], start_value: &Value, count: i64) -> Vec<Bar> {
    if bars.is_empty() || count <= 0 {
        return Vec::new();
    }
    let count = count as usize;
    match start_value {
        Value::Datetime(time) => {
            let start = bars.partition_point(|bar| bar.time < *time);
            if start >= bars.len() {
                let begin = bars.len().saturating_sub(count);
                bars.iter().skip(begin).take(count).copied().collect()
            } else {
                bars.iter().skip(start).take(count).copied().collect()
            }
        }
        other => {
            let start = other.as_i64().unwrap_or(0);
            if start < 0 || start as usize >= bars.len() {
                return Vec::new();
            }
            let end = bars.len() - start as usize;
            let begin = end.saturating_sub(count);
            bars.iter().skip(begin).take(end - begin).copied().collect()
        }
    }
}

fn resolve_series_symbol(interp: &Interpreter<'_>, symbol: &str) -> String {
    if symbol.is_empty() {
        interp.host_ref().symbol().to_owned()
    } else {
        symbol.to_owned()
    }
}

fn resolve_series_period(interp: &Interpreter<'_>, period: i32) -> i32 {
    if period == 0 {
        interp.host_ref().period()
    } else {
        period
    }
}

fn bars_for(interp: &Interpreter<'_>, symbol: &str, period: i32) -> Option<Vec<Bar>> {
    let symbol = resolve_series_symbol(interp, symbol);
    let period = resolve_series_period(interp, period);
    interp
        .host_ref()
        .bars(&symbol, period)
        .map(|bars| bars.to_vec())
}

fn is_standard_period(period: i32) -> bool {
    matches!(
        period,
        1 | 2
            | 3
            | 4
            | 5
            | 6
            | 10
            | 12
            | 15
            | 20
            | 30
            | 16385
            | 16386
            | 16387
            | 16388
            | 16390
            | 16392
            | 16396
            | 16408
            | 32769
            | 49153
    )
}

fn period_supported(interp: &Interpreter<'_>, symbol: &str, period: i32) -> bool {
    period == resolve_series_period(interp, 0)
        || is_standard_period(period)
        || interp.host_ref().bars(symbol, period).is_some()
}

fn symbol_known(interp: &Interpreter<'_>, symbol: &str) -> bool {
    let symbol = resolve_series_symbol(interp, symbol);
    let host = interp.host_ref();
    symbol == host.symbol()
        || host.bars(&symbol, host.period()).is_some()
        || host.symbol_info_double(&symbol, 16).is_some()
        || host.symbol_info_integer(&symbol, 17).is_some()
        || host.symbol_info_string(&symbol, 20).is_some()
}

fn series_failure_code(interp: &Interpreter<'_>, symbol: &str, period: i32) -> i32 {
    let symbol = resolve_series_symbol(interp, symbol);
    let period = resolve_series_period(interp, period);
    let _ = period;
    if symbol_known(interp, &symbol) {
        4401
    } else {
        4301
    }
}

fn fetch_series_bars(interp: &mut Interpreter<'_>, symbol: &str, period: i32) -> Option<Vec<Bar>> {
    let bars = bars_for(interp, symbol, period);
    if bars.is_none() {
        let code = series_failure_code(interp, symbol, period);
        interp.set_last_error(code);
    }
    bars
}

fn symbol_double_property_valid(property: i32) -> bool {
    matches!(
        property,
        1..=12
            | 16
            | 26..=28
            | 34..=36
            | 38 | 39
            | 42..=48
            | 53..=55
            | 57..=59
            | 61
            | 63..=69
            | 72
            | 77
            | 85..=87
            | 91..=100
            | 108..=114
    )
}

fn symbol_integer_property_valid(property: i32) -> bool {
    matches!(
        property,
        0 | 10..=12
            | 15
            | 17 | 18
            | 25
            | 29..=33
            | 37
            | 40 | 41
            | 49..=52
            | 56
            | 60
            | 62
            | 71
            | 74..=76
            | 78..=82
            | 88
            | 101..=103
            | 107
    )
}

fn symbol_string_property_valid(property: i32) -> bool {
    matches!(
        property,
        19..=24 | 70 | 73 | 83 | 84 | 89 | 90 | 104..=106
    )
}

fn period_seconds(interp: &Interpreter<'_>, period: i32) -> i64 {
    let period = if period == 0 {
        interp.host_ref().period()
    } else {
        period
    };
    // `ENUM_TIMEFRAMES` is minutes as their number, and a unit flag in the high bits for the rest.
    // Decoding it, rather than listing MT5's own values, also covers a host chart on an interval
    // MT5 does not have. 0x2000 (seconds) is the host's; MT5 leaves it free.
    let count = i64::from(period & 0x1FFF);
    let unit = match period & !0x1FFF {
        0 => 60,
        0x2000 => 1,
        0x4000 => 3_600,
        0x8000 => 604_800,
        0xC000 => 2_592_000,
        _ => 0,
    };
    count.saturating_mul(unit)
}

/// Writes a CopyBuffer result into an indicator buffer without changing its length. The buffer
/// keeps its full rates_total allocation; a partial copy fills only the bars it requested.
fn write_indicator_buffer_copy(
    target: &mut Value,
    values: &[f64],
    start: &Value,
    date_start: Option<usize>,
    source_len: Option<usize>,
) {
    let Value::Array(array) = target else {
        return;
    };
    let len = array.elements.len();
    if len == 0 || values.is_empty() {
        return;
    }
    let begin = if let Some(index) = date_start {
        let source_len = source_len.unwrap_or(len);
        let signed = len as isize - source_len as isize + index as isize;
        signed.max(0) as usize
    } else {
        let start_pos = start.as_i64().unwrap_or(0).max(0) as usize;
        let end = len.saturating_sub(start_pos);
        end.saturating_sub(values.len())
    };
    for (offset, value) in values.iter().enumerate() {
        if let Some(slot) = array.elements.get_mut(begin.saturating_add(offset)) {
            *slot = Value::Float(*value);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RefreshOutcome {
    Ready,
    Unavailable,
    InvalidCustom,
    Failed,
}

enum ComputedBuffers {
    Ready(Vec<Vec<f64>>),
    Unavailable,
    InvalidCustom,
}

const MAX_CUSTOM_DEPTH: u8 = 4;

fn string_fingerprint(text: &str) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

fn outcome_of(status: HandleStatus) -> RefreshOutcome {
    match status {
        HandleStatus::Ready => RefreshOutcome::Ready,
        HandleStatus::InvalidCustom => RefreshOutcome::InvalidCustom,
        HandleStatus::Failed => RefreshOutcome::Failed,
        HandleStatus::Uncalculated | HandleStatus::Unavailable => RefreshOutcome::Unavailable,
    }
}

fn parse_applied_price(
    interp: &Interpreter<'_>,
    args: &[CallArg],
    index: usize,
    default: i64,
    span: Span,
) -> Result<AppliedPrice, Diagnostic> {
    let value = if index < args.len() {
        integer(args, index, span)?
    } else {
        default
    };
    if interp.indicator.handles.contains_key(&value) {
        return Ok(AppliedPrice::Handle(value));
    }
    if (0..=7).contains(&value) {
        return Ok(AppliedPrice::Selector(value as i32));
    }
    Err(runtime_error(
        Code::RuntimeUnsupported,
        span,
        format!("applied price value {value} is neither a price selector nor an indicator handle"),
    ))
}

fn release_handle_memory(interp: &mut Interpreter<'_>, handle: &IndicatorHandle) {
    let mut bytes = handle_buffers_bytes(&handle.buffers);
    if let Some(custom) = &handle.custom {
        bytes = bytes.saturating_add(custom_instance_bytes(custom));
    }
    if bytes > 0 {
        let mut state = interp.budget.borrow_mut();
        state.memory_used = state.memory_used.saturating_sub(bytes);
    }
}

fn release_custom_state_memory(interp: &mut Interpreter<'_>, state: &CustomInstanceState) {
    let bytes = custom_instance_bytes(state);
    if bytes > 0 {
        let mut budget = interp.budget.borrow_mut();
        budget.memory_used = budget.memory_used.saturating_sub(bytes);
    }
}

fn create_indicator_handle(
    interp: &mut Interpreter<'_>,
    symbol: String,
    period: i32,
    spec: IndicatorSpec,
    span: Span,
) -> Result<Value, Diagnostic> {
    Ok(make_indicator_handle(interp, symbol, period, spec, span)?.unwrap_or(Value::Int(-1)))
}

fn make_indicator_handle(
    interp: &mut Interpreter<'_>,
    symbol: String,
    period: i32,
    spec: IndicatorSpec,
    span: Span,
) -> Result<Option<Value>, Diagnostic> {
    let symbol = resolve_series_symbol(interp, &symbol);
    let period = resolve_series_period(interp, period);
    if !symbol_known(interp, &symbol) {
        interp.set_last_error(4302);
        return Ok(None);
    }
    if let IndicatorSpec::Custom { name, .. } = &spec
        && interp.host_ref().custom_indicator_source(name).is_none()
    {
        interp.set_last_error(4802);
        return Ok(None);
    }
    if !period_supported(interp, &symbol, period) {
        interp.set_last_error(4805);
        return Ok(None);
    }
    let spec_debug = format!("{spec:?}");
    if let Some(existing) = interp
        .indicator
        .handles
        .values()
        .find(|handle| {
            handle.symbol == symbol
                && handle.period == period
                && format!("{:?}", handle.spec) == spec_debug
        })
        .map(|handle| handle.id)
    {
        return Ok(Some(Value::Int(existing)));
    }
    let shift = spec.shift();
    let id = interp.indicator.next_handle;
    interp.indicator.next_handle = id.saturating_add(1);
    let is_custom = matches!(&spec, IndicatorSpec::Custom { .. });
    interp.indicator.handles.insert(
        id,
        IndicatorHandle {
            id,
            symbol: symbol.clone(),
            period,
            spec,
            shift,
            buffers: Vec::new(),
            computed_at: 0,
            status: HandleStatus::Uncalculated,
            calculated: 0,
            unreached: 0,
            custom: None,
        },
    );
    if is_custom {
        let outcome = match initialize_custom_handle(interp, id, &symbol, period, span) {
            Ok(outcome) => outcome,
            Err(error) => {
                discard_new_handle(interp, id);
                return Err(error);
            }
        };
        return match outcome {
            CustomInit::Ready => Ok(Some(Value::Int(id))),
            CustomInit::TooManyInputs => {
                discard_new_handle(interp, id);
                interp.set_last_error(4804);
                Ok(None)
            }
            CustomInit::Failed => {
                discard_new_handle(interp, id);
                interp.set_last_error(4802);
                Ok(None)
            }
        };
    }
    let initialized = match refresh_handle(interp, id, span) {
        Ok(RefreshOutcome::Ready) => Ok(true),
        // The handle is good and fills later: the chart's own symbol on a timeframe
        // the host has not delivered yet, or an input that has not calculated yet.
        Ok(RefreshOutcome::Unavailable)
            if waits_for_input(interp, id)
                || (symbol == interp.host_ref().symbol()
                    && bars_for(interp, &symbol, period).is_none()) =>
        {
            Ok(true)
        }
        Ok(_) => Ok(false),
        Err(error) => Err(error),
    };
    match initialized {
        Ok(true) => Ok(Some(Value::Int(id))),
        Ok(false) => {
            discard_new_handle(interp, id);
            interp.set_last_error(4802);
            Ok(None)
        }
        Err(error) => {
            discard_new_handle(interp, id);
            Err(error)
        }
    }
}

fn discard_new_handle(interp: &mut Interpreter<'_>, id: i64) {
    if let Some(removed) = interp.indicator.handles.remove(&id) {
        release_handle_memory(interp, &removed);
    }
    if interp.indicator.next_handle == id.saturating_add(1) {
        interp.indicator.next_handle = id;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CustomInit {
    Ready,
    Failed,
    TooManyInputs,
}

enum CustomBuild {
    Built(Box<CustomInstanceState>),
    Invalid,
    TooManyInputs,
}

/// Whether the handle's applied price is another handle that exists.
fn waits_for_input(interp: &Interpreter<'_>, id: i64) -> bool {
    let handles = &interp.indicator.handles;
    matches!(
        handles.get(&id).and_then(|handle| handle.spec.price()),
        Some(AppliedPrice::Handle(input)) if handles.contains_key(input)
    )
}

/// Validates a new `iCustom` handle and runs its child `OnInit` once. `OnCalculate` is deferred
/// until the first read so a handle created in the parent's `OnInit` calculates once in the
/// first parent `OnCalculate`, with its own `prev_calculated`.
fn initialize_custom_handle(
    interp: &mut Interpreter<'_>,
    id: i64,
    symbol: &str,
    period: i32,
    span: Span,
) -> Result<CustomInit, Diagnostic> {
    if interp.custom_depth >= MAX_CUSTOM_DEPTH {
        return Ok(CustomInit::Failed);
    }
    let Some(handle) = interp.indicator.handles.get(&id) else {
        return Ok(CustomInit::Failed);
    };
    let IndicatorSpec::Custom { name, inputs } = &handle.spec else {
        return Ok(CustomInit::Failed);
    };
    let name = name.clone();
    let inputs = inputs.clone();
    let Some(source) = interp
        .host_ref()
        .custom_indicator_source(&name)
        .map(str::to_owned)
    else {
        return Ok(CustomInit::Failed);
    };
    let fingerprint = string_fingerprint(&source);
    let state =
        match build_custom_instance(interp, &source, symbol, period, &inputs, fingerprint, span) {
            Ok(CustomBuild::Built(state)) => state,
            Ok(CustomBuild::Invalid) => return Ok(CustomInit::Failed),
            Ok(CustomBuild::TooManyInputs) => return Ok(CustomInit::TooManyInputs),
            Err(error) => return Err(error),
        };
    let limits = interp.limits.clone();
    let budget = interp.budget.clone();
    let scoped = ScopedHost {
        inner: interp.host_ref(),
        symbol: symbol.to_owned(),
        period,
    };
    let mut child = Interpreter::from_custom_instance(*state, &scoped, limits, budget);
    let outcome = match child.run_on_init() {
        Ok(0) => {
            child.custom_initialized = true;
            child.custom_prev_calculated = 0;
            Ok(true)
        }
        Ok(_) => Ok(false),
        Err(error)
            if matches!(
                error.code,
                Code::RuntimeLimitExceeded | Code::RuntimeStopped | Code::RuntimeCallDepth
            ) =>
        {
            Err(error)
        }
        Err(_) => Ok(false),
    };
    let state_out = child.into_custom_instance();
    match outcome {
        Ok(true) => {
            if let Some(handle) = interp.indicator.handles.get_mut(&id) {
                handle.custom = Some(Box::new(state_out));
                handle.status = HandleStatus::Uncalculated;
                handle.computed_at = 0;
            }
            Ok(CustomInit::Ready)
        }
        Ok(false) => {
            release_custom_state_memory(interp, &state_out);
            Ok(CustomInit::Failed)
        }
        Err(error) => {
            release_custom_state_memory(interp, &state_out);
            Err(error)
        }
    }
}

fn set_handle_result(
    interp: &mut Interpreter<'_>,
    id: i64,
    status: HandleStatus,
    buffers: Vec<Vec<f64>>,
    entry: u64,
    span: Span,
) -> Result<RefreshOutcome, Diagnostic> {
    let old_bytes = interp
        .indicator
        .handles
        .get(&id)
        .map_or(0, |handle| handle_buffers_bytes(&handle.buffers));
    let new_bytes = handle_buffers_bytes(&buffers);
    let limit = interp.limits.max_memory_bytes;
    {
        let mut budget = interp.budget.borrow_mut();
        let next = budget
            .memory_used
            .saturating_sub(old_bytes)
            .saturating_add(new_bytes);
        if budget
            .used()
            .saturating_sub(old_bytes)
            .saturating_add(new_bytes)
            > limit
        {
            budget.memory_used = budget.memory_used.saturating_sub(old_bytes);
            drop(budget);
            if let Some(handle) = interp.indicator.handles.get_mut(&id) {
                handle.buffers.clear();
                handle.status = HandleStatus::Failed;
                handle.computed_at = entry;
            }
            return Err(runtime_error(
                Code::RuntimeLimitExceeded,
                span,
                format!("memory limit of {limit} bytes exceeded"),
            ));
        }
        budget.memory_used = next;
    }
    if let Some(handle) = interp.indicator.handles.get_mut(&id) {
        handle.calculated = buffers.first().map_or(0, Vec::len);
        handle.buffers = buffers;
        handle.status = status;
        handle.computed_at = entry;
    }
    Ok(outcome_of(status))
}

fn mark_handle_failed(interp: &mut Interpreter<'_>, id: i64, entry: u64) {
    let old_bytes = interp
        .indicator
        .handles
        .get(&id)
        .map_or(0, |handle| handle_buffers_bytes(&handle.buffers));
    if old_bytes > 0 {
        let mut budget = interp.budget.borrow_mut();
        budget.memory_used = budget.memory_used.saturating_sub(old_bytes);
    }
    if let Some(handle) = interp.indicator.handles.get_mut(&id) {
        handle.buffers.clear();
        handle.status = HandleStatus::Failed;
        handle.computed_at = entry;
    }
}

fn refresh_handle(
    interp: &mut Interpreter<'_>,
    id: i64,
    span: Span,
) -> Result<RefreshOutcome, Diagnostic> {
    let entry = interp.entry;
    let Some(handle) = interp.indicator.handles.get(&id) else {
        return Ok(RefreshOutcome::Unavailable);
    };
    if handle.computed_at == entry && handle.status != HandleStatus::Uncalculated {
        return Ok(outcome_of(handle.status));
    }
    let symbol = handle.symbol.clone();
    let period = handle.period;
    let spec = handle.spec.clone();
    if let IndicatorSpec::Custom { name, inputs } = &spec {
        return refresh_custom_handle(interp, id, &symbol, period, name, inputs, span);
    }
    let mut dependency_values: Option<Vec<f64>> = None;
    let mut unreached = 0;
    if let Some(AppliedPrice::Handle(dependency_id)) = spec.price() {
        let dependency_id = *dependency_id;
        let dependency_outcome = match refresh_handle(interp, dependency_id, span) {
            Ok(outcome) => outcome,
            Err(error) => {
                mark_handle_failed(interp, id, entry);
                return Err(error);
            }
        };
        let uncalculated = interp
            .indicator
            .handles
            .get(&dependency_id)
            .is_some_and(|dependency| dependency.calculated == 0);
        if dependency_outcome != RefreshOutcome::Ready || uncalculated {
            let status = match dependency_outcome {
                RefreshOutcome::InvalidCustom => HandleStatus::InvalidCustom,
                RefreshOutcome::Failed => HandleStatus::Failed,
                _ => HandleStatus::Unavailable,
            };
            return set_handle_result(interp, id, status, Vec::new(), entry, span);
        }
        let Some(values) = interp
            .indicator
            .handles
            .get(&dependency_id)
            .and_then(|dependency| {
                dependency
                    .buffers
                    .first()
                    .map(|buffers| apply_shift_historical(buffers, dependency.shift))
            })
        else {
            return set_handle_result(
                interp,
                id,
                HandleStatus::Unavailable,
                Vec::new(),
                entry,
                span,
            );
        };
        dependency_values = Some(values);
        unreached = interp
            .indicator
            .handles
            .get(&dependency_id)
            .map_or(0, |dependency| {
                let shifted_off = dependency.shift.min(0).unsigned_abs();
                dependency
                    .unreached
                    .saturating_add(usize::try_from(shifted_off).unwrap_or(usize::MAX))
            });
    }
    let computed = match compute_indicator_buffers(
        interp,
        &symbol,
        period,
        &spec,
        dependency_values.as_deref(),
        span,
    ) {
        Ok(computed) => computed,
        Err(error) => {
            mark_handle_failed(interp, id, entry);
            return Err(error);
        }
    };
    match computed {
        ComputedBuffers::Ready(mut buffers) => {
            for buffer in &mut buffers {
                let reached = buffer.len().saturating_sub(unreached);
                buffer
                    .iter_mut()
                    .skip(reached)
                    .for_each(|value| *value = 0.0);
            }
            if let Some(handle) = interp.indicator.handles.get_mut(&id) {
                handle.unreached = unreached;
            }
            set_handle_result(interp, id, HandleStatus::Ready, buffers, entry, span)
        }
        ComputedBuffers::Unavailable => set_handle_result(
            interp,
            id,
            HandleStatus::Unavailable,
            Vec::new(),
            entry,
            span,
        ),
        ComputedBuffers::InvalidCustom => set_handle_result(
            interp,
            id,
            HandleStatus::InvalidCustom,
            Vec::new(),
            entry,
            span,
        ),
    }
}

fn applied_price_values(
    interp: &mut Interpreter<'_>,
    price: &AppliedPrice,
    bars: &[Bar],
    dependency: Option<&[f64]>,
    span: Span,
) -> Result<Option<Vec<f64>>, Diagnostic> {
    match price {
        AppliedPrice::Selector(selector) => {
            interp.charge_work(bars.len().max(1) as u64, span)?;
            Ok(Some(applied_prices(bars, *selector)))
        }
        AppliedPrice::Handle(_) => match dependency {
            Some(values) if values.len() == bars.len() => {
                interp.charge_work(bars.len().max(1) as u64, span)?;
                Ok(Some(
                    values
                        .iter()
                        .map(|value| {
                            if *value == INDICATOR_EMPTY {
                                0.0
                            } else {
                                *value
                            }
                        })
                        .collect(),
                ))
            }
            Some(_) => Err(runtime_error(
                Code::RuntimeUnsupported,
                span,
                "indicator handle used as applied price has a different series length",
            )),
            None => Ok(None),
        },
    }
}

fn compute_indicator_buffers(
    interp: &mut Interpreter<'_>,
    symbol: &str,
    period: i32,
    spec: &IndicatorSpec,
    dependency: Option<&[f64]>,
    span: Span,
) -> Result<ComputedBuffers, Diagnostic> {
    if matches!(spec, IndicatorSpec::Custom { .. }) {
        return Ok(ComputedBuffers::InvalidCustom);
    }
    let Some(bars) = bars_for(interp, symbol, period) else {
        return Ok(ComputedBuffers::Unavailable);
    };
    let len = bars.len();
    let buffers = match spec {
        IndicatorSpec::Ma {
            period: ma_period,
            shift: _,
            method,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            if *method == 3 {
                interp.charge_work(len.saturating_mul(*ma_period).max(1) as u64, span)?;
            } else {
                interp.charge_work(len.max(1) as u64, span)?;
            }
            let mut values = moving_average_values(&prices, *ma_period, *method);
            if *method != 1 {
                fill_warmup(&mut values, (*ma_period).saturating_sub(1));
            }
            vec![values]
        }
        IndicatorSpec::Rsi {
            period: ma_period,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.max(1) as u64, span)?;
            vec![rsi_values(&prices, *ma_period)]
        }
        IndicatorSpec::Atr {
            period: ma_period,
            method,
        } => {
            interp.charge_work(len.saturating_mul(*ma_period).max(1) as u64, span)?;
            vec![atr_values(&bars, *ma_period, *method)]
        }
        IndicatorSpec::Macd {
            fast,
            slow,
            signal,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.max(1) as u64, span)?;
            let fast_line = ema_values(&prices, *fast);
            let slow_line = ema_values(&prices, *slow);
            let mut main_line: Vec<f64> = fast_line
                .iter()
                .zip(slow_line.iter())
                .map(|(a, b)| a - b)
                .collect();
            let mut signal_line = sma_values(&main_line, *signal);
            let main_first = slow.saturating_sub(1);
            let signal_first = main_first.saturating_add(signal.saturating_sub(1));
            fill_warmup(&mut main_line, main_first);
            fill_warmup(&mut signal_line, signal_first);
            vec![main_line, signal_line]
        }
        IndicatorSpec::Bands {
            period: ma_period,
            shift: _,
            deviation,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.saturating_mul(*ma_period).max(1) as u64, span)?;
            let mut middle = moving_average_values(&prices, *ma_period, 0);
            let mut upper = middle.clone();
            let mut lower = middle.clone();
            for index in 0..prices.len() {
                let start = index.saturating_sub(ma_period.saturating_sub(1));
                let count = (index - start + 1) as f64;
                let mean = middle.get(index).copied().unwrap_or(0.0);
                let mut variance = 0.0;
                for j in start..=index {
                    if let Some(value) = prices.get(j) {
                        let diff = value - mean;
                        variance += diff * diff;
                    }
                }
                let std = (variance / count).sqrt();
                if let Some(slot) = upper.get_mut(index) {
                    *slot = mean + deviation * std;
                }
                if let Some(slot) = lower.get_mut(index) {
                    *slot = mean - deviation * std;
                }
            }
            let first_valid = ma_period.saturating_sub(1);
            fill_warmup(&mut middle, first_valid);
            fill_warmup(&mut upper, first_valid);
            fill_warmup(&mut lower, first_valid);
            vec![middle, upper, lower]
        }
        IndicatorSpec::Stochastic {
            k: k_period,
            d: d_period,
            slowing,
            method,
            price_field,
        } => {
            interp.charge_work(
                len.saturating_mul(k_period.saturating_add(*slowing).saturating_add(*d_period))
                    .max(1) as u64,
                span,
            )?;
            let (numerator, denominator) = stochastic_parts(&bars, *k_period, *price_field);
            let smooth_num = moving_average_values(&numerator, *slowing, *method);
            let smooth_den = moving_average_values(&denominator, *slowing, *method);
            let mut main = vec![0.0; len];
            for index in 0..len {
                let den = smooth_den.get(index).copied().unwrap_or(0.0);
                if den > 0.0
                    && let Some(slot) = main.get_mut(index)
                {
                    *slot = smooth_num.get(index).copied().unwrap_or(0.0) / den * 100.0;
                }
            }
            let mut signal = moving_average_values(&main, *d_period, *method);
            let main_first = (*k_period)
                .saturating_sub(1)
                .saturating_add((*slowing).saturating_sub(1));
            let signal_first = main_first.saturating_add((*d_period).saturating_sub(1));
            fill_warmup(&mut main, main_first);
            fill_warmup(&mut signal, signal_first);
            vec![main, signal]
        }
        IndicatorSpec::Adx { period: adx_period } => {
            interp.charge_work(len.saturating_mul(*adx_period).max(1) as u64, span)?;
            let (main, plus, minus) = adx_values(&bars, *adx_period);
            vec![main, plus, minus]
        }
        IndicatorSpec::Wpr { period: wpr_period } => {
            interp.charge_work(len.saturating_mul(*wpr_period).max(1) as u64, span)?;
            vec![wpr_values(&bars, *wpr_period)]
        }
        IndicatorSpec::DeMarker { period: ma_period } => {
            interp.charge_work(len.saturating_mul(*ma_period).max(1) as u64, span)?;
            vec![demarker_values(&bars, *ma_period)]
        }
        IndicatorSpec::Cci {
            period: ma_period,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.saturating_mul(*ma_period).max(1) as u64, span)?;
            let sma = moving_average_values(&prices, *ma_period, 0);
            let mut out = vec![0.0; len];
            for index in 0..prices.len() {
                let start = index.saturating_sub(ma_period.saturating_sub(1));
                let mean = sma.get(index).copied().unwrap_or(0.0);
                let mut dev = 0.0;
                let mut count = 0usize;
                for j in start..=index {
                    if let Some(value) = prices.get(j) {
                        dev += (value - mean).abs();
                        count += 1;
                    }
                }
                if count > 0
                    && dev != 0.0
                    && let Some(slot) = out.get_mut(index)
                {
                    *slot = (prices.get(index).copied().unwrap_or(0.0) - mean)
                        / (0.015 * dev / count as f64);
                }
            }
            fill_warmup(&mut out, ma_period.saturating_sub(1));
            vec![out]
        }
        IndicatorSpec::StdDev {
            period: ma_period,
            shift: _,
            method,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.saturating_mul(*ma_period).max(1) as u64, span)?;
            let ma = moving_average_values(&prices, *ma_period, *method);
            let mut out = vec![0.0; len];
            for index in 0..prices.len() {
                let start = index.saturating_sub(ma_period.saturating_sub(1));
                let mean = ma.get(index).copied().unwrap_or(0.0);
                let mut variance = 0.0;
                let mut count = 0usize;
                for j in start..=index {
                    if let Some(value) = prices.get(j) {
                        let diff = value - mean;
                        variance += diff * diff;
                        count += 1;
                    }
                }
                if count > 0
                    && let Some(slot) = out.get_mut(index)
                {
                    *slot = (variance / count as f64).sqrt();
                }
            }
            if *method != 1 {
                fill_warmup(&mut out, ma_period.saturating_sub(1));
            }
            vec![out]
        }
        IndicatorSpec::Momentum {
            period: ma_period,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.max(1) as u64, span)?;
            let mut out = vec![INDICATOR_EMPTY; len];
            for index in *ma_period..prices.len() {
                let current = prices.get(index).copied().unwrap_or(0.0);
                let past = prices.get(index - *ma_period).copied().unwrap_or(0.0);
                if past != 0.0
                    && let Some(slot) = out.get_mut(index)
                {
                    *slot = current / past * 100.0;
                }
            }
            vec![out]
        }
        IndicatorSpec::Obv { volume_mode } => {
            interp.charge_work(len.max(1) as u64, span)?;
            let mut out = vec![0.0; len];
            let mut total = 0.0;
            for index in 0..len {
                let Some(bar) = bars.get(index) else { continue };
                let volume = if *volume_mode == 1 {
                    bar.real_volume as f64
                } else {
                    bar.tick_volume as f64
                };
                if index == 0 {
                    total += volume;
                } else {
                    let prev = bars.get(index - 1).map_or(bar.close, |bar| bar.close);
                    if bar.close > prev {
                        total += volume;
                    } else if bar.close < prev {
                        total -= volume;
                    }
                }
                if let Some(slot) = out.get_mut(index) {
                    *slot = total;
                }
            }
            vec![out]
        }
        IndicatorSpec::Volumes { volume_mode } => {
            interp.charge_work(len.max(1) as u64, span)?;
            let mut values: Vec<f64> = bars
                .iter()
                .map(|bar| {
                    if *volume_mode == 1 {
                        bar.real_volume as f64
                    } else {
                        bar.tick_volume as f64
                    }
                })
                .collect();
            fill_warmup(&mut values, 1);
            vec![values]
        }
        IndicatorSpec::Sar { step, maximum } => {
            interp.charge_work(len.max(1) as u64, span)?;
            vec![sar_values(&bars, *step, *maximum)]
        }
        IndicatorSpec::Envelopes {
            period: ma_period,
            shift: _,
            method,
            deviation,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.saturating_mul(*ma_period).max(1) as u64, span)?;
            let mut middle = moving_average_values(&prices, *ma_period, *method);
            if *method != 1 {
                fill_warmup(&mut middle, ma_period.saturating_sub(1));
            }
            let factor = *deviation / 100.0;
            let mut upper = vec![INDICATOR_EMPTY; len];
            let mut lower = vec![INDICATOR_EMPTY; len];
            for index in 0..len {
                if let Some(value) = middle.get(index).copied()
                    && value != INDICATOR_EMPTY
                {
                    if let Some(slot) = upper.get_mut(index) {
                        *slot = value * (1.0 + factor);
                    }
                    if let Some(slot) = lower.get_mut(index) {
                        *slot = value * (1.0 - factor);
                    }
                }
            }
            vec![upper, lower]
        }
        IndicatorSpec::Rvi { period } => {
            interp.charge_work(len.saturating_mul(*period).max(1) as u64, span)?;
            rvi_values(&bars, *period)
        }
        IndicatorSpec::Mfi {
            period,
            volume_mode,
        } => {
            interp.charge_work(len.saturating_mul(*period).max(1) as u64, span)?;
            vec![mfi_values(&bars, *period, *volume_mode)]
        }
        IndicatorSpec::Fractals => {
            interp.charge_work(len.max(1) as u64, span)?;
            fractals_values(&bars)
        }
        IndicatorSpec::Alligator {
            jaw_period,
            jaw_shift,
            teeth_period,
            teeth_shift,
            lips_period,
            lips_shift,
            method,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(
                len.saturating_mul(
                    jaw_period
                        .saturating_add(*teeth_period)
                        .saturating_add(*lips_period),
                )
                .max(1) as u64,
                span,
            )?;
            alligator_values(
                &prices,
                *jaw_period,
                *jaw_shift,
                *teeth_period,
                *teeth_shift,
                *lips_period,
                *lips_shift,
                *method,
            )
        }
        IndicatorSpec::Ao => {
            interp.charge_work(len.saturating_mul(34).max(1) as u64, span)?;
            vec![ao_values(&bars)]
        }
        IndicatorSpec::Ac => {
            interp.charge_work(len.saturating_mul(39).max(1) as u64, span)?;
            vec![ac_values(&bars)]
        }
        IndicatorSpec::Gator {
            jaw_period,
            jaw_shift,
            teeth_period,
            teeth_shift,
            lips_period,
            lips_shift,
            method,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(
                len.saturating_mul(
                    jaw_period
                        .saturating_add(*teeth_period)
                        .saturating_add(*lips_period),
                )
                .max(1) as u64,
                span,
            )?;
            gator_values(
                &prices,
                *jaw_period,
                *jaw_shift,
                *teeth_period,
                *teeth_shift,
                *lips_period,
                *lips_shift,
                *method,
            )
        }
        IndicatorSpec::BwMfi { volume_mode } => {
            interp.charge_work(len.max(1) as u64, span)?;
            let point = symbol_point(interp, symbol);
            vec![bwmfi_values(&bars, *volume_mode, point)]
        }
        IndicatorSpec::Ichimoku {
            tenkan,
            kijun,
            senkou,
        } => {
            interp.charge_work(
                len.saturating_mul(tenkan.saturating_add(*kijun).saturating_add(*senkou))
                    .max(1) as u64,
                span,
            )?;
            ichimoku_values(&bars, *tenkan, *kijun, *senkou)
        }
        IndicatorSpec::OsMa {
            fast,
            slow,
            signal,
            price,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.max(1) as u64, span)?;
            vec![osma_values(&prices, *fast, *slow, *signal)]
        }
        IndicatorSpec::Force {
            period,
            method,
            volume_mode,
        } => {
            interp.charge_work(len.saturating_mul(*period).max(1) as u64, span)?;
            vec![force_values(&bars, *period, *method, *volume_mode)]
        }
        IndicatorSpec::Ad { volume_mode } => {
            interp.charge_work(len.max(1) as u64, span)?;
            vec![ad_values(&bars, *volume_mode)]
        }
        IndicatorSpec::BearsPower { period } => {
            interp.charge_work(len.max(1) as u64, span)?;
            vec![bears_bulls_values(&bars, *period, true)]
        }
        IndicatorSpec::BullsPower { period } => {
            interp.charge_work(len.max(1) as u64, span)?;
            vec![bears_bulls_values(&bars, *period, false)]
        }
        IndicatorSpec::Chaikin {
            fast,
            slow,
            method,
            volume_mode,
        } => {
            interp.charge_work(len.saturating_mul(*slow).max(1) as u64, span)?;
            vec![chaikin_values(&bars, *fast, *slow, *method, *volume_mode)]
        }
        IndicatorSpec::Vidya {
            cmo_period,
            ema_period,
            price,
            volume_mode: _,
        } => {
            let Some(prices) = applied_price_values(interp, price, &bars, dependency, span)? else {
                return Ok(ComputedBuffers::Unavailable);
            };
            interp.charge_work(len.saturating_mul(*ema_period).max(1) as u64, span)?;
            vec![vidya_values(&prices, *cmo_period, *ema_period)]
        }
        IndicatorSpec::Custom { .. } => return Ok(ComputedBuffers::InvalidCustom),
    };
    Ok(ComputedBuffers::Ready(buffers))
}

fn build_custom_instance(
    interp: &mut Interpreter<'_>,
    source: &str,
    symbol: &str,
    period: i32,
    inputs: &[Value],
    source_fingerprint: u64,
    span: Span,
) -> Result<CustomBuild, Diagnostic> {
    interp.charge_work(1, span)?;
    let parsed = {
        let host = interp.host_ref();
        let files = |path: &str, _including: &str| host.custom_indicator_file(path);
        parse(
            source,
            &ParseOptions {
                files: &files,
                root_name: "indicator.mq5",
                limits: interp.limits.clone(),
                ..ParseOptions::default()
            },
        )
    };
    if !parsed.is_ok() {
        return Ok(CustomBuild::Invalid);
    }
    let checked = parsed.check();
    if !checked.is_ok() {
        return Ok(CustomBuild::Invalid);
    }
    interp.charge_work((source.len() / 8).max(1) as u64, span)?;
    let lowered = crate::lower::lower(checked.program);
    if inputs.len() > lowered.indicator.input_definitions.len() {
        return Ok(CustomBuild::TooManyInputs);
    }
    let limits = interp.limits.clone();
    let budget = interp.budget.clone();
    let depth = interp.custom_depth.saturating_add(1);
    let scoped = ScopedHost {
        inner: interp.host_ref(),
        symbol: symbol.to_owned(),
        period,
    };
    let mut child = Interpreter::new_nested(lowered, &scoped, limits, budget);
    child.custom_depth = depth;
    child.custom_source_fingerprint = source_fingerprint;
    let input_names = child.lowered.indicator.inputs.clone();
    for (index, input_name) in input_names.iter().enumerate() {
        if let Some(value) = inputs.get(index) {
            let _ = child.set_global_by_name(input_name, value.clone());
        }
    }
    Ok(CustomBuild::Built(Box::new(child.into_custom_instance())))
}

fn refresh_custom_handle(
    interp: &mut Interpreter<'_>,
    id: i64,
    symbol: &str,
    period: i32,
    name: &str,
    inputs: &[Value],
    span: Span,
) -> Result<RefreshOutcome, Diagnostic> {
    let entry = interp.entry;
    if interp.custom_depth >= MAX_CUSTOM_DEPTH {
        discard_custom_state(interp, id);
        return set_handle_result(
            interp,
            id,
            HandleStatus::InvalidCustom,
            Vec::new(),
            entry,
            span,
        );
    }
    let Some(source) = interp
        .host_ref()
        .custom_indicator_source(name)
        .map(str::to_owned)
    else {
        discard_custom_state(interp, id);
        return set_handle_result(
            interp,
            id,
            HandleStatus::InvalidCustom,
            Vec::new(),
            entry,
            span,
        );
    };
    let fingerprint = string_fingerprint(&source);
    let existing = interp
        .indicator
        .handles
        .get_mut(&id)
        .and_then(|handle| handle.custom.take());
    let state = match existing {
        Some(state) if state.source_fingerprint == fingerprint => state,
        existing => {
            if let Some(old) = existing {
                release_custom_state_memory(interp, &old);
            }
            match build_custom_instance(interp, &source, symbol, period, inputs, fingerprint, span)
            {
                Ok(CustomBuild::Built(state)) => state,
                Ok(CustomBuild::Invalid | CustomBuild::TooManyInputs) => {
                    return set_handle_result(
                        interp,
                        id,
                        HandleStatus::InvalidCustom,
                        Vec::new(),
                        entry,
                        span,
                    );
                }
                Err(error) => {
                    mark_handle_failed(interp, id, entry);
                    return Err(error);
                }
            }
        }
    };
    let current_count = interp
        .host_ref()
        .bars(symbol, period)
        .map_or(0, <[Bar]>::len);
    if current_count == 0 {
        if let Some(handle) = interp.indicator.handles.get_mut(&id) {
            handle.custom = Some(state);
        }
        return set_handle_result(
            interp,
            id,
            HandleStatus::Unavailable,
            Vec::new(),
            entry,
            span,
        );
    }
    let limits = interp.limits.clone();
    let budget = interp.budget.clone();
    let scoped = ScopedHost {
        inner: interp.host_ref(),
        symbol: symbol.to_owned(),
        period,
    };
    let mut child = Interpreter::from_custom_instance(*state, &scoped, limits, budget);
    let mut init_failed = false;
    let outcome = (|| -> Result<Option<Vec<Vec<f64>>>, Diagnostic> {
        if !child.custom_initialized {
            match child.run_on_init() {
                Ok(0) => child.custom_initialized = true,
                Ok(_) => {
                    init_failed = true;
                    return Ok(None);
                }
                Err(error)
                    if matches!(
                        error.code,
                        Code::RuntimeLimitExceeded | Code::RuntimeStopped | Code::RuntimeCallDepth
                    ) =>
                {
                    return Err(error);
                }
                Err(_) => {
                    init_failed = true;
                    return Ok(None);
                }
            }
        }
        let previous = child.custom_prev_calculated;
        match child.run_on_calculate(previous) {
            Ok(result) => {
                child.custom_prev_calculated = result.return_value;
                let mut buffers: Vec<Vec<f64>> = Vec::new();
                for buffer in result.buffers {
                    if buffer.index >= buffers.len() {
                        buffers.resize(buffer.index + 1, Vec::new());
                    }
                    if let Some(slot) = buffers.get_mut(buffer.index) {
                        *slot = buffer.values;
                    }
                }
                if buffers.is_empty() {
                    buffers.push(Vec::new());
                }
                Ok(Some(buffers))
            }
            Err(error)
                if matches!(
                    error.code,
                    Code::RuntimeLimitExceeded | Code::RuntimeStopped | Code::RuntimeCallDepth
                ) =>
            {
                Err(error)
            }
            Err(_) => Ok(None),
        }
    })();
    let state_out = child.into_custom_instance();
    match outcome {
        Ok(Some(buffers)) => {
            if let Some(handle) = interp.indicator.handles.get_mut(&id) {
                handle.custom = Some(Box::new(state_out));
            }
            let outcome = set_handle_result(interp, id, HandleStatus::Ready, buffers, entry, span)?;
            if let Some(handle) = interp.indicator.handles.get_mut(&id) {
                // What the child returned, not the length of what it was given to fill.
                handle.calculated = handle.custom.as_ref().map_or(0, |state| {
                    usize::try_from(state.prev_calculated)
                        .unwrap_or(0)
                        .min(current_count)
                });
            }
            Ok(outcome)
        }
        Ok(None) if init_failed => {
            release_custom_state_memory(interp, &state_out);
            set_handle_result(
                interp,
                id,
                HandleStatus::InvalidCustom,
                Vec::new(),
                entry,
                span,
            )
        }
        Ok(None) => {
            if let Some(handle) = interp.indicator.handles.get_mut(&id) {
                handle.custom = Some(Box::new(state_out));
            }
            set_handle_result(interp, id, HandleStatus::Failed, Vec::new(), entry, span)
        }
        Err(error) => {
            if let Some(handle) = interp.indicator.handles.get_mut(&id) {
                handle.custom = Some(Box::new(state_out));
            }
            mark_handle_failed(interp, id, entry);
            Err(error)
        }
    }
}

fn discard_custom_state(interp: &mut Interpreter<'_>, id: i64) {
    let removed = interp
        .indicator
        .handles
        .get_mut(&id)
        .and_then(|handle| handle.custom.take());
    if let Some(state) = removed {
        release_custom_state_memory(interp, &state);
    }
}

fn applied_prices(bars: &[Bar], applied_price: i32) -> Vec<f64> {
    bars.iter()
        .map(|bar| match applied_price {
            2 => bar.open,
            3 => bar.high,
            4 => bar.low,
            5 => (bar.high + bar.low) / 2.0,
            6 => (bar.high + bar.low + bar.close) / 3.0,
            7 => (bar.high + bar.low + 2.0 * bar.close) / 4.0,
            _ => bar.close,
        })
        .collect()
}

fn shifted_buffer_value(values: &[f64], shift: i64, logical_index: i64) -> f64 {
    let source = logical_index.saturating_sub(shift);
    if source < 0 {
        return 0.0;
    }
    usize::try_from(source)
        .ok()
        .and_then(|index| values.get(index).copied())
        .unwrap_or(0.0)
}

fn apply_shift_historical(values: &[f64], shift: i64) -> Vec<f64> {
    (0..values.len() as i64)
        .map(|index| shifted_buffer_value(values, shift, index))
        .collect()
}

const INDICATOR_EMPTY: f64 = f64::MAX;

fn fill_warmup(values: &mut [f64], first_valid: usize) {
    let count = first_valid.min(values.len());
    for value in values.iter_mut().take(count) {
        *value = INDICATOR_EMPTY;
    }
}

fn sma_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![0.0; values.len()];
    if period == 0 {
        return out;
    }
    let mut sum = 0.0;
    for (index, value) in values.iter().enumerate() {
        sum += *value;
        if index >= period
            && let Some(old) = values.get(index - period)
        {
            sum -= *old;
        }
        if index + 1 >= period
            && let Some(slot) = out.get_mut(index)
        {
            *slot = sum / period as f64;
        }
    }
    out
}

fn ema_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![0.0; values.len()];
    if period == 0 || values.is_empty() {
        return out;
    }
    let k = 2.0 / (period as f64 + 1.0);
    let mut prev = values.first().copied().unwrap_or(0.0);
    for (index, value) in values.iter().enumerate() {
        prev = if index == 0 {
            *value
        } else {
            *value * k + prev * (1.0 - k)
        };
        if let Some(slot) = out.get_mut(index) {
            *slot = prev;
        }
    }
    out
}

fn smma_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![0.0; values.len()];
    if period == 0 || values.is_empty() {
        return out;
    }
    let mut sum = 0.0;
    let mut prev = 0.0;
    for (index, value) in values.iter().enumerate() {
        if index < period {
            sum += *value;
            if index + 1 == period {
                prev = sum / period as f64;
                if let Some(slot) = out.get_mut(index) {
                    *slot = prev;
                }
            }
            continue;
        }
        prev = prev + (*value - prev) / period as f64;
        if let Some(slot) = out.get_mut(index) {
            *slot = prev;
        }
    }
    out
}

fn lwma_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![0.0; values.len()];
    if period == 0 {
        return out;
    }
    let weight_sum = (period * (period + 1) / 2) as f64;
    for index in 0..values.len() {
        if index + 1 < period {
            continue;
        }
        let start = index + 1 - period;
        let mut total = 0.0;
        for offset in 0..period {
            if let Some(value) = values.get(start + offset) {
                total += *value * (offset + 1) as f64;
            }
        }
        if let Some(slot) = out.get_mut(index) {
            *slot = total / weight_sum;
        }
    }
    out
}

fn moving_average_values(values: &[f64], period: usize, method: i32) -> Vec<f64> {
    match method {
        1 => ema_values(values, period),
        2 => smma_values(values, period),
        3 => lwma_values(values, period),
        _ => sma_values(values, period),
    }
}

fn median_prices(bars: &[Bar]) -> Vec<f64> {
    bars.iter().map(|bar| (bar.high + bar.low) / 2.0).collect()
}

fn volume_at(bar: &Bar, volume_mode: i64) -> f64 {
    if volume_mode == 1 {
        bar.real_volume as f64
    } else {
        bar.tick_volume as f64
    }
}

#[allow(clippy::too_many_arguments)]
fn alligator_values(
    prices: &[f64],
    jaw_period: usize,
    jaw_shift: i64,
    teeth_period: usize,
    teeth_shift: i64,
    lips_period: usize,
    lips_shift: i64,
    method: i32,
) -> Vec<Vec<f64>> {
    let mut lines = Vec::with_capacity(3);
    for (period, shift) in [
        (jaw_period, jaw_shift),
        (teeth_period, teeth_shift),
        (lips_period, lips_shift),
    ] {
        let mut values = moving_average_values(prices, period, method);
        if method != 1 {
            fill_warmup(&mut values, period.saturating_sub(1));
        }
        if shift > 0 {
            let keep = prices
                .len()
                .saturating_sub(usize::try_from(shift).unwrap_or(usize::MAX));
            values.truncate(keep);
        }
        lines.push(values);
    }
    lines
}

#[allow(clippy::too_many_arguments)]
fn gator_values(
    prices: &[f64],
    jaw_period: usize,
    jaw_shift: i64,
    teeth_period: usize,
    teeth_shift: i64,
    lips_period: usize,
    lips_shift: i64,
    method: i32,
) -> Vec<Vec<f64>> {
    let mut jaw = moving_average_values(prices, jaw_period, method);
    let mut teeth = moving_average_values(prices, teeth_period, method);
    let mut lips = moving_average_values(prices, lips_period, method);
    if method != 1 {
        fill_warmup(&mut jaw, jaw_period.saturating_sub(1));
        fill_warmup(&mut teeth, teeth_period.saturating_sub(1));
        fill_warmup(&mut lips, lips_period.saturating_sub(1));
    }
    let out_len = prices
        .len()
        .saturating_sub(usize::try_from(teeth_shift.max(0)).unwrap_or(usize::MAX));
    let upper_relative = jaw_shift - teeth_shift;
    let lower_relative = teeth_shift - lips_shift;
    let mut upper = vec![INDICATOR_EMPTY; out_len];
    let mut lower = vec![INDICATOR_EMPTY; out_len];
    for index in 0..out_len {
        let jaw_index = index as i64 - upper_relative;
        let lips_index = index as i64 + lower_relative;
        if let (Some(a), Some(b)) = (
            usize::try_from(jaw_index).ok().and_then(|i| jaw.get(i)),
            teeth.get(index),
        ) && *a != INDICATOR_EMPTY
            && *b != INDICATOR_EMPTY
            && let Some(slot) = upper.get_mut(index)
        {
            *slot = (a - b).abs();
        }
        if let (Some(a), Some(b)) = (
            usize::try_from(lips_index).ok().and_then(|i| lips.get(i)),
            teeth.get(index),
        ) && *a != INDICATOR_EMPTY
            && *b != INDICATOR_EMPTY
            && let Some(slot) = lower.get_mut(index)
        {
            *slot = -(a - b).abs();
        }
    }
    let upper_color = gator_colors(&upper, true);
    let lower_color = gator_colors(&lower, false);
    vec![upper, upper_color, lower, lower_color]
}

fn gator_colors(values: &[f64], falling: bool) -> Vec<f64> {
    let mut out = vec![0.0; values.len()];
    for index in 1..values.len() {
        let Some(current) = values.get(index).copied() else {
            continue;
        };
        let Some(previous) = values.get(index - 1).copied() else {
            continue;
        };
        if current == INDICATOR_EMPTY || previous == INDICATOR_EMPTY {
            continue;
        }
        let colored = if falling {
            current <= previous
        } else {
            current > previous
        };
        if colored && let Some(slot) = out.get_mut(index) {
            *slot = 1.0;
        }
    }
    out
}

fn rvi_values(bars: &[Bar], period: usize) -> Vec<Vec<f64>> {
    let len = bars.len();
    let mut numerator = vec![0.0; len];
    let mut denominator = vec![0.0; len];
    for index in 0..len {
        let mut num = 0.0;
        let mut den = 0.0;
        let weights = [1.0, 2.0, 2.0, 1.0];
        for (offset, weight) in weights.iter().enumerate() {
            let Some(bar) = index.checked_sub(offset).and_then(|i| bars.get(i)) else {
                continue;
            };
            num += weight * (bar.close - bar.open);
            den += weight * (bar.high - bar.low);
        }
        if let Some(slot) = numerator.get_mut(index) {
            *slot = num / 6.0;
        }
        if let Some(slot) = denominator.get_mut(index) {
            *slot = den / 6.0;
        }
    }
    let num_ma = sma_values(&numerator, period);
    let den_ma = sma_values(&denominator, period);
    let mut main = vec![INDICATOR_EMPTY; len];
    for index in 0..len {
        let den = den_ma.get(index).copied().unwrap_or(0.0);
        if den != 0.0
            && let Some(slot) = main.get_mut(index)
        {
            *slot = num_ma.get(index).copied().unwrap_or(0.0) / den;
        }
    }
    fill_warmup(&mut main, period.saturating_add(2));
    let mut signal = vec![INDICATOR_EMPTY; len];
    for index in period.saturating_add(5)..len {
        let Some(a) = main.get(index).copied() else {
            continue;
        };
        let Some(b) = main.get(index.saturating_sub(1)).copied() else {
            continue;
        };
        let Some(c) = main.get(index.saturating_sub(2)).copied() else {
            continue;
        };
        let Some(d) = main.get(index.saturating_sub(3)).copied() else {
            continue;
        };
        if a != INDICATOR_EMPTY
            && b != INDICATOR_EMPTY
            && c != INDICATOR_EMPTY
            && d != INDICATOR_EMPTY
            && let Some(slot) = signal.get_mut(index)
        {
            *slot = (a + 2.0 * b + 2.0 * c + d) / 6.0;
        }
    }
    vec![main, signal]
}

fn mfi_values(bars: &[Bar], period: usize, volume_mode: i64) -> Vec<f64> {
    let len = bars.len();
    let mut out = vec![INDICATOR_EMPTY; len];
    if period == 0 || len == 0 {
        return out;
    }
    let typical: Vec<f64> = bars
        .iter()
        .map(|bar| (bar.high + bar.low + bar.close) / 3.0)
        .collect();
    let flows: Vec<f64> = bars.iter().map(|bar| volume_at(bar, volume_mode)).collect();
    for index in 1..len {
        if index < period {
            continue;
        }
        let mut positive = 0.0;
        let mut negative = 0.0;
        for j in (index + 1 - period)..=index {
            let Some(cur) = typical.get(j) else { continue };
            let Some(prev) = j.checked_sub(1).and_then(|i| typical.get(i)) else {
                continue;
            };
            let flow = cur * flows.get(j).copied().unwrap_or(0.0);
            if cur > prev {
                positive += flow;
            } else if cur < prev {
                negative += flow;
            }
        }
        if negative == 0.0 {
            if let Some(slot) = out.get_mut(index) {
                *slot = 100.0;
            }
        } else if positive == 0.0 {
            if let Some(slot) = out.get_mut(index) {
                *slot = 0.0;
            }
        } else if let Some(slot) = out.get_mut(index) {
            *slot = 100.0 - 100.0 / (1.0 + positive / negative);
        }
    }
    out
}

fn fractals_values(bars: &[Bar]) -> Vec<Vec<f64>> {
    let len = bars.len();
    let mut upper = vec![INDICATOR_EMPTY; len];
    let mut lower = vec![INDICATOR_EMPTY; len];
    if len < 5 {
        return vec![upper, lower];
    }
    for index in 2..len.saturating_sub(2) {
        let Some(bar) = bars.get(index) else { continue };
        let left = [index - 2, index - 1];
        let right = [index + 1, index + 2];
        let mut is_upper = true;
        let mut is_lower = true;
        for j in left {
            if let Some(other) = bars.get(j) {
                if bar.high < other.high {
                    is_upper = false;
                }
                if bar.low > other.low {
                    is_lower = false;
                }
            }
        }
        for j in right {
            if let Some(other) = bars.get(j) {
                if bar.high <= other.high {
                    is_upper = false;
                }
                if bar.low >= other.low {
                    is_lower = false;
                }
            }
        }
        if is_upper && let Some(slot) = upper.get_mut(index) {
            *slot = bar.high;
        }
        if is_lower && let Some(slot) = lower.get_mut(index) {
            *slot = bar.low;
        }
    }
    vec![upper, lower]
}

fn ao_values(bars: &[Bar]) -> Vec<f64> {
    let median = median_prices(bars);
    let fast = sma_values(&median, 5);
    let slow = sma_values(&median, 34);
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    for index in 0..bars.len() {
        if index >= 33
            && let Some(slot) = out.get_mut(index)
        {
            *slot =
                fast.get(index).copied().unwrap_or(0.0) - slow.get(index).copied().unwrap_or(0.0);
        }
    }
    out
}

fn ac_values(bars: &[Bar]) -> Vec<f64> {
    let ao = ao_values(bars);
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    for index in 0..bars.len() {
        if index < 37 {
            continue;
        }
        let mut sum = 0.0;
        let mut ok = true;
        for j in (index + 1 - 5)..=index {
            let value = ao.get(j).copied().unwrap_or(INDICATOR_EMPTY);
            if value == INDICATOR_EMPTY {
                ok = false;
                break;
            }
            sum += value;
        }
        if ok && let Some(slot) = out.get_mut(index) {
            *slot = ao.get(index).copied().unwrap_or(0.0) - sum / 5.0;
        }
    }
    out
}

fn symbol_point(interp: &Interpreter<'_>, symbol: &str) -> f64 {
    interp
        .host_ref()
        .symbol_info_double(symbol, 16)
        .unwrap_or_else(|| {
            if symbol == interp.host_ref().symbol() {
                interp.host_ref().point()
            } else {
                0.0
            }
        })
}

fn bwmfi_values(bars: &[Bar], volume_mode: i64, point: f64) -> Vec<f64> {
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    let scale = if point > 0.0 { point } else { 1.0 };
    for (index, bar) in bars.iter().enumerate() {
        if index == 0 {
            continue;
        }
        let volume = volume_at(bar, volume_mode);
        if volume > 0.0
            && let Some(slot) = out.get_mut(index)
        {
            *slot = (bar.high - bar.low) / volume / scale;
        }
    }
    out
}

fn ichimoku_values(bars: &[Bar], tenkan: usize, kijun: usize, senkou: usize) -> Vec<Vec<f64>> {
    let len = bars.len();
    let midpoint = |period: usize| -> Vec<f64> {
        let mut out = vec![INDICATOR_EMPTY; len];
        for index in 0..len {
            if index + 1 < period {
                continue;
            }
            let start = index + 1 - period;
            let mut highest = f64::NEG_INFINITY;
            let mut lowest = f64::INFINITY;
            for bar in bars.iter().skip(start).take(period) {
                highest = highest.max(bar.high);
                lowest = lowest.min(bar.low);
            }
            if let Some(slot) = out.get_mut(index) {
                *slot = (highest + lowest) / 2.0;
            }
        }
        out
    };
    let tenkan_line = midpoint(tenkan);
    let kijun_line = midpoint(kijun);
    let senkou_b_full = midpoint(senkou);
    let mut span_a_full = vec![INDICATOR_EMPTY; len];
    for index in 0..len {
        let t = tenkan_line.get(index).copied().unwrap_or(INDICATOR_EMPTY);
        let k = kijun_line.get(index).copied().unwrap_or(INDICATOR_EMPTY);
        if t != INDICATOR_EMPTY
            && k != INDICATOR_EMPTY
            && let Some(slot) = span_a_full.get_mut(index)
        {
            *slot = (t + k) / 2.0;
        }
    }
    let shift = kijun;
    let keep = len.saturating_sub(shift);
    let mut span_a = span_a_full;
    span_a.truncate(keep);
    let mut span_b = senkou_b_full;
    span_b.truncate(keep);
    let mut chikou = vec![INDICATOR_EMPTY; len];
    for index in 0..len.saturating_sub(shift) {
        if let Some(bar) = bars.get(index + shift)
            && let Some(slot) = chikou.get_mut(index)
        {
            *slot = bar.close;
        }
    }
    vec![tenkan_line, kijun_line, span_a, span_b, chikou]
}

fn osma_values(prices: &[f64], fast: usize, slow: usize, signal: usize) -> Vec<f64> {
    let fast_line = ema_values(prices, fast);
    let slow_line = ema_values(prices, slow);
    let main_line: Vec<f64> = fast_line
        .iter()
        .zip(slow_line.iter())
        .map(|(a, b)| a - b)
        .collect();
    let signal_line = sma_values(&main_line, signal);
    let mut out = vec![INDICATOR_EMPTY; prices.len()];
    let first = slow
        .saturating_sub(1)
        .saturating_add(signal.saturating_sub(1));
    for index in 0..prices.len() {
        if index < first {
            continue;
        }
        if let Some(slot) = out.get_mut(index) {
            *slot = main_line.get(index).copied().unwrap_or(0.0)
                - signal_line.get(index).copied().unwrap_or(0.0);
        }
    }
    out
}

fn force_values(bars: &[Bar], period: usize, method: i32, volume_mode: i64) -> Vec<f64> {
    let mut deltas = vec![0.0; bars.len()];
    for index in 1..bars.len() {
        if let (Some(cur), Some(prev)) = (bars.get(index), bars.get(index - 1))
            && let Some(slot) = deltas.get_mut(index)
        {
            *slot = cur.close - prev.close;
        }
    }
    let smoothed = moving_average_values(&deltas, period, method);
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    for index in 0..bars.len() {
        if method != 1 && index + 1 < period {
            continue;
        }
        if index == 0 {
            continue;
        }
        if let (Some(bar), Some(value)) = (bars.get(index), smoothed.get(index))
            && let Some(slot) = out.get_mut(index)
        {
            *slot = value * volume_at(bar, volume_mode);
        }
    }
    out
}

fn ad_values(bars: &[Bar], volume_mode: i64) -> Vec<f64> {
    let mut out = vec![0.0; bars.len()];
    let mut total = 0.0;
    for (index, bar) in bars.iter().enumerate() {
        let range = bar.high - bar.low;
        if range > 0.0 {
            let multiplier = ((bar.close - bar.low) - (bar.high - bar.close)) / range;
            total += multiplier * volume_at(bar, volume_mode);
        }
        if let Some(slot) = out.get_mut(index) {
            *slot = total;
        }
    }
    out
}

fn bears_bulls_values(bars: &[Bar], period: usize, bears: bool) -> Vec<f64> {
    let closes: Vec<f64> = bars.iter().map(|bar| bar.close).collect();
    let ema = ema_values(&closes, period);
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    for index in 0..bars.len() {
        let Some(bar) = bars.get(index) else { continue };
        let center = ema.get(index).copied().unwrap_or(0.0);
        if let Some(slot) = out.get_mut(index) {
            *slot = if bears {
                bar.low - center
            } else {
                bar.high - center
            };
        }
    }
    out
}

fn chaikin_values(
    bars: &[Bar],
    fast: usize,
    slow: usize,
    method: i32,
    volume_mode: i64,
) -> Vec<f64> {
    let ad = ad_values(bars, volume_mode);
    let fast_line = moving_average_values(&ad, fast, method);
    let slow_line = moving_average_values(&ad, slow, method);
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    let first = if method == 1 {
        0
    } else {
        slow.saturating_sub(1)
    };
    for index in first..bars.len() {
        if let Some(slot) = out.get_mut(index) {
            *slot = fast_line.get(index).copied().unwrap_or(0.0)
                - slow_line.get(index).copied().unwrap_or(0.0);
        }
    }
    out
}

fn cmo_at(prices: &[f64], index: usize, period: usize) -> f64 {
    if period == 0 || index == 0 {
        return 0.0;
    }
    let start = (index + 1).saturating_sub(period).max(1);
    let mut gains = 0.0;
    let mut losses = 0.0;
    for j in start..=index {
        if let (Some(cur), Some(prev)) = (prices.get(j), prices.get(j.saturating_sub(1))) {
            let diff = cur - prev;
            if diff > 0.0 {
                gains += diff;
            } else {
                losses -= diff;
            }
        }
    }
    let total = gains + losses;
    if total == 0.0 {
        0.0
    } else {
        (gains - losses) / total
    }
}

fn vidya_values(prices: &[f64], cmo_period: usize, ema_period: usize) -> Vec<f64> {
    let len = prices.len();
    if len == 0 {
        return Vec::new();
    }
    let mut full = vec![INDICATOR_EMPTY; len];
    let first = cmo_period.saturating_add(2);
    if first < len {
        let alpha = 2.0 / (ema_period as f64 + 1.0);
        let mut prev = prices.get(first).copied().unwrap_or(0.0);
        if let Some(slot) = full.get_mut(first) {
            *slot = prev;
        }
        for index in (first + 1)..len {
            let cmo = cmo_at(prices, index, cmo_period);
            let coeff = alpha * cmo.abs();
            let price = prices.get(index).copied().unwrap_or(prev);
            prev = price * coeff + prev * (1.0 - coeff);
            if let Some(slot) = full.get_mut(index) {
                *slot = prev;
            }
        }
    }
    full.truncate(len.saturating_sub(1));
    full
}

fn rsi_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![INDICATOR_EMPTY; values.len()];
    if period == 0 || values.len() <= period {
        return out;
    }
    let mut gain = 0.0;
    let mut loss = 0.0;
    for index in 1..=period {
        let Some(change) = values
            .get(index)
            .zip(values.get(index - 1))
            .map(|(a, b)| a - b)
        else {
            continue;
        };
        if change > 0.0 {
            gain += change;
        } else {
            loss -= change;
        }
    }
    let mut avg_gain = gain / period as f64;
    let mut avg_loss = loss / period as f64;
    let compute = |gain: f64, loss: f64| -> f64 {
        if loss == 0.0 {
            100.0
        } else if gain == 0.0 {
            0.0
        } else {
            100.0 - 100.0 / (1.0 + gain / loss)
        }
    };
    if let Some(slot) = out.get_mut(period) {
        *slot = compute(avg_gain, avg_loss);
    }
    for index in (period + 1)..values.len() {
        let Some(change) = values
            .get(index)
            .zip(values.get(index - 1))
            .map(|(a, b)| a - b)
        else {
            continue;
        };
        let gain = if change > 0.0 { change } else { 0.0 };
        let loss = if change < 0.0 { -change } else { 0.0 };
        avg_gain = (avg_gain * (period - 1) as f64 + gain) / period as f64;
        avg_loss = (avg_loss * (period - 1) as f64 + loss) / period as f64;
        if let Some(slot) = out.get_mut(index) {
            *slot = compute(avg_gain, avg_loss);
        }
    }
    out
}

fn true_ranges(bars: &[Bar]) -> Vec<f64> {
    let mut out = vec![0.0; bars.len()];
    for (index, bar) in bars.iter().enumerate() {
        let range = bar.high - bar.low;
        let prev_close = if index > 0 {
            bars.get(index - 1).map_or(bar.close, |prev| prev.close)
        } else {
            bar.close
        };
        let tr = range
            .max((bar.high - prev_close).abs())
            .max((bar.low - prev_close).abs());
        if let Some(slot) = out.get_mut(index) {
            *slot = tr;
        }
    }
    out
}

fn atr_values(bars: &[Bar], period: usize, method: i32) -> Vec<f64> {
    let tr = true_ranges(bars);
    let mut values = moving_average_values(&tr, period, method);
    if method != 1 {
        fill_warmup(&mut values, period.saturating_sub(1));
    }
    values
}

fn wpr_values(bars: &[Bar], period: usize) -> Vec<f64> {
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    if period == 0 {
        return out;
    }
    for index in 0..bars.len() {
        if index + 1 < period {
            continue;
        }
        let start = index + 1 - period;
        let mut highest = f64::NEG_INFINITY;
        let mut lowest = f64::INFINITY;
        for bar in bars.iter().skip(start).take(period) {
            highest = highest.max(bar.high);
            lowest = lowest.min(bar.low);
        }
        let close = bars.get(index).map_or(0.0, |bar| bar.close);
        if highest > lowest
            && let Some(slot) = out.get_mut(index)
        {
            *slot = -100.0 * (highest - close) / (highest - lowest);
        }
    }
    out
}

fn demarker_values(bars: &[Bar], period: usize) -> Vec<f64> {
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    let mut max_ma = vec![0.0; bars.len()];
    let mut min_ma = vec![0.0; bars.len()];
    for index in 1..bars.len() {
        let (Some(bar), Some(prev)) = (bars.get(index), bars.get(index - 1)) else {
            continue;
        };
        let de_max = (bar.high - prev.high).max(0.0);
        let de_min = (prev.low - bar.low).max(0.0);
        if let Some(slot) = max_ma.get_mut(index) {
            *slot = de_max;
        }
        if let Some(slot) = min_ma.get_mut(index) {
            *slot = de_min;
        }
    }
    let max_sma = sma_values(&max_ma, period);
    let min_sma = sma_values(&min_ma, period);
    for index in 0..bars.len() {
        let max_part = max_sma.get(index).copied().unwrap_or(0.0);
        let min_part = min_sma.get(index).copied().unwrap_or(0.0);
        let total = max_part + min_part;
        if total > 0.0
            && let Some(slot) = out.get_mut(index)
        {
            *slot = max_part / total;
        }
    }
    out
}

fn stochastic_parts(bars: &[Bar], period: usize, price_field: i64) -> (Vec<f64>, Vec<f64>) {
    let mut numerator = vec![0.0; bars.len()];
    let mut denominator = vec![0.0; bars.len()];
    if period == 0 {
        return (numerator, denominator);
    }
    for index in 0..bars.len() {
        if index + 1 < period {
            continue;
        }
        let start = index + 1 - period;
        let mut highest = f64::NEG_INFINITY;
        let mut lowest = f64::INFINITY;
        for j in start..=index {
            if let Some(bar) = bars.get(j) {
                let (high, low) = if price_field == 1 {
                    (bar.close, bar.close)
                } else {
                    (bar.high, bar.low)
                };
                highest = highest.max(high);
                lowest = lowest.min(low);
            }
        }
        let close = bars.get(index).map_or(0.0, |bar| bar.close);
        if highest > lowest {
            if let Some(slot) = numerator.get_mut(index) {
                *slot = close - lowest;
            }
            if let Some(slot) = denominator.get_mut(index) {
                *slot = highest - lowest;
            }
        }
    }
    (numerator, denominator)
}

fn adx_values(bars: &[Bar], period: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut plus_ratio = vec![0.0; bars.len()];
    let mut minus_ratio = vec![0.0; bars.len()];
    for index in 1..bars.len() {
        if let (Some(bar), Some(prev)) = (bars.get(index), bars.get(index - 1)) {
            let tr = (bar.high - bar.low)
                .max((bar.high - prev.close).abs())
                .max((bar.low - prev.close).abs());
            if tr > 0.0 {
                let up = bar.high - prev.high;
                let down = prev.low - bar.low;
                let plus = if up > down && up > 0.0 { up } else { 0.0 };
                let minus = if down > up && down > 0.0 { down } else { 0.0 };
                if let Some(slot) = plus_ratio.get_mut(index) {
                    *slot = 100.0 * plus / tr;
                }
                if let Some(slot) = minus_ratio.get_mut(index) {
                    *slot = 100.0 * minus / tr;
                }
            }
        }
    }
    let plus_di = ema_values(&plus_ratio, period);
    let minus_di = ema_values(&minus_ratio, period);
    let mut dx = vec![0.0; bars.len()];
    for index in 0..bars.len() {
        let p = plus_di.get(index).copied().unwrap_or(0.0);
        let m = minus_di.get(index).copied().unwrap_or(0.0);
        if p + m > 0.0
            && let Some(slot) = dx.get_mut(index)
        {
            *slot = 100.0 * (p - m).abs() / (p + m);
        }
    }
    let adx = ema_values(&dx, period);
    (adx, plus_di, minus_di)
}

fn sar_values(bars: &[Bar], step: f64, maximum: f64) -> Vec<f64> {
    let mut out = vec![INDICATOR_EMPTY; bars.len()];
    if bars.len() < 2 {
        return out;
    }
    let Some(first) = bars.first() else {
        return out;
    };
    let Some(second) = bars.get(1) else {
        return out;
    };
    let step = if step > 0.0 { step } else { 0.02 };
    let maximum = if maximum > step { maximum } else { 0.2 };
    let mut bullish = second.close >= first.close;
    let mut af = step;
    let mut ep = if bullish { second.high } else { second.low };
    let mut sar = if bullish { first.low } else { first.high };
    if let Some(slot) = out.get_mut(1) {
        *slot = sar;
    }
    for index in 2..bars.len() {
        let Some(bar) = bars.get(index) else {
            continue;
        };
        sar += af * (ep - sar);
        if let (Some(previous), Some(before_previous)) = (bars.get(index - 1), bars.get(index - 2))
        {
            // SAR stays outside the previous two bars' range.
            if bullish {
                sar = sar.min(previous.low.min(before_previous.low));
            } else {
                sar = sar.max(previous.high.max(before_previous.high));
            }
        }
        if bullish {
            if bar.low < sar {
                bullish = false;
                sar = ep;
                ep = bar.low;
                af = step;
            } else if bar.high > ep {
                ep = bar.high;
                af = (af + step).min(maximum);
            }
        } else if bar.high > sar {
            bullish = true;
            sar = ep;
            ep = bar.high;
            af = step;
        } else if bar.low < ep {
            ep = bar.low;
            af = (af + step).min(maximum);
        }
        if let Some(slot) = out.get_mut(index) {
            *slot = sar;
        }
    }
    out
}

struct HandleSelection {
    begin: i64,
    end: i64,
    date_start: Option<usize>,
    source_len: Option<usize>,
}

impl HandleSelection {
    fn len(&self) -> usize {
        usize::try_from(self.end.saturating_sub(self.begin)).unwrap_or(usize::MAX)
    }

    fn copy_from(&self, values: &[f64], shift: i64) -> Vec<f64> {
        (self.begin..self.end)
            .map(|index| shifted_buffer_value(values, shift, index))
            .collect()
    }
}

fn select_handle_range(
    values_len: usize,
    shift: i64,
    bars: Option<&[Bar]>,
    start_value: &Value,
    count: i64,
) -> Option<HandleSelection> {
    if values_len == 0 || count <= 0 {
        return None;
    }
    if let Value::Datetime(start_time) = start_value {
        let bars = bars?;
        if bars.len() != values_len {
            return None;
        }
        let index = bars.partition_point(|bar| bar.time < *start_time);
        if index >= bars.len() {
            let requested = usize::try_from(count).unwrap_or(usize::MAX);
            let begin = bars.len().saturating_sub(requested);
            let end = bars.len();
            if begin >= end {
                return None;
            }
            return Some(HandleSelection {
                begin: begin as i64,
                end: end as i64,
                date_start: Some(begin),
                source_len: Some(bars.len()),
            });
        }
        let end = index.saturating_add(usize::try_from(count).unwrap_or(usize::MAX));
        let end = end.min(bars.len());
        if end <= index {
            return None;
        }
        return Some(HandleSelection {
            begin: index as i64,
            end: end as i64,
            date_start: Some(index),
            source_len: Some(bars.len()),
        });
    }
    let start = start_value.as_i64().unwrap_or(0);
    let len = values_len as i64;
    let end = len.saturating_sub(start);
    if end <= 0 {
        return None;
    }
    let requested = count.max(0);
    let begin = end.saturating_sub(requested).max(0);
    let domain_end = len.saturating_add(shift.max(0));
    let end = end.min(domain_end);
    if begin >= end {
        return None;
    }
    Some(HandleSelection {
        begin,
        end,
        date_start: None,
        source_len: bars.map(<[Bar]>::len),
    })
}

struct ScopedHost<'a> {
    inner: &'a dyn Host,
    symbol: String,
    period: i32,
}

impl Host for ScopedHost<'_> {
    fn now_ms(&self) -> i64 {
        self.inner.now_ms()
    }
    fn time_zone(&self) -> super::host::TimeZoneOffsets {
        self.inner.time_zone()
    }
    fn last_server_time_secs(&self) -> i64 {
        self.inner.last_server_time_secs()
    }
    fn tick_ms(&self) -> i64 {
        self.inner.tick_ms()
    }
    fn microsecond_count(&self) -> u64 {
        self.inner.microsecond_count()
    }
    fn is_stopped(&self) -> bool {
        self.inner.is_stopped()
    }
    fn chart_id(&self) -> i64 {
        self.inner.chart_id()
    }
    fn symbol(&self) -> &str {
        &self.symbol
    }
    fn period(&self) -> i32 {
        self.period
    }
    fn digits(&self) -> i32 {
        self.inner.digits()
    }
    fn point(&self) -> f64 {
        self.inner.point()
    }
    fn chart_time_price_to_xy(
        &self,
        chart_id: i64,
        sub_window: i32,
        time: i64,
        price: f64,
    ) -> Option<(i32, i32)> {
        self.inner
            .chart_time_price_to_xy(chart_id, sub_window, time, price)
    }
    fn chart_xy_to_time_price(&self, chart_id: i64, x: i32, y: i32) -> Option<(i32, i64, f64)> {
        self.inner.chart_xy_to_time_price(chart_id, x, y)
    }
    fn chart_has_window(&self, chart_id: i64, window: i32) -> bool {
        self.inner.chart_has_window(chart_id, window)
    }
    fn chart_set_symbol_period(&self, chart_id: i64, symbol: &str, period: i32) -> Option<bool> {
        self.inner.chart_set_symbol_period(chart_id, symbol, period)
    }
    fn text_size(
        &self,
        text: &str,
        font: &str,
        size: i32,
        flags: u32,
        angle: i32,
    ) -> Option<(u32, u32)> {
        self.inner.text_size(text, font, size, flags, angle)
    }
    fn bars(&self, symbol: &str, period: i32) -> Option<&[Bar]> {
        self.inner.bars(symbol, period)
    }
    fn history_revision(&self, symbol: &str, period: i32) -> Option<u64> {
        self.inner.history_revision(symbol, period)
    }
    fn symbol_info_double(&self, symbol: &str, property: i32) -> Option<f64> {
        self.inner.symbol_info_double(symbol, property)
    }
    fn symbol_info_integer(&self, symbol: &str, property: i32) -> Option<i64> {
        self.inner.symbol_info_integer(symbol, property)
    }
    fn symbol_info_string(&self, symbol: &str, property: i32) -> Option<String> {
        self.inner.symbol_info_string(symbol, property)
    }
    fn custom_indicator_source(&self, name: &str) -> Option<&str> {
        self.inner.custom_indicator_source(name)
    }
    fn custom_indicator_file(&self, path: &str) -> Option<String> {
        self.inner.custom_indicator_file(path)
    }
}

#[derive(Clone, Copy)]
enum PropertyKind {
    Integer,
    Double,
    String,
}

fn chart_windows_total(interp: &Interpreter<'_>, chart_id: i64) -> i32 {
    let base = interp.host_ref().chart_metrics().windows_total;
    interp.chart.windows_total(chart_id, base)
}

fn chart_indicator_name(interp: &Interpreter<'_>, handle_id: i64, window: i32) -> Option<String> {
    let handle = interp.indicator.handles.get(&handle_id)?;
    match &handle.spec {
        IndicatorSpec::Custom { name, .. } => {
            if window == 0
                && let Some(state) = handle.custom.as_deref()
            {
                let metadata = &state.indicator.metadata;
                if !metadata.separate_window && !metadata.short_name.is_empty() {
                    return Some(metadata.short_name.clone());
                }
            }
            Some(name.clone())
        }
        spec => Some(builtin_indicator_name(spec)),
    }
}

fn builtin_indicator_name(spec: &IndicatorSpec) -> String {
    match spec {
        IndicatorSpec::Ma { period, .. } => format!("MA({period})"),
        IndicatorSpec::Rsi { period, .. } => format!("RSI({period})"),
        IndicatorSpec::Atr { period, .. } => format!("ATR({period})"),
        IndicatorSpec::Macd {
            fast, slow, signal, ..
        } => format!("MACD({fast},{slow},{signal})"),
        IndicatorSpec::Bands { period, .. } => format!("Bands({period})"),
        IndicatorSpec::Stochastic { k, d, slowing, .. } => {
            format!("Stoch({k},{d},{slowing})")
        }
        IndicatorSpec::Adx { period } => format!("ADX({period})"),
        IndicatorSpec::Wpr { period } => format!("%R({period})"),
        IndicatorSpec::DeMarker { period } => format!("DeM({period})"),
        IndicatorSpec::Cci { period, .. } => format!("CCI({period})"),
        IndicatorSpec::StdDev { period, .. } => format!("StdDev({period})"),
        IndicatorSpec::Momentum { period, .. } => format!("Momentum({period})"),
        IndicatorSpec::Obv { .. } => "OBV".to_owned(),
        IndicatorSpec::Volumes { .. } => "Volumes".to_owned(),
        IndicatorSpec::Sar { step, maximum } => format!(
            "SAR({},{})",
            format_double_default(*step),
            format_double_default(*maximum)
        ),
        IndicatorSpec::Envelopes { period, .. } => format!("Env({period})"),
        IndicatorSpec::Rvi { period } => format!("RVI({period})"),
        IndicatorSpec::Mfi { period, .. } => format!("MFI({period})"),
        IndicatorSpec::Fractals => "Fractals".to_owned(),
        IndicatorSpec::Alligator {
            jaw_period,
            teeth_period,
            lips_period,
            ..
        } => format!("Alligator({jaw_period},{teeth_period},{lips_period})"),
        IndicatorSpec::Ao => "AO".to_owned(),
        IndicatorSpec::Ac => "AC".to_owned(),
        IndicatorSpec::Gator {
            jaw_period,
            teeth_period,
            lips_period,
            ..
        } => format!("Gator({jaw_period},{teeth_period},{lips_period})"),
        IndicatorSpec::BwMfi { .. } => "BW MFI".to_owned(),
        IndicatorSpec::Ichimoku {
            tenkan,
            kijun,
            senkou,
        } => format!("Ichimoku({tenkan},{kijun},{senkou})"),
        IndicatorSpec::OsMa {
            fast, slow, signal, ..
        } => format!("OsMA({fast},{slow},{signal})"),
        IndicatorSpec::Force { period, .. } => format!("Force({period})"),
        IndicatorSpec::Ad { .. } => "A/D".to_owned(),
        IndicatorSpec::BearsPower { period } => format!("Bears({period})"),
        IndicatorSpec::BullsPower { period } => format!("Bulls({period})"),
        IndicatorSpec::Chaikin { fast, slow, .. } => format!("CHO({slow},{fast})"),
        IndicatorSpec::Vidya {
            cmo_period,
            ema_period,
            ..
        } => format!("VIDYA({cmo_period},{ema_period})"),
        IndicatorSpec::Custom { name, .. } => name.clone(),
    }
}

fn normalize_chart_id(interp: &Interpreter<'_>, chart_id: i64) -> i64 {
    if chart_id == 0 {
        interp.host_ref().chart_id()
    } else {
        chart_id
    }
}

fn normalize_object_name(name: String) -> String {
    if name.chars().count() <= 63 {
        name
    } else {
        name.chars().take(63).collect()
    }
}

fn parse_chart_and_name(
    interp: &Interpreter<'_>,
    args: &[CallArg],
    span: Span,
) -> Result<(i64, String, usize), Diagnostic> {
    if args.first().is_some_and(|arg| is_string_value(&arg.value)) {
        Ok((
            normalize_chart_id(interp, interp.host_ref().chart_id()),
            normalize_object_name(string(args, 0, span)?),
            1,
        ))
    } else {
        let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
        let name = normalize_object_name(string(args, 1, span)?);
        Ok((chart_id, name, 2))
    }
}

fn find_object_index(interp: &Interpreter<'_>, chart_id: i64, name: &str) -> Option<usize> {
    interp
        .chart
        .objects
        .iter()
        .position(|object| object.chart_id == chart_id && object.name == name)
}

fn parse_chart_filter(
    interp: &Interpreter<'_>,
    args: &[CallArg],
    span: Span,
) -> Result<(i64, i32), Diagnostic> {
    if args.is_empty() {
        return Ok((interp.host_ref().chart_id(), -1));
    }
    if args.len() >= 3 {
        let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
        let _sub_window = integer(args, 1, span)?;
        let type_filter = integer(args, 2, span)? as i32;
        return Ok((chart_id, type_filter));
    }
    if args.len() == 2 {
        let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
        let _sub_window = integer(args, 1, span)?;
        return Ok((chart_id, -1));
    }
    let first = integer(args, 0, span)?;
    if first < 0 {
        Ok((interp.host_ref().chart_id(), first as i32))
    } else {
        Ok((normalize_chart_id(interp, first), -1))
    }
}

fn set_object_property(
    interp: &mut Interpreter<'_>,
    args: &[CallArg],
    span: Span,
    kind: PropertyKind,
) -> Result<bool, Diagnostic> {
    let (chart_id, name, idx) = parse_chart_and_name(interp, args, span)?;
    let property = integer(args, idx, span)? as i32;
    if chart_id != interp.host_ref().chart_id() {
        interp.set_last_error(4101);
        return Ok(false);
    }
    if !object_property_supported(property) {
        push_chart_warning(
            interp,
            span,
            format!(
                "object property {} ({}) is not mapped; stored in the neutral property map",
                object_property_name(property),
                property
            ),
        )?;
    }
    let remaining = args.len().saturating_sub(idx + 1);
    let (modifier, value_index) = if remaining >= 2 {
        (integer(args, idx + 1, span)? as i32, idx + 2)
    } else {
        (0, idx + 1)
    };
    let value = match kind {
        PropertyKind::Integer => SetValue::Integer(integer(args, value_index, span)?),
        PropertyKind::Double => {
            let mut value = number(args, value_index, span)?;
            if property == 1007 {
                // MT5 normalises OBJPROP_ANGLE into [0, 360).
                value = value.rem_euclid(360.0);
            }
            SetValue::Double(value)
        }
        PropertyKind::String => SetValue::String(string(args, value_index, span)?),
    };
    if property == 7 && matches!(kind, PropertyKind::Integer) {
        interp.set_last_error(4003);
        return Ok(false);
    }
    let Some(object_index) = find_object_index(interp, chart_id, &name) else {
        return Ok(true);
    };
    let Some(object) = interp.chart.objects.get(object_index) else {
        return Ok(true);
    };
    let level_count = object_level_count(object);
    if !object_property_applicable(object.object_type, property)
        || !object_property_modifier_applicable(object.object_type, property, modifier, level_count)
        || (property == 1008 && object.object_type != 100)
        || (matches!(property, 1019 | 1020) && object.object_type == 102)
    {
        // Measured on build 6416: setting an inapplicable property (or a
        // modifier outside the object's anchors/levels, or arrow code on a
        // fixed-code arrow type) succeeds without changing the value.
        return Ok(true);
    }
    let Some(object) = interp.chart.objects.get_mut(object_index) else {
        return Ok(false);
    };
    match value {
        SetValue::Integer(value) => {
            if property == 8 {
                set_object_point(object, modifier, Some(value), None);
            } else if property == 200 {
                object.set_integer(200, 0, value);
            } else {
                object.set_integer(property, modifier, value);
            }
        }
        SetValue::Double(value) => {
            if property == 9 {
                set_object_point(object, modifier, None, Some(value));
            } else {
                object.set_double(property, modifier, value);
            }
        }
        SetValue::String(value) => object.set_string(property, modifier, value),
    }
    interp.push_output(RuntimeOutput::ChartObjectChanged(name))?;
    Ok(true)
}

enum SetValue {
    Integer(i64),
    Double(f64),
    String(String),
}

fn set_object_point(
    object: &mut ChartObject,
    modifier: i32,
    time: Option<i64>,
    price: Option<f64>,
) {
    let slot = modifier.max(0) as usize;
    let fallback = object.points.first().copied().unwrap_or((0, 0.0));
    while object.points.len() <= slot {
        object.points.push(fallback);
    }
    if let Some(point) = object.points.get_mut(slot) {
        if let Some(time) = time {
            point.0 = time;
        }
        if let Some(price) = price {
            point.1 = price;
        }
    }
}

fn get_object_property(
    interp: &mut Interpreter<'_>,
    args: &[CallArg],
    span: Span,
    kind: PropertyKind,
) -> Result<Value, Diagnostic> {
    let (chart_id, name, idx) = parse_chart_and_name(interp, args, span)?;
    let property = integer(args, idx, span)? as i32;
    if chart_id != interp.host_ref().chart_id() {
        interp.set_last_error(4101);
        return Ok(neutral_property_value(kind));
    }
    if !object_property_supported(property) {
        push_chart_warning(
            interp,
            span,
            format!(
                "object property {} ({}) is not mapped; returning the neutral fallback value",
                object_property_name(property),
                property
            ),
        )?;
    }
    let modifier = if args.len() > idx + 1 {
        integer(args, idx + 1, span)? as i32
    } else {
        0
    };
    let Some(object) = find_object_index(interp, chart_id, &name)
        .and_then(|index| interp.chart.objects.get(index))
    else {
        interp.set_last_error(4203);
        return Ok(neutral_property_value(kind));
    };
    if !object_property_supported(property) {
        interp.set_last_error(4203);
        return Ok(neutral_property_value(kind));
    }
    let level_count = object_level_count(object);
    if !object_property_applicable(object.object_type, property)
        || !object_property_modifier_applicable(object.object_type, property, modifier, level_count)
    {
        interp.set_last_error(4203);
        return Ok(neutral_property_value(kind));
    }
    Ok(match kind {
        PropertyKind::Integer => {
            let stored = if property == 8 {
                None
            } else if property == 200 {
                object.integer_property(200, 0)
            } else {
                object.integer_property(property, modifier)
            };
            Value::Int(stored.unwrap_or_else(|| {
                object_default_integer(
                    object.object_type,
                    property,
                    modifier,
                    &object.points,
                    interp.host_ref().period(),
                )
            }))
        }
        PropertyKind::Double => {
            let value = if property == 9 {
                object_point(object.object_type, &object.points, modifier)
                    .map_or(0.0, |(_, price)| price)
            } else {
                object
                    .double_property(property, modifier)
                    .unwrap_or_else(|| {
                        object_default_double(
                            object.object_type,
                            property,
                            modifier,
                            &object.points,
                        )
                    })
            };
            Value::Float(value)
        }
        PropertyKind::String => {
            let value = object
                .string_property(property, modifier)
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    object_default_string(&object.name, object.object_type, property, modifier)
                        .to_owned()
                });
            Value::String(value)
        }
    })
}

fn neutral_property_value(kind: PropertyKind) -> Value {
    match kind {
        PropertyKind::Integer => Value::Int(0),
        PropertyKind::Double => Value::Float(0.0),
        PropertyKind::String => Value::String(String::new()),
    }
}

struct ObjectLine {
    start: (i64, f64),
    end: (i64, f64),
    allow_rays: bool,
    ray_left: bool,
    ray_right: bool,
    /// Plain lines return raw anchor times for exact endpoint prices; computed channels map
    /// those queries to bar times inside the raw anchor range instead.
    raw_endpoints: bool,
}

impl ObjectLine {
    fn price_at_position(&self, start_pos: i64, end_pos: i64, position: i64) -> f64 {
        let span = (end_pos - start_pos) as f64;
        if span == 0.0 {
            return self.start.1;
        }
        let ratio = (position - start_pos) as f64 / span;
        self.start.1 + ratio * (self.end.1 - self.start.1)
    }
}

fn channel_line(
    interp: &Interpreter<'_>,
    object: &ChartObject,
    line_id: i32,
) -> Option<ObjectLine> {
    if !(0..=2).contains(&line_id) {
        return None;
    }
    let first = *object.points.first()?;
    let second = *object.points.get(1)?;
    if first.0 == second.0 {
        return None;
    }
    if first.0 > second.0 {
        // Reversed anchors are not fitted; MT5 exposes the straight anchor line on all three
        // line ids for both channel objects.
        return Some(ObjectLine {
            start: first,
            end: second,
            allow_rays: false,
            ray_left: false,
            ray_right: false,
            raw_endpoints: true,
        });
    }
    let start_position = chart_bar_position(interp, first.0)?;
    let end_position = chart_bar_position(interp, second.0)?;
    if start_position >= end_position {
        return None;
    }
    let host = interp.host_ref();
    let bars = host.bars(host.symbol(), host.period())?;
    let start_index = usize::try_from(start_position).ok()?;
    let end_index = usize::try_from(end_position).ok()?;
    let selected = bars.get(start_index..=end_index)?;
    if selected.len() < 2 {
        return None;
    }
    let count = selected.len() as f64;
    let mean_x = (count - 1.0) / 2.0;
    let mean_y = selected.iter().map(|bar| bar.close).sum::<f64>() / count;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for (index, bar) in selected.iter().enumerate() {
        let dx = index as f64 - mean_x;
        sxx += dx * dx;
        sxy += dx * (bar.close - mean_y);
    }
    if sxx == 0.0 {
        return None;
    }
    let slope = sxy / sxx;
    let intercept = mean_y - slope * mean_x;
    let fitted = |position: f64| intercept + slope * position;
    let width = if object.object_type == 7 {
        // OBJ_REGRESSION's channel half-width is the largest close residual from the fit.
        selected
            .iter()
            .enumerate()
            .map(|(index, bar)| (bar.close - fitted(index as f64)).abs())
            .fold(0.0_f64, f64::max)
    } else {
        // OBJ_STDDEVCHANNEL uses the population standard deviation of the closes.
        (selected
            .iter()
            .map(|bar| {
                let deviation = bar.close - mean_y;
                deviation * deviation
            })
            .sum::<f64>()
            / count)
            .sqrt()
    };
    let offset = match line_id {
        0 => 0.0,
        1 => width,
        2 => -width,
        _ => return None,
    };
    Some(ObjectLine {
        start: (first.0, fitted(0.0) + offset),
        end: (second.0, fitted((selected.len() - 1) as f64) + offset),
        allow_rays: false,
        ray_left: false,
        ray_right: false,
        raw_endpoints: false,
    })
}

fn object_line(interp: &Interpreter<'_>, object: &ChartObject, line_id: i32) -> Option<ObjectLine> {
    if matches!(object.object_type, 6 | 7) {
        return channel_line(interp, object, line_id);
    }
    let first = object.points.first().copied()?;
    let second = object.points.get(1).copied().unwrap_or(first);
    let (start, end) = match object.object_type {
        // OBJ_TREND, OBJ_GANNLINE and OBJ_FIBO all expose one line through their
        // first two anchor points on MT5 build 6416.
        2 | 9 | 12 => {
            if line_id != 0 {
                return None;
            }
            (first, second)
        }
        // OBJ_TRENDBYANGLE accepts rays and exposes its anchor line; a single anchor has no
        // queryable span. OBJ_ARROWED_LINE behaves as a plain line and ignores ray properties.
        3 | 108 => {
            if line_id != 0 {
                return None;
            }
            (first, second)
        }
        // OBJ_CHANNEL has two lines: the second starts at the third anchor and is
        // the first line's time/price span shifted to that anchor.
        5 => match line_id {
            0 => (first, second),
            1 => {
                let offset = object.points.get(2).copied().unwrap_or(first);
                let end = (
                    offset.0.saturating_add(second.0.saturating_sub(first.0)),
                    offset.1 + (second.1 - first.1),
                );
                (offset, end)
            }
            _ => return None,
        },
        _ => return None,
    };
    let allow_rays = matches!(object.object_type, 2 | 3);
    let ray_left = allow_rays && object.integer_property(1003, 0).unwrap_or(0) != 0;
    let ray_right = allow_rays && object.integer_property(1004, 0).unwrap_or(0) != 0;
    Some(ObjectLine {
        start,
        end,
        allow_rays,
        ray_left,
        ray_right,
        raw_endpoints: true,
    })
}

/// How bars follow each other past the ends of the loaded history.
#[derive(Clone, Copy)]
enum BarGrid {
    Seconds(i64),
    /// Monthly and longer bars open at the start of a calendar month.
    Months(i64),
}

impl BarGrid {
    fn of(interp: &Interpreter<'_>) -> Option<Self> {
        let period = interp.host_ref().period();
        if period & !0x1FFF == 0xC000 {
            let months = i64::from(period & 0x1FFF);
            return (months > 0).then_some(Self::Months(months));
        }
        let seconds = period_seconds(interp, period);
        (seconds > 0).then_some(Self::Seconds(seconds))
    }

    /// Whole bars from the bar opening at `from` to the bar holding `time`.
    fn steps(self, from: i64, time: i64) -> i64 {
        match self {
            Self::Seconds(seconds) => time.saturating_sub(from).div_euclid(seconds),
            Self::Months(months) => month_index(time)
                .saturating_sub(month_index(from))
                .div_euclid(months),
        }
    }

    /// The opening time `count` bars after (or before) the bar opening at `from`.
    fn advance(self, from: i64, count: i64) -> Option<i64> {
        match self {
            Self::Seconds(seconds) => from.checked_add(count.checked_mul(seconds)?),
            Self::Months(months) => {
                let index = month_index(from).checked_add(count.checked_mul(months)?)?;
                let year = index.div_euclid(12);
                if year.unsigned_abs() > 1_000_000 {
                    return None;
                }
                days_from_civil(year, index.rem_euclid(12) + 1, 1)
                    .checked_mul(86_400)?
                    .checked_add(from.rem_euclid(86_400))
            }
        }
    }
}

fn month_index(time: i64) -> i64 {
    let (year, month, _) = civil_from_days(time.div_euclid(86_400));
    year.saturating_mul(12).saturating_add(month - 1)
}

/// The bar holding `time`, counted from the first loaded bar; negative before it, and past
/// the last index after it. The host may hold only the newest part of the history, so both
/// ends continue on the period's grid.
fn chart_bar_position(interp: &Interpreter<'_>, time: i64) -> Option<i64> {
    let host = interp.host_ref();
    let bars = host.bars(host.symbol(), host.period())?;
    let first = bars.first()?;
    let last = bars.last()?;
    let last_position = i64::try_from(bars.len()).ok()?.checked_sub(1)?;
    if time < first.time {
        return Some(BarGrid::of(interp)?.steps(first.time, time));
    }
    if time > last.time
        && let Some(grid) = BarGrid::of(interp)
    {
        let after = grid.steps(last.time, time);
        if after > 0 {
            return Some(last_position.saturating_add(after));
        }
    } else if time > last.time {
        return None;
    }
    let count = bars.partition_point(|bar| bar.time <= time);
    i64::try_from(count).ok()?.checked_sub(1)
}

fn chart_bar_time(interp: &Interpreter<'_>, position: i64) -> Option<i64> {
    let host = interp.host_ref();
    let bars = host.bars(host.symbol(), host.period())?;
    let first = bars.first()?;
    let last = bars.last()?;
    if position < 0 {
        return BarGrid::of(interp)?.advance(first.time, position);
    }
    if let Some(bar) = bars.get(usize::try_from(position).ok()?) {
        return Some(bar.time);
    }
    let last_position = i64::try_from(bars.len()).ok()?.checked_sub(1)?;
    BarGrid::of(interp)?.advance(last.time, position.checked_sub(last_position)?)
}

fn valid_line_bars(
    interp: &Interpreter<'_>,
    min_time: i64,
    max_time: i64,
    low_position: i64,
    high_position: i64,
) -> Option<(i64, i64)> {
    let low = low_position.min(high_position);
    let high = low_position.max(high_position);
    let mut start = low;
    let mut end = high.saturating_add(1);
    while start < end {
        let middle = start + (end - start) / 2;
        if chart_bar_time(interp, middle)? >= min_time {
            end = middle;
        } else {
            start = middle.saturating_add(1);
        }
    }
    let first = start;
    if first > high {
        return None;
    }
    let mut start = first;
    let mut end = high.saturating_add(1);
    while start < end {
        let middle = start + (end - start) / 2;
        if chart_bar_time(interp, middle)? <= max_time {
            start = middle.saturating_add(1);
        } else {
            end = middle;
        }
    }
    let last = start.checked_sub(1)?;
    if last < first {
        return None;
    }
    Some((first, last))
}

fn object_value_by_time(
    interp: &Interpreter<'_>,
    object: &ChartObject,
    line_id: i32,
    time: i64,
) -> Option<f64> {
    let line = object_line(interp, object, line_id)?;
    let (start_time, start_price) = line.start;
    let (end_time, end_price) = line.end;
    let min_time = start_time.min(end_time);
    let max_time = start_time.max(end_time);
    if time < min_time {
        if !(line.allow_rays && line.ray_left) {
            return None;
        }
    } else if time > max_time && !(line.allow_rays && line.ray_right) {
        return None;
    }
    let start_position = chart_bar_position(interp, start_time)?;
    let end_position = chart_bar_position(interp, end_time)?;
    let time_position = chart_bar_position(interp, time)?;
    if start_position == end_position {
        return None;
    }
    let ratio = (time_position - start_position) as f64 / (end_position - start_position) as f64;
    Some(start_price + ratio * (end_price - start_price))
}

fn object_time_by_value(
    interp: &Interpreter<'_>,
    object: &ChartObject,
    line_id: i32,
    value: f64,
) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    let line = object_line(interp, object, line_id)?;
    let (start_time, start_price) = line.start;
    let (end_time, end_price) = line.end;
    if start_time == end_time || start_price == end_price {
        return None;
    }
    if line.raw_endpoints {
        if value == start_price {
            return Some(start_time);
        }
        if value == end_price {
            return Some(end_time);
        }
    }
    let start_position = chart_bar_position(interp, start_time)?;
    let end_position = chart_bar_position(interp, end_time)?;
    let (min_time, max_time) = (start_time.min(end_time), start_time.max(end_time));
    let (left_price, right_price) = if start_time <= end_time {
        (start_price, end_price)
    } else {
        (end_price, start_price)
    };
    let (min_price, max_price) = (start_price.min(end_price), start_price.max(end_price));
    let extrapolating = value < min_price || value > max_price;
    let ray_allowed = if extrapolating {
        if !line.allow_rays {
            return None;
        }
        let want_left = if left_price <= right_price {
            value < min_price
        } else {
            value > max_price
        };
        if want_left {
            line.ray_left
        } else {
            line.ray_right
        }
    } else {
        false
    };
    if extrapolating && !ray_allowed {
        return None;
    }
    if start_position == end_position {
        return chart_bar_time(interp, start_position);
    }
    let (first_valid, last_valid) =
        valid_line_bars(interp, min_time, max_time, start_position, end_position)?;
    if !extrapolating {
        let price_at_first = line.price_at_position(start_position, end_position, first_valid);
        let price_at_last = line.price_at_position(start_position, end_position, last_valid);
        let low = price_at_first.min(price_at_last);
        let high = price_at_first.max(price_at_last);
        if value < low || value > high {
            return None;
        }
    }
    let ratio = (value - start_price) / (end_price - start_price);
    let position = start_position as f64 + ratio * (end_position - start_position) as f64;
    // Nearest bar; the tiny relative nudge keeps fractions measured on half-bar
    // boundaries from slipping a bar through binary division residue.
    let epsilon = 1e-9_f64.max(position.abs() * 1e-12);
    let mut rounded = (position + 0.5 + epsilon).floor() as i64;
    if !extrapolating {
        rounded = rounded.clamp(first_valid, last_valid);
    }
    chart_bar_time(interp, rounded)
}

fn chart_property_head(
    interp: &Interpreter<'_>,
    args: &[CallArg],
    span: Span,
) -> Result<(i64, i32), Diagnostic> {
    let chart_id = normalize_chart_id(interp, integer(args, 0, span)?);
    let property = integer(args, 1, span)? as i32;
    Ok((chart_id, property))
}

fn push_chart_warning(
    interp: &mut Interpreter<'_>,
    span: Span,
    message: String,
) -> Result<(), Diagnostic> {
    let diagnostic = Diagnostic::warning(Code::UnsupportedFeature, span, message);
    interp.push_output(RuntimeOutput::Warning(diagnostic))?;
    Ok(())
}
