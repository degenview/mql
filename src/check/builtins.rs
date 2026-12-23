//! Built-in functions, constants, predefined variables and built-in type names.
//!
//! Signatures are intentionally permissive where the engine does not yet implement the function
//! (stages 3-5 add exact behaviour); arity and result types for the common indicator API are
//! modelled so type checking gives useful diagnostics.

use std::collections::HashMap;

use crate::check::const_eval::ConstValue;
use crate::check::types::{BuiltinStruct, Type};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParamKind {
    Any,
    Number,
    Integer,
    Bool,
    String,
    Array,
    Color,
    Datetime,
}

impl ParamKind {
    pub fn accepts(self, ty: &Type) -> bool {
        if matches!(ty, Type::Error | Type::Template(_) | Type::Null) {
            return true;
        }
        match self {
            Self::Any => true,
            Self::Number => ty.is_numeric(),
            Self::Integer => ty.is_integer() || matches!(ty, Type::Enum(_)),
            Self::Bool => matches!(ty, Type::Bool) || ty.is_numeric(),
            Self::String => matches!(ty, Type::String | Type::Null),
            Self::Array => matches!(ty, Type::Array(_)),
            Self::Color => matches!(ty, Type::Color) || ty.is_numeric(),
            Self::Datetime => matches!(ty, Type::Datetime) || ty.is_numeric(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ret {
    Void,
    Bool,
    Int,
    Long,
    Ulong,
    Double,
    String,
    Datetime,
    Color,
}

impl Ret {
    pub fn ty(self) -> Type {
        match self {
            Self::Void => Type::Void,
            Self::Bool => Type::Bool,
            Self::Int => Type::Int,
            Self::Long => Type::Long,
            Self::Ulong => Type::Ulong,
            Self::Double => Type::Double,
            Self::String => Type::String,
            Self::Datetime => Type::Datetime,
            Self::Color => Type::Color,
        }
    }
}

#[derive(Clone, Debug)]
pub struct BuiltinFunction {
    pub name: &'static str,
    pub params: Vec<ParamKind>,
    pub min_args: usize,
    pub variadic: bool,
    pub ret: Ret,
}

/// Built-in function signatures, keyed by name.
pub fn builtin_functions() -> HashMap<&'static str, BuiltinFunction> {
    use ParamKind::*;
    let mut map = HashMap::new();
    let mut add =
        |name: &'static str, params: &[ParamKind], min_args: usize, variadic: bool, ret: Ret| {
            map.insert(
                name,
                BuiltinFunction {
                    name,
                    params: params.to_vec(),
                    min_args,
                    variadic,
                    ret,
                },
            );
        };

    // ---- Math ----
    for name in [
        "MathAbs",
        "MathArccos",
        "MathArcsin",
        "MathArctan",
        "MathCeil",
        "MathCos",
        "MathExp",
        "MathFloor",
        "MathLog",
        "MathLog10",
        "MathRound",
        "MathSin",
        "MathSqrt",
        "MathTan",
    ] {
        add(name, &[Number], 1, false, Ret::Double);
    }
    for name in [
        "MathMax", "MathMin", "MathMod", "MathPow", "MathMin", "MathRand",
    ] {
        if name == "MathRand" {
            continue;
        }
        add(name, &[Number, Number], 2, false, Ret::Double);
    }
    add("MathRand", &[], 0, false, Ret::Int);
    add("MathSrand", &[Integer], 1, false, Ret::Void);
    add("MathIsValidNumber", &[Number], 1, false, Ret::Bool);

    // ---- Strings ----
    add("StringLen", &[String], 1, false, Ret::Int);
    add(
        "StringSubstr",
        &[String, Integer, Integer],
        2,
        false,
        Ret::String,
    );
    add("StringFind", &[String, String, Integer], 2, false, Ret::Int);
    add("StringReplace", &[Any, Any, Any], 3, false, Ret::Int);
    add("StringSplit", &[String, Any, Any], 3, false, Ret::Int);
    add("StringFormat", &[String], 1, true, Ret::String);
    add("StringConcatenate", &[], 0, true, Ret::String);
    for name in [
        "StringTrimLeft",
        "StringTrimRight",
        "StringToLower",
        "StringToUpper",
    ] {
        add(name, &[String], 1, false, Ret::String);
    }
    add("StringGetCharacter", &[String, Integer], 2, false, Ret::Int);
    add(
        "StringSetCharacter",
        &[Any, Integer, Integer],
        3,
        false,
        Ret::Bool,
    );
    add("StringBufferLen", &[String], 1, false, Ret::Int);
    add("StringFill", &[Any, Integer, Integer], 3, false, Ret::Bool);
    add("StringReserve", &[Any, Integer], 2, false, Ret::Bool);
    add("StringInit", &[Any, Integer, Integer], 3, false, Ret::Bool);
    add("StringCompare", &[String, String, Bool], 2, false, Ret::Int);
    add("StringToDouble", &[String], 1, false, Ret::Double);
    add("StringToInteger", &[String], 1, false, Ret::Long);
    add("StringToTime", &[String], 1, false, Ret::Datetime);

    // ---- Conversion ----
    add("DoubleToString", &[Number, Integer], 1, false, Ret::String);
    add("NormalizeDouble", &[Number, Integer], 2, false, Ret::Double);
    add(
        "IntegerToString",
        &[Integer, Integer, Integer],
        1,
        false,
        Ret::String,
    );
    add("CharToString", &[Integer], 1, false, Ret::String);
    add("ShortToString", &[Integer], 1, false, Ret::String);
    for name in [
        "StringToCharArray",
        "CharArrayToString",
        "ShortArrayToString",
        "StringToShortArray",
    ] {
        add(
            name,
            &[Any, Any, Integer, Integer],
            1,
            false,
            if name == "CharArrayToString" || name == "ShortArrayToString" {
                Ret::String
            } else {
                Ret::Int
            },
        );
    }
    add("ColorToString", &[Color, Bool], 1, false, Ret::String);
    add("StringToColor", &[String], 1, false, Ret::Color);
    add("EnumToString", &[Any], 1, false, Ret::String);
    add("TimeToString", &[Datetime, Integer], 1, false, Ret::String);
    add("TimeToStruct", &[Datetime, Any], 2, false, Ret::Bool);
    add("StructToTime", &[Any], 1, false, Ret::Datetime);
    add("ColorToARGB", &[Color, Bool], 1, false, Ret::Ulong);
    add("ColorToPRGB", &[Color, Any, Any, Any], 1, true, Ret::Int);

    // ---- Arrays ----
    add("ArrayResize", &[Any, Integer, Integer], 2, false, Ret::Int);
    add("ArraySize", &[Array], 1, false, Ret::Int);
    add("ArrayRange", &[Array, Integer], 2, false, Ret::Int);
    add("ArraySetAsSeries", &[Array, Bool], 2, false, Ret::Bool);
    add("ArrayGetAsSeries", &[Array], 1, false, Ret::Bool);
    add("ArrayIsSeries", &[Array], 1, false, Ret::Bool);
    add("ArrayIsDynamic", &[Array], 1, false, Ret::Bool);
    add("ArrayInitialize", &[Any, Number], 2, false, Ret::Int);
    add(
        "ArrayFill",
        &[Any, Integer, Integer, Number],
        4,
        false,
        Ret::Int,
    );
    add(
        "ArrayCopy",
        &[Any, Any, Integer, Integer, Integer],
        2,
        false,
        Ret::Int,
    );
    add("ArraySort", &[Any], 1, true, Ret::Bool);
    add("ArrayBsearch", &[Any, Number], 2, true, Ret::Int);
    add("ArrayMaximum", &[Any, Integer, Integer], 1, true, Ret::Int);
    add("ArrayMinimum", &[Any, Integer, Integer], 1, true, Ret::Int);
    add("ArrayInsert", &[Any, Integer, Any], 3, false, Ret::Bool);
    add("ArrayRemove", &[Any, Integer, Integer], 3, false, Ret::Bool);
    add("ArrayReverse", &[Any], 1, true, Ret::Bool);
    add("ArraySwap", &[Any, Integer, Integer], 3, false, Ret::Bool);
    add("ArrayFree", &[Any], 1, false, Ret::Void);

    // ---- Date and time ----
    for name in ["TimeCurrent", "TimeLocal", "TimeGMT", "TimeTradeServer"] {
        add(name, &[], 0, false, Ret::Datetime);
    }
    for name in [
        "TimeDay",
        "TimeDayOfWeek",
        "TimeHour",
        "TimeMinute",
        "TimeMonth",
        "TimeSeconds",
        "TimeYear",
        "TimeDayOfYear",
    ] {
        add(name, &[Datetime], 0, false, Ret::Int);
    }

    // ---- Common ----
    add("Print", &[], 0, true, Ret::Void);
    add("PrintFormat", &[String], 1, true, Ret::Void);
    add("Comment", &[], 0, true, Ret::Void);
    add("Alert", &[], 0, true, Ret::Void);
    add("GetLastError", &[], 0, false, Ret::Int);
    add("ResetLastError", &[], 0, false, Ret::Void);
    add("SetUserError", &[Integer], 1, false, Ret::Bool);
    add("GetTickCount", &[], 0, false, Ret::Int);
    add("GetTickCount64", &[], 0, false, Ret::Long);
    add("GetMicrosecondCount", &[], 0, false, Ret::Ulong);
    add("IsStopped", &[], 0, false, Ret::Bool);
    add("UninitializeReason", &[], 0, false, Ret::Int);
    for name in ["TerminalInfoInteger", "MQLInfoInteger"] {
        add(name, &[Integer], 1, false, Ret::Long);
    }
    add("TerminalInfoDouble", &[Integer], 1, false, Ret::Double);
    for name in ["TerminalInfoString", "MQLInfoString"] {
        add(name, &[Integer], 1, false, Ret::String);
    }

    // ---- Indicator host ----
    add(
        "SetIndexBuffer",
        &[Integer, Array, Integer],
        3,
        false,
        Ret::Bool,
    );
    add(
        "PlotIndexSetInteger",
        &[Integer, Integer, Any, Any],
        3,
        false,
        Ret::Bool,
    );
    add(
        "PlotIndexSetDouble",
        &[Integer, Integer, Number],
        3,
        false,
        Ret::Bool,
    );
    add(
        "PlotIndexSetString",
        &[Integer, Integer, String],
        3,
        false,
        Ret::Bool,
    );
    add(
        "PlotIndexGetInteger",
        &[Integer, Integer, Integer],
        2,
        false,
        Ret::Long,
    );
    add(
        "PlotIndexGetDouble",
        &[Integer, Integer],
        2,
        false,
        Ret::Double,
    );
    add(
        "PlotIndexGetString",
        &[Integer, Integer, Integer],
        2,
        false,
        Ret::String,
    );
    add("IndicatorSetInteger", &[Integer, Any], 2, false, Ret::Bool);
    add(
        "IndicatorSetDouble",
        &[Integer, Number],
        2,
        false,
        Ret::Bool,
    );
    add(
        "IndicatorSetString",
        &[Integer, String],
        2,
        false,
        Ret::Bool,
    );
    add(
        "IndicatorParameters",
        &[Integer, Any, Any],
        1,
        false,
        Ret::Int,
    );
    add("IndicatorRelease", &[Integer], 1, false, Ret::Bool);
    for name in [
        "Bars",
        "BarsCalculated",
        "SeriesInfoInteger",
        "CopyRates",
        "CopyTime",
        "CopyOpen",
        "CopyHigh",
        "CopyLow",
        "CopyClose",
        "CopyTickVolume",
        "CopyRealVolume",
        "CopySpread",
        "CopySeries",
        "CopyBuffer",
        "iTime",
        "iOpen",
        "iHigh",
        "iLow",
        "iClose",
        "iTickVolume",
        "iRealVolume",
        "iVolume",
        "iSpread",
        "iBars",
        "iBarShift",
        "iHighest",
        "iLowest",
    ] {
        let ret = match name {
            "iTime" => Ret::Datetime,
            "iOpen" | "iHigh" | "iLow" | "iClose" => Ret::Double,
            "iTickVolume" | "iRealVolume" | "iVolume" => Ret::Long,
            "SeriesInfoInteger" => Ret::Long,
            _ => Ret::Int,
        };
        add(name, &[], 0, true, ret);
    }
    for name in [
        "iMA",
        "iRSI",
        "iATR",
        "iMACD",
        "iBands",
        "iStochastic",
        "iADX",
        "iCCI",
        "iStdDev",
        "iMomentum",
        "iOBV",
        "iVolumes",
        "iSAR",
        "iCustom",
    ] {
        add(name, &[Any, Any, Any, Any, Any, Any], 2, true, Ret::Int);
    }
    add("Symbol", &[], 0, false, Ret::String);
    add("Period", &[], 0, false, Ret::Int);
    add("Digits", &[], 0, false, Ret::Int);
    add("Point", &[], 0, false, Ret::Double);
    add(
        "SymbolInfoDouble",
        &[String, Integer],
        2,
        false,
        Ret::Double,
    );
    add("SymbolInfoInteger", &[String, Integer], 2, false, Ret::Long);
    add(
        "SymbolInfoString",
        &[String, Integer],
        2,
        false,
        Ret::String,
    );
    add("SymbolInfoTick", &[String, Any], 2, false, Ret::Bool);
    add("EventSetTimer", &[Integer], 1, false, Ret::Bool);
    add("EventSetMillisecondTimer", &[Integer], 1, false, Ret::Bool);
    add("EventKillTimer", &[], 0, false, Ret::Bool);
    add("EventChartCustom", &[Any], 1, true, Ret::Bool);

    // ---- Chart objects (stage 5) ----
    add("ObjectCreate", &[], 0, true, Ret::Bool);
    add("ObjectDelete", &[], 0, true, Ret::Bool);
    add("ObjectFind", &[Any], 1, true, Ret::Int);
    add("ObjectName", &[Any, Integer], 1, false, Ret::String);
    add("ObjectsTotal", &[Any, Integer], 0, false, Ret::Int);
    add("ObjectsDeleteAll", &[], 0, true, Ret::Int);
    for name in [
        "ObjectSetInteger",
        "ObjectSetDouble",
        "ObjectSetString",
        "ObjectMove",
        "ObjectGetInteger",
        "ObjectGetDouble",
        "ObjectGetString",
        "ObjectGetTimeByValue",
        "ObjectGetValueByTime",
    ] {
        let ret = if name.starts_with("ObjectGet") {
            if name == "ObjectGetDouble" || name == "ObjectGetValueByTime" {
                Ret::Double
            } else if name == "ObjectGetString" {
                Ret::String
            } else {
                Ret::Long
            }
        } else {
            Ret::Bool
        };
        add(name, &[], 0, true, ret);
    }
    add("ChartRedraw", &[Any], 0, false, Ret::Void);
    add("ChartID", &[], 0, false, Ret::Long);
    add("ChartWindowFind", &[], 0, true, Ret::Int);
    for name in [
        "ChartGetInteger",
        "ChartGetDouble",
        "ChartGetString",
        "ChartSetInteger",
        "ChartSetDouble",
        "ChartSetString",
    ] {
        let ret = if name == "ChartGetDouble" {
            Ret::Double
        } else if name == "ChartGetString" {
            Ret::String
        } else if name.starts_with("ChartGet") {
            Ret::Long
        } else {
            Ret::Bool
        };
        add(name, &[], 0, true, ret);
    }

    // Any other name in the documented glossary stays callable until its stage implements it.
    for name in crate::symbols::BUILTIN_FUNCTIONS {
        map.entry(*name).or_insert_with(|| BuiltinFunction {
            name,
            params: Vec::new(),
            min_args: 0,
            variadic: true,
            ret: Ret::Int,
        });
    }
    map
}

/// Built-in type names (enumerations and structures). Built-in enums are integer-compatible in
/// MQL5 and are typed as `int` until their constants are modelled; built-in structs have fields.
pub fn builtin_type(name: &str) -> Option<Type> {
    let builtin_struct = match name {
        "MqlRates" => Some(BuiltinStruct::MqlRates),
        "MqlTick" => Some(BuiltinStruct::MqlTick),
        "MqlDateTime" => Some(BuiltinStruct::MqlDateTime),
        _ => None,
    };
    if let Some(builtin) = builtin_struct {
        return Some(Type::BuiltinStruct(builtin));
    }
    let enum_names = [
        "ENUM_APPLIED_PRICE",
        "ENUM_TIMEFRAMES",
        "ENUM_MA_METHOD",
        "ENUM_INDEXBUFFER_TYPE",
        "ENUM_DRAW_TYPE",
        "ENUM_PLOT_PROPERTY_INTEGER",
        "ENUM_PLOT_PROPERTY_DOUBLE",
        "ENUM_PLOT_PROPERTY_STRING",
        "ENUM_INDICATOR_PROPERTY_INTEGER",
        "ENUM_INDICATOR_PROPERTY_DOUBLE",
        "ENUM_INDICATOR_PROPERTY_STRING",
        "ENUM_OBJECT",
        "ENUM_OBJECT_PROPERTY_INTEGER",
        "ENUM_OBJECT_PROPERTY_DOUBLE",
        "ENUM_OBJECT_PROPERTY_STRING",
        "ENUM_CHART_PROPERTY_INTEGER",
        "ENUM_CHART_PROPERTY_DOUBLE",
        "ENUM_CHART_PROPERTY_STRING",
        "ENUM_CHART_EVENT",
        "ENUM_CHART_MODE",
        "ENUM_CHART_FOREGROUND",
        "ENUM_SERIES_INFO_INTEGER",
        "ENUM_SYMBOL_INFO_DOUBLE",
        "ENUM_SYMBOL_INFO_INTEGER",
        "ENUM_SYMBOL_INFO_STRING",
        "ENUM_TERMINAL_INFO_INTEGER",
        "ENUM_TERMINAL_INFO_DOUBLE",
        "ENUM_TERMINAL_INFO_STRING",
        "ENUM_MQL_INFO_INTEGER",
        "ENUM_MQL_INFO_STRING",
        "ENUM_ACCOUNT_INFO_DOUBLE",
        "ENUM_ACCOUNT_INFO_INTEGER",
        "ENUM_ACCOUNT_INFO_STRING",
        "ENUM_ORDER_TYPE",
        "ENUM_ORDER_TYPE_FILLING",
        "ENUM_ORDER_TYPE_TIME",
        "ENUM_DEAL_TYPE",
        "ENUM_POSITION_TYPE",
        "ENUM_TRADE_REQUEST_ACTIONS",
        "ENUM_INIT_RETCODE",
        "ENUM_LINE_STYLE",
        "ENUM_LINE_END",
        "ENUM_CALENDAR_EVENT_IMPORTANCE",
        "ENUM_TIMEFRAME_MODE",
    ];
    if enum_names.contains(&name) {
        return Some(Type::Int);
    }
    None
}

/// Built-in variables, constants and color names.
pub fn builtin_values() -> Vec<(&'static str, Type, ConstValue)> {
    let mut values: Vec<(&'static str, Type, ConstValue)> = Vec::new();
    let mut add = |name: &'static str, ty: Type, value: ConstValue| {
        values.push((name, ty, value));
    };
    let int = |value: i128| ConstValue::Int(value);

    // Predefined variables.
    add("_Digits", Type::Int, int(0));
    add("_Point", Type::Double, ConstValue::Float(0.0));
    add("_Period", Type::Int, int(0));
    add(
        "_Symbol",
        Type::String,
        ConstValue::String(crate::intern::Symbol::EMPTY),
    );
    add("_Bars", Type::Int, int(0));
    add("_LastError", Type::Int, int(0));
    add("_RandomSeed", Type::Int, int(0));
    add("_StopFlag", Type::Bool, ConstValue::Bool(false));
    add("_UninitReason", Type::Int, int(0));
    add("_AppliedTo", Type::Int, int(0));
    add("_IsX64", Type::Bool, ConstValue::Bool(true));

    // Common numeric and sentinel constants.
    add("EMPTY_VALUE", Type::Double, ConstValue::Float(f64::NAN));
    add("INVALID_HANDLE", Type::Int, int(-1));
    add("WHOLE_ARRAY", Type::Int, int(-1));
    add(
        "M_PI",
        Type::Double,
        ConstValue::Float(std::f64::consts::PI),
    );
    add("DBL_EPSILON", Type::Double, ConstValue::Float(f64::EPSILON));
    add(
        "FLT_EPSILON",
        Type::Double,
        ConstValue::Float(f64::from(f32::EPSILON)),
    );
    add("DBL_MAX", Type::Double, ConstValue::Float(f64::MAX));
    add(
        "DBL_MIN",
        Type::Double,
        ConstValue::Float(f64::MIN_POSITIVE),
    );
    add("DBL_DIG", Type::Int, int(15));
    add("CHAR_MIN", Type::Int, int(-128));
    add("CHAR_MAX", Type::Int, int(127));
    add("UCHAR_MAX", Type::Int, int(255));
    add("SHRT_MIN", Type::Int, int(-32768));
    add("SHRT_MAX", Type::Int, int(32767));
    add("USHRT_MAX", Type::Int, int(65535));
    add("INT_MAX", Type::Int, int(2_147_483_647));
    add("INT_MIN", Type::Int, int(-2_147_483_648));
    add("UINT_MAX", Type::Long, int(4_294_967_295));
    add("LONG_MAX", Type::Long, int(i64::MAX as i128));
    add("LONG_MIN", Type::Long, int(i64::MIN as i128));
    add("ULONG_MAX", Type::Ulong, int(u64::MAX as i128));
    add("DBL_MAX_10_EXP", Type::Int, int(308));
    add(
        "FLT_MAX",
        Type::Double,
        ConstValue::Float(f64::from(f32::MAX)),
    );
    add(
        "FLT_MIN",
        Type::Double,
        ConstValue::Float(f64::from(f32::MIN_POSITIVE)),
    );

    // Init, deinit reasons and periods.
    for (name, value) in [
        ("INIT_SUCCEEDED", 0),
        ("INIT_FAILED", -1),
        ("INIT_PARAMETERS_INCORRECT", -2),
        ("INIT_AGENT_NOT_SUITABLE", -3),
        ("REASON_PROGRAM", 0),
        ("REASON_REMOVE", 1),
        ("REASON_RECOMPILE", 2),
        ("REASON_CHARTCHANGE", 3),
        ("REASON_CHARTCLOSE", 4),
        ("REASON_PARAMETERS", 5),
        ("REASON_ACCOUNT", 6),
        ("REASON_TEMPLATE", 7),
        ("REASON_INITFAILED", 8),
        ("REASON_CLOSE", 9),
    ] {
        add(name, Type::Int, int(value));
    }
    for (name, value) in [
        ("PERIOD_CURRENT", 0),
        ("PERIOD_M1", 1),
        ("PERIOD_M2", 2),
        ("PERIOD_M3", 3),
        ("PERIOD_M4", 4),
        ("PERIOD_M5", 5),
        ("PERIOD_M6", 6),
        ("PERIOD_M10", 10),
        ("PERIOD_M12", 12),
        ("PERIOD_M15", 15),
        ("PERIOD_M20", 20),
        ("PERIOD_M30", 30),
        ("PERIOD_H1", 60),
        ("PERIOD_H2", 120),
        ("PERIOD_H3", 180),
        ("PERIOD_H4", 240),
        ("PERIOD_H6", 360),
        ("PERIOD_H8", 480),
        ("PERIOD_H12", 720),
        ("PERIOD_D1", 1440),
        ("PERIOD_W1", 10080),
        ("PERIOD_MN1", 43200),
    ] {
        add(name, Type::Int, int(value));
    }
    for (name, value) in [
        ("PRICE_CLOSE", 1),
        ("PRICE_OPEN", 2),
        ("PRICE_HIGH", 3),
        ("PRICE_LOW", 4),
        ("PRICE_MEDIAN", 5),
        ("PRICE_TYPICAL", 6),
        ("PRICE_WEIGHTED", 7),
        ("MODE_SMA", 0),
        ("MODE_EMA", 1),
        ("MODE_SMMA", 2),
        ("MODE_LWMA", 3),
        ("MODE_SIMPLE", 0),
        ("MODE_EXPONENTIAL", 1),
        ("MODE_SMOOTHED", 2),
        ("MODE_LINEAR_WEIGHTED", 3),
    ] {
        add(name, Type::Int, int(value));
    }
    for (name, value) in [
        ("STYLE_SOLID", 0),
        ("STYLE_DASH", 1),
        ("STYLE_DOT", 2),
        ("STYLE_DASHDOT", 3),
        ("STYLE_DASHDOTDOT", 4),
        ("INDICATOR_DATA", 0),
        ("INDICATOR_COLOR_INDEX", 1),
        ("INDICATOR_CALCULATIONS", 2),
        ("INDICATOR_DIGITS", 0),
        ("INDICATOR_HEIGHT", 1),
        ("INDICATOR_LEVELS", 2),
        ("INDICATOR_LEVELVALUE", 3),
        ("INDICATOR_LEVELCOLOR", 4),
        ("INDICATOR_LEVELSTYLE", 5),
        ("INDICATOR_LEVELWIDTH", 6),
        ("INDICATOR_SHORTNAME", 7),
        ("INDICATOR_MINIMUM", 8),
        ("INDICATOR_MAXIMUM", 9),
        ("PLOT_DRAW_TYPE", 0),
        ("PLOT_LINE_COLOR", 1),
        ("PLOT_LINE_WIDTH", 2),
        ("PLOT_LINE_STYLE", 3),
        ("PLOT_COLOR_INDEXES", 4),
        ("PLOT_SHIFT", 5),
        ("PLOT_DRAW_BEGIN", 6),
        ("PLOT_SHOW_DATA", 7),
        ("PLOT_ARROW", 8),
        ("PLOT_ARROW_SHIFT", 9),
        ("PLOT_EMPTY_VALUE", 10),
        ("PLOT_LABEL", 11),
    ] {
        add(name, Type::Int, int(value));
    }
    for (index, name) in [
        "DRAW_NONE",
        "DRAW_LINE",
        "DRAW_SECTION",
        "DRAW_HISTOGRAM",
        "DRAW_HISTOGRAM2",
        "DRAW_ARROW",
        "DRAW_ZIGZAG",
        "DRAW_FILLING",
        "DRAW_BARS",
        "DRAW_CANDLES",
        "DRAW_COLOR_LINE",
        "DRAW_COLOR_SECTION",
        "DRAW_COLOR_HISTOGRAM",
        "DRAW_COLOR_HISTOGRAM2",
        "DRAW_COLOR_ARROW",
        "DRAW_COLOR_ZIGZAG",
        "DRAW_COLOR_BARS",
        "DRAW_COLOR_CANDLES",
    ]
    .into_iter()
    .enumerate()
    {
        add(name, Type::Int, int(index as i128));
    }

    // Colors: explicit common names and the clr* convention.
    let colors: &[(&str, u32)] = &[
        ("clrBlack", 0x000000),
        ("clrWhite", 0xFFFFFF),
        ("clrRed", 0x0000FF),
        ("clrGreen", 0x00FF00),
        ("clrBlue", 0xFF0000),
        ("clrYellow", 0x00FFFF),
        ("clrAqua", 0xFFFF00),
        ("clrGray", 0x808080),
        ("clrDodgerBlue", 0xFF901E),
        ("clrTomato", 0x4763FF),
        ("clrGold", 0x00D7FF),
        ("clrOrange", 0x00A5FF),
        ("clrSilver", 0xC0C0C0),
        ("clrLime", 0x00FF00),
        ("clrNavy", 0x800000),
        ("clrPurple", 0x800080),
        ("clrTeal", 0x808000),
        ("clrMaroon", 0x000080),
        ("clrOlive", 0x008080),
        ("clrFuchsia", 0xFF00FF),
        ("clrCrimson", 0x3C14DC),
        ("clrSteelBlue", 0xB48246),
    ];
    for (name, value) in colors {
        add(name, Type::Color, ConstValue::Color(*value));
    }
    // Built-in enum constants not individually listed above: give them an integer type through
    // the known names used by MQL5's indicator/chart API.
    let missing: Vec<&'static str> = common_builtin_constant_names()
        .iter()
        .copied()
        .filter(|name| !values.iter().any(|(existing, _, _)| *existing == *name))
        .collect();
    for name in missing {
        values.push((name, Type::Int, ConstValue::Int(0)));
    }
    values
}

fn common_builtin_constant_names() -> &'static [&'static str] {
    &[
        "NULL",
        "SEEK_SET",
        "SEEK_CUR",
        "SEEK_END",
        "POINTER_INVALID",
        "POINTER_DYNAMIC",
        "POINTER_AUTOMATIC",
        "BORDER_FLAT",
        "BORDER_RAISED",
        "BORDER_SUNKEN",
        "CORNER_LEFT_UPPER",
        "CORNER_LEFT_LOWER",
        "CORNER_RIGHT_LOWER",
        "CORNER_RIGHT_UPPER",
        "ANCHOR_LEFT_UPPER",
        "ANCHOR_LEFT",
        "ANCHOR_LEFT_LOWER",
        "ANCHOR_LOWER",
        "ANCHOR_RIGHT_LOWER",
        "ANCHOR_RIGHT",
        "ANCHOR_RIGHT_UPPER",
        "ANCHOR_UPPER",
        "ANCHOR_CENTER",
        "ALIGN_LEFT",
        "ALIGN_CENTER",
        "ALIGN_RIGHT",
        "OBJ_HLINE",
        "OBJ_VLINE",
        "OBJ_TREND",
        "OBJ_RECTANGLE",
        "OBJ_TEXT",
        "OBJ_LABEL",
        "OBJ_ARROW",
        "OBJ_ARROW_UP",
        "OBJ_ARROW_DOWN",
        "OBJ_ARROW_BUY",
        "OBJ_ARROW_SELL",
        "OBJ_FIBO",
        "OBJ_CHANNEL",
        "OBJ_TRIANGLE",
        "OBJ_ELLIPSE",
        "OBJ_BITMAP_LABEL",
        "OBJ_BITMAP",
        "OBJ_BUTTON",
        "OBJ_EDIT",
        "OBJ_CYCLES",
        "OBJ_MTF",
        "OBJ_CHART",
        "OBJ_EVENT",
        "OBJ_RECTANGLE_LABEL",
        "OBJ_EXPANSION",
        "OBJ_ELLIOTWAVE5",
        "OBJ_ELLIOTWAVE3",
        "OBJ_FIBOTIMES",
        "OBJ_FIBOFAN",
        "OBJ_FIBORETRACEMENT",
        "OBJ_FIBOARC",
        "OBJ_FIBOCHANNEL",
        "OBJ_FIBOEXPANSION",
        "OBJ_GANNLINE",
        "OBJ_GANNFAN",
        "OBJ_GANNGRID",
        "OBJ_PITCHFORK",
        "OBJ_POLYLINE",
        "OBJ_REGRESSION",
        "OBJ_STDDEVCHANNEL",
        "OBJ_POINT",
        "OBJ_SHAPE",
        "OBJ_BITMAP_LABEL",
        "OBJPROP_TIME",
        "OBJPROP_PRICE",
        "OBJPROP_COLOR",
        "OBJPROP_STYLE",
        "OBJPROP_WIDTH",
        "OBJPROP_BACK",
        "OBJPROP_ZORDER",
        "OBJPROP_SELECTED",
        "OBJPROP_SELECTABLE",
        "OBJPROP_HIDDEN",
        "OBJPROP_READONLY",
        "OBJPROP_TYPE",
        "OBJPROP_LEVELS",
        "OBJPROP_LEVELCOLOR",
        "OBJPROP_LEVELSTYLE",
        "OBJPROP_LEVELWIDTH",
        "OBJPROP_LEVELVALUE",
        "OBJPROP_LEVELTEXT",
        "OBJPROP_FONTSIZE",
        "OBJPROP_FONT",
        "OBJPROP_TEXT",
        "OBJPROP_NAME",
        "OBJPROP_TOOLTIP",
        "OBJPROP_RAY",
        "OBJPROP_RAY_RIGHT",
        "OBJPROP_RAY_LEFT",
        "OBJPROP_CORNER",
        "OBJPROP_ANCHOR",
        "OBJPROP_XDISTANCE",
        "OBJPROP_YDISTANCE",
        "OBJPROP_XSIZE",
        "OBJPROP_YSIZE",
        "OBJPROP_BGCOLOR",
        "OBJPROP_BORDER_TYPE",
        "OBJPROP_BORDER_COLOR",
        "CHART_WINDOW_IS_VISIBLE",
        "CHART_SHOW",
        "CHART_AUTOSCROLL",
        "CHART_SHIFT",
        "CHART_SCALE",
        "CHART_FOREGROUND",
        "CHART_BRING_TO_TOP",
        "CHART_FIRST_VISIBLE_BAR",
        "CHART_VISIBLE_BARS",
        "CHART_WIDTH_IN_BARS",
        "CHART_EVENT_OBJECT_CREATE",
        "CHART_EVENT_OBJECT_DELETE",
        "CHART_EVENT_MOUSE_MOVE",
        "CHART_EVENT_MOUSE_WHEEL",
        "CHART_CHANGE",
        "CHARTEVENT_KEYDOWN",
        "CHARTEVENT_KEYUP",
        "CHARTEVENT_MOUSE_MOVE",
        "CHARTEVENT_MOUSE_WHEEL",
        "CHARTEVENT_CLICK",
        "CHARTEVENT_OBJECT_CLICK",
        "CHARTEVENT_OBJECT_DRAG",
        "CHARTEVENT_OBJECT_CREATE",
        "CHARTEVENT_OBJECT_CHANGE",
        "CHARTEVENT_OBJECT_DELETE",
        "CHARTEVENT_CHART_CHANGE",
        "CHARTEVENT_CUSTOM",
        "SERIES_SYNCHRONIZED",
        "SERIES_FIRSTDATE",
        "SERIES_LASTBAR_DATE",
        "SERIES_SERVER_FIRSTDATE",
        "SERIES_BARS_COUNT",
        "SERIES_DIGITS",
        "SERIES_POINT",
        "SERIES_SPREAD",
        "SERIES_TRADE_MODE",
        "SYMBOL_DIGITS",
        "SYMBOL_POINT",
        "SYMBOL_BID",
        "SYMBOL_ASK",
        "SYMBOL_LAST",
        "SYMBOL_VOLUME",
        "SYMBOL_TRADE_TICK_SIZE",
        "SYMBOL_TRADE_CONTRACT_SIZE",
        "SYMBOL_SELECT",
        "SYMBOL_TIME",
        "SYMBOL_SPREAD",
        "SYMBOL_CURRENCY_BASE",
        "SYMBOL_CURRENCY_PROFIT",
        "SYMBOL_CURRENCY_MARGIN",
        "SYMBOL_DESCRIPTION",
        "SYMBOL_PATH",
        "SYMBOL_VISIBLE",
        "SYMBOL_EXIST",
        "TERMINAL_CONNECTED",
        "TERMINAL_TRADE_ALLOWED",
        "TERMINAL_DLLS_ALLOWED",
        "TERMINAL_LANGUAGE",
        "TERMINAL_COMMONDATA_PATH",
        "TERMINAL_DATA_PATH",
        "TERMINAL_NAME",
        "TERMINAL_COMPANY",
        "MQL_PROGRAM_TYPE",
        "MQL_TESTER",
        "MQL_OPTIMIZATION",
        "MQL_VISUAL_MODE",
        "MQL_FRAME_MODE",
        "MQL_LICENSE_TYPE",
        "MQL_PROGRAM_NAME",
        "MQL_PROGRAM_PATH",
        "MQL5_PROGRAM",
        "MQL4_PROGRAM",
        "INDICATOR_CUSTOM",
        "INDICATOR_PROGRAM",
        "EXPERT_PROGRAM",
        "SCRIPT_PROGRAM",
        "SERVICE_PROGRAM",
        "LIBRARY_PROGRAM",
        "ERR_NO_ERROR",
        "ERR_INVALID_HANDLE",
        "ERR_NOT_ENOUGH_MEMORY",
        "ERR_ARRAY_INDEX_OUT_OF_RANGE",
        "ERR_DIVIDE_BY_ZERO",
        "ERR_HISTORY_NOT_FOUND",
        "ERR_INDICATOR_CANNOT_CREATE",
        "ERR_WRONG_STRING_PARAMETER",
    ]
}
