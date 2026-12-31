//! Neutral chart-object and chart-property state for Stage 5 MQL functions.

use std::collections::BTreeMap;

use super::host::ChartMetrics;

#[derive(Clone, Debug, PartialEq)]
pub struct ChartObject {
    pub name: String,
    pub chart_id: i64,
    pub window: i32,
    pub object_type: i32,
    pub points: Vec<(i64, f64)>,
    pub integer_props: BTreeMap<(i32, i32), i64>,
    pub double_props: BTreeMap<(i32, i32), f64>,
    pub string_props: BTreeMap<(i32, i32), String>,
}

impl ChartObject {
    pub fn integer_property(&self, property: i32, modifier: i32) -> Option<i64> {
        self.integer_props.get(&(property, modifier)).copied()
    }

    pub fn double_property(&self, property: i32, modifier: i32) -> Option<f64> {
        self.double_props.get(&(property, modifier)).copied()
    }

    pub fn string_property(&self, property: i32, modifier: i32) -> Option<&str> {
        self.string_props
            .get(&(property, modifier))
            .map(String::as_str)
    }

    pub fn set_integer(&mut self, property: i32, modifier: i32, value: i64) {
        self.integer_props.insert((property, modifier), value);
    }

    pub fn set_double(&mut self, property: i32, modifier: i32, value: f64) {
        self.double_props.insert((property, modifier), value);
    }

    pub fn set_string(&mut self, property: i32, modifier: i32, value: String) {
        self.string_props.insert((property, modifier), value);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartIndicator {
    pub chart_id: i64,
    pub window: i32,
    pub name: String,
    pub handle: i64,
}

#[derive(Clone, Debug, Default)]
pub struct ChartState {
    pub objects: Vec<ChartObject>,
    pub chart_indicators: Vec<ChartIndicator>,
    pub chart_integers: BTreeMap<(i64, i32, i32), i64>,
    pub chart_doubles: BTreeMap<(i64, i32, i32), f64>,
    pub chart_strings: BTreeMap<(i64, i32, i32), String>,
    pub redraws: u64,
    pub text_font: String,
    pub text_font_size: i32,
    pub text_font_flags: u32,
    pub text_font_angle: i32,
    pub text_font_set: bool,
}

impl ChartState {
    /// Number of chart windows: the host's baseline plus any subwindow created by an indicator.
    pub fn windows_total(&self, chart_id: i64, base: i32) -> i32 {
        let highest = self
            .chart_indicators
            .iter()
            .filter(|indicator| indicator.chart_id == chart_id)
            .map(|indicator| indicator.window.saturating_add(1))
            .max()
            .unwrap_or(0);
        base.max(highest).max(1)
    }
}

/// Object type ids accepted by `ObjectCreate` (MetaTrader 5 build 6416).
pub fn object_type_valid(object_type: i32) -> bool {
    matches!(object_type, 0..=26 | 31 | 32 | 100..=110)
}

/// Object types mapped to DegenView's neutral drawing shapes in Stage 5.
pub fn object_type_supported(object_type: i32) -> bool {
    matches!(
        object_type,
        0 | 1 | 2 | 3 | 5 | 6 | 7 | 12 | 20 | 21 | 22 | 25 | 26 | 31 | 32 | 100 | 101 | 102 | 108
    )
}

pub fn object_type_name(object_type: i32) -> &'static str {
    match object_type {
        0 => "OBJ_VLINE",
        1 => "OBJ_HLINE",
        2 => "OBJ_TREND",
        3 => "OBJ_TRENDBYANGLE",
        6 => "OBJ_STDDEVCHANNEL",
        7 => "OBJ_REGRESSION",
        108 => "OBJ_ARROWED_LINE",
        20 => "OBJ_RECTANGLE",
        101 => "OBJ_TEXT",
        102 => "OBJ_LABEL",
        25 => "OBJ_ARROW_UP",
        26 => "OBJ_ARROW_DOWN",
        100 => "OBJ_ARROW",
        31 => "OBJ_ARROW_BUY",
        32 => "OBJ_ARROW_SELL",
        12 => "OBJ_FIBO",
        5 => "OBJ_CHANNEL",
        21 => "OBJ_TRIANGLE",
        22 => "OBJ_ELLIPSE",
        103 => "OBJ_BUTTON",
        104 => "OBJ_CHART",
        105 => "OBJ_BITMAP",
        106 => "OBJ_BITMAP_LABEL",
        107 => "OBJ_EDIT",
        109 => "OBJ_EVENT",
        110 => "OBJ_RECTANGLE_LABEL",
        _ => "OBJ_OTHER",
    }
}

/// Properties represented by the neutral Stage 5 object model.
pub fn object_property_supported(property: i32) -> bool {
    matches!(
        property,
        0..=10
            | 12
            | 200..=208
            | 1001
            | 1002
            | 1003
            | 1004
            | 1007
            | 1008
            | 1011
            | 1012
            | 1013
            | 1019
            | 1020
            | 1005
            | 1006
            | 1016
            | 1022
            | 1023
            | 1024
            | 1025
            | 1026
            | 1028
            | 1029
            | 1031
            | 1032
            | 1033
            | 1034
            | 1035
            | 1036
    )
}

/// Property ids applicable to each measured object type (MetaTrader 5 build 6416,
/// `ChartPropertyApplicabilityProbe2.mq5` / `ChartPropertyApplicabilityProbe3.mq5`).
pub fn object_property_applicable(object_type: i32, property: i32) -> bool {
    match property {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 12 | 200 | 206 | 207 | 208 => true,
        201..=205 => matches!(object_type, 8 | 12 | 13 | 14 | 15 | 16 | 17),
        1001 | 1002 => matches!(object_type, 101 | 102 | 103 | 107),
        1003 | 1004 => matches!(
            object_type,
            2 | 3 | 5 | 6 | 7 | 8 | 9 | 12 | 13 | 14 | 16 | 17
        ),
        1005 => object_type == 15,
        1006 => matches!(object_type, 9 | 10 | 11 | 15),
        1007 => matches!(object_type, 3 | 9 | 101 | 102),
        1008 => matches!(object_type, 23 | 24 | 25 | 26 | 31 | 32 | 100),
        1011 => matches!(
            object_type,
            23 | 24 | 25 | 26 | 31 | 32 | 100 | 101 | 102 | 105 | 106
        ),
        1012 | 1013 => matches!(object_type, 102 | 103 | 104 | 106 | 107 | 110),
        1016 => matches!(object_type, 18 | 19),
        1019 | 1020 => matches!(object_type, 102 | 103 | 104 | 105 | 106 | 107 | 110),
        1022..=1024 => object_type == 104,
        1025 => matches!(object_type, 103 | 107 | 110),
        1026 => matches!(object_type, 102 | 103 | 104 | 106 | 107 | 110),
        1028 => object_type == 107,
        1029 => object_type == 110,
        1031 => matches!(object_type, 5 | 6 | 7 | 16 | 20 | 21 | 22),
        1032 => object_type == 0,
        1033 | 1034 => matches!(object_type, 105 | 106),
        1035 => matches!(object_type, 103 | 107),
        1036 => object_type == 107,
        _ => true,
    }
}

/// Maximum number of anchor points an object type stores before the
/// `OBJPROP_TIME`/`OBJPROP_PRICE` modifier is out of range (measured 2026-12-30).
pub fn object_point_capacity(object_type: i32) -> i32 {
    match object_type {
        18 => 5,
        20 => 4,
        5 | 8 | 16 | 17 | 19 | 21 | 22 => 3,
        2..=17 | 108 => 2,
        _ => 1,
    }
}

/// Default anchor point for a valid modifier. Missing stored anchors fall back
/// to the first anchor, as measured on build 6416.
pub fn object_point(object_type: i32, points: &[(i64, f64)], modifier: i32) -> Option<(i64, f64)> {
    if modifier < 0 || modifier >= object_point_capacity(object_type) {
        return None;
    }
    let first = points.first().copied().unwrap_or((0, 0.0));
    Some(points.get(modifier as usize).copied().unwrap_or(first))
}

/// Object types whose measured `OBJPROP_TIME` default is zero even though the
/// first anchor price is still readable (labels, buttons and similar panels).
pub fn object_time_is_anchored(object_type: i32) -> bool {
    !matches!(object_type, 102 | 103 | 104 | 106 | 107 | 110)
}

fn is_level_object(object_type: i32) -> bool {
    matches!(object_type, 8 | 12 | 13 | 14 | 15 | 16 | 17)
}

pub fn object_default_level_count(object_type: i32) -> i32 {
    match object_type {
        8 | 16 => 4,
        12 | 13 => 9,
        14 | 15 | 17 => 3,
        _ => 0,
    }
}

const PITCHFORK_LEVEL_VALUES: [f64; 4] = [0.618, 1.0, 1.618, 2.618];
const FIBO_LEVEL_VALUES: [f64; 9] = [0.0, 0.236, 0.382, 0.5, 0.618, 1.0, 1.618, 2.618, 4.236];
const FIBO_TIME_LEVEL_VALUES: [f64; 9] = [0.0, 1.0, 2.0, 3.0, 5.0, 8.0, 13.0, 21.0, 34.0];
const FIBO_FAN_LEVEL_VALUES: [f64; 3] = [0.382, 0.5, 0.618];
const EXPANSION_LEVEL_VALUES: [f64; 3] = [0.618, 1.0, 1.618];

pub fn object_default_level_value(object_type: i32, modifier: i32) -> Option<f64> {
    if modifier < 0 {
        return None;
    }
    let values: &[f64] = match object_type {
        8 | 16 => &PITCHFORK_LEVEL_VALUES,
        12 => &FIBO_LEVEL_VALUES,
        13 => &FIBO_TIME_LEVEL_VALUES,
        14 | 15 => &FIBO_FAN_LEVEL_VALUES,
        17 => &EXPANSION_LEVEL_VALUES,
        _ => return None,
    };
    values.get(modifier as usize).copied()
}

const PITCHFORK_LEVEL_TEXTS: [&str; 4] = ["61.8", "100.0", "161.8", "261.8"];
const FIBO_LEVEL_TEXTS: [&str; 9] = [
    "0.0", "23.6", "38.2", "50.0", "61.8", "100.0", "161.8", "261.8", "423.6",
];
const FIBO_TIME_LEVEL_TEXTS: [&str; 9] = ["0", "1", "2", "3", "5", "8", "13", "21", "34"];
const FIBO_FAN_LEVEL_TEXTS: [&str; 3] = ["38.2", "50.0", "61.8"];
const EXPANSION_LEVEL_TEXTS: [&str; 3] = ["FE 61.8", "FE 100.0", "FE 161.8"];

pub fn object_default_level_text(object_type: i32, modifier: i32) -> Option<&'static str> {
    if modifier < 0 {
        return None;
    }
    let texts: &[&str] = match object_type {
        8 | 16 => &PITCHFORK_LEVEL_TEXTS,
        12 => &FIBO_LEVEL_TEXTS,
        13 => &FIBO_TIME_LEVEL_TEXTS,
        14 | 15 => &FIBO_FAN_LEVEL_TEXTS,
        17 => &EXPANSION_LEVEL_TEXTS,
        _ => return None,
    };
    texts.get(modifier as usize).copied()
}

/// Effective level count, including a stored `OBJPROP_LEVELS` override.
pub fn object_level_count(object: &ChartObject) -> i32 {
    object
        .integer_property(200, 0)
        .unwrap_or_else(|| i64::from(object_default_level_count(object.object_type)))
        .clamp(0, i64::from(i32::MAX)) as i32
}

/// Whether a property modifier addresses an existing anchor or level.
pub fn object_property_modifier_applicable(
    object_type: i32,
    property: i32,
    modifier: i32,
    level_count: i32,
) -> bool {
    match property {
        8 | 9 => modifier >= 0 && modifier < object_point_capacity(object_type),
        204 | 205 => modifier >= 0 && modifier < level_count,
        _ => true,
    }
}

pub fn object_default_integer(
    object_type: i32,
    property: i32,
    modifier: i32,
    points: &[(i64, f64)],
    host_period: i32,
) -> i64 {
    match property {
        0 => match object_type {
            31 => 11_296_515,
            32 => 1_918_177,
            103 | 110 => 0,
            _ => 255,
        },
        1 => {
            if matches!(object_type, 13 | 14 | 15 | 17 | 18 | 19) {
                2
            } else {
                0
            }
        }
        2 => 1,
        7 => i64::from(object_type),
        8 => object_point(object_type, points, modifier).map_or(0, |(time, _)| {
            if object_time_is_anchored(object_type) {
                time
            } else {
                0
            }
        }),
        12 => 2_097_151,
        200 => i64::from(object_default_level_count(object_type)),
        201 => match object_type {
            8 | 16 => 255,
            12 | 13 | 14 | 15 | 17 => 65_535,
            _ => 0,
        },
        202 => {
            if object_type == 8 {
                2
            } else {
                0
            }
        }
        203 => i64::from(is_level_object(object_type)),
        208 => 1,
        1002 => {
            if matches!(object_type, 101 | 102 | 103 | 107) {
                10
            } else {
                0
            }
        }
        1008 => match object_type {
            23 => 67,
            24 => 68,
            25 => 241,
            26 => 242,
            _ => 0,
        },
        1019 => match object_type {
            103 | 107 | 110 => 50,
            104 => 300,
            105 | 106 => 10,
            _ => 0,
        },
        1020 => match object_type {
            103 | 107 | 110 => 18,
            104 => 200,
            105 | 106 => 10,
            _ => 0,
        },
        1022 => i64::from(host_period),
        1025 => {
            if matches!(object_type, 103 | 110) {
                15_790_320
            } else {
                0
            }
        }
        1029 => {
            if object_type == 110 {
                2
            } else {
                0
            }
        }
        1032 => i64::from(object_type == 0),
        1035 => {
            if matches!(object_type, 103 | 107) {
                -1
            } else {
                0
            }
        }
        1036 => i64::from(object_type == 107),
        _ => 0,
    }
}

pub fn object_default_double(
    object_type: i32,
    property: i32,
    modifier: i32,
    points: &[(i64, f64)],
) -> f64 {
    match property {
        9 => object_point(object_type, points, modifier).map_or(0.0, |(_, price)| price),
        204 => object_default_level_value(object_type, modifier).unwrap_or(0.0),
        1006 => {
            if matches!(object_type, 9 | 10 | 11 | 15) {
                1.0
            } else {
                0.0
            }
        }
        1007 => match object_type {
            3 => 90.0,
            9 => 1.0,
            _ => 0.0,
        },
        _ => 0.0,
    }
}

pub fn chart_integer_property_valid(property: i32) -> bool {
    matches!(property, 0..=57 | 100..=111 | 113..=118)
}

pub fn chart_double_property_valid(property: i32) -> bool {
    matches!(property, 0..=57 | 100..=111 | 113..=118)
}

pub fn chart_string_property_valid(property: i32) -> bool {
    matches!(property, 0..=56 | 100..=111 | 113..=118)
}

pub fn chart_property_modifier_valid(property: i32, modifier: i32) -> bool {
    if matches!(property, 57 | 108 | 109) {
        modifier == 0
    } else {
        true
    }
}

pub fn chart_property_storage_modifier(property: i32, modifier: i32) -> i32 {
    if matches!(property, 102 | 107 | 110) {
        modifier
    } else {
        0
    }
}

pub fn chart_integer_property_writable(property: i32) -> bool {
    matches!(
        property,
        0 | 1 | 2 | 4 | 5 | 6 | 7 | 10 | 12..=19 | 21..=34 | 37 | 38..=40 | 44 | 46 | 48 | 52..=56
            | 118
    )
}

pub fn chart_integer_set_error(property: i32) -> bool {
    matches!(
        property,
        100 | 101 | 102 | 103 | 104 | 105 | 106 | 110 | 111 | 112 | 115 | 116 | 117
    )
}

pub fn chart_double_property_writable(property: i32) -> bool {
    matches!(property, 3 | 8 | 9 | 11)
}

pub fn chart_double_set_error(property: i32) -> bool {
    matches!(property, 108 | 109)
}

pub fn chart_string_set_error(property: i32) -> bool {
    matches!(property, 113 | 114)
}

pub fn chart_default_integer(property: i32, modifier: i32, metrics: &ChartMetrics) -> i64 {
    match property {
        0 => 1,
        1 => 0,
        2 => 0,
        3 => 0,
        4 => 1,
        5 => 4,
        6 => 0,
        7 => 0,
        8 => 0,
        9 => 0,
        10 => 0,
        11 => 0,
        12 => 0,
        13 => 1,
        14 => 0,
        15 => 0,
        16 => 0,
        17 => 1,
        18 => 3,
        19 => 0,
        20 => 0,
        21 => 0,
        22 => 16_777_215,
        23 => 10_061_943,
        24 => 3_329_330,
        25 => 65_280,
        26 => 65_280,
        27 => 65_280,
        28 => 0,
        29 => 16_777_215,
        30 => 10_061_943,
        31 => 255,
        32 => 49_152,
        33 => 255,
        34 => 1,
        35 => 1,
        36 => 1,
        37 => 1,
        38 => 0,
        39 => 0,
        40 => 0,
        41 => 0,
        42 => 1,
        43 => 1,
        44 => 0,
        45 => 1,
        46 => 1,
        47 => 1,
        48 => 0,
        49 => 1,
        50 => 1,
        51 => 1,
        52 => 0,
        53 => 0,
        54 => 0,
        55 => 0,
        56 => 1,
        57 => 0,
        100 => metrics.visible_bars,
        101 => i64::from(metrics.windows_total),
        102 => {
            if modifier == 0 && metrics.windows_total > 0 {
                1
            } else {
                0
            }
        }
        103 => metrics.window_handle,
        104 => metrics.first_visible_bar,
        105 => metrics.width_in_bars,
        106 => metrics.width_in_pixels,
        107 => {
            if modifier == 0 {
                metrics.height_in_pixels
            } else {
                0
            }
        }
        108 | 109 => 0,
        110 => {
            if modifier == 0 {
                metrics.window_y_distance
            } else {
                0
            }
        }
        111 => 0,
        113 => 0,
        114 => 0,
        115 => 0,
        116 => 0,
        117 => -1,
        118 => 1,
        _ => 0,
    }
}

pub fn chart_default_double(property: i32, metrics: &ChartMetrics) -> f64 {
    match property {
        3 => metrics.shift_size,
        8 | 109 => metrics.price_max,
        9 | 108 => metrics.price_min,
        11 => 1.0,
        _ => 0.0,
    }
}

pub fn chart_default_string(property: i32, metrics: &ChartMetrics) -> &str {
    match property {
        114 => &metrics.program_name,
        _ => "",
    }
}

pub fn object_default_string(name: &str, object_type: i32, property: i32, modifier: i32) -> &str {
    match property {
        5 => name,
        205 => object_default_level_text(object_type, modifier).unwrap_or(""),
        1001 => {
            if matches!(object_type, 101 | 102 | 103 | 107) {
                "Arial"
            } else {
                ""
            }
        }
        _ => "",
    }
}

pub fn object_property_name(property: i32) -> &'static str {
    match property {
        0 => "OBJPROP_COLOR",
        1 => "OBJPROP_STYLE",
        2 => "OBJPROP_WIDTH",
        3 => "OBJPROP_BACK",
        5 => "OBJPROP_NAME",
        6 => "OBJPROP_TEXT",
        7 => "OBJPROP_TYPE",
        8 => "OBJPROP_TIME",
        9 => "OBJPROP_PRICE",
        10 => "OBJPROP_SELECTABLE",
        12 => "OBJPROP_TIMEFRAMES",
        200 => "OBJPROP_LEVELS",
        201 => "OBJPROP_LEVELCOLOR",
        202 => "OBJPROP_LEVELSTYLE",
        203 => "OBJPROP_LEVELWIDTH",
        204 => "OBJPROP_LEVELVALUE",
        205 => "OBJPROP_LEVELTEXT",
        206 => "OBJPROP_TOOLTIP",
        207 => "OBJPROP_ZORDER",
        208 => "OBJPROP_HIDDEN",
        1001 => "OBJPROP_FONT",
        1002 => "OBJPROP_FONTSIZE",
        1003 => "OBJPROP_RAY_LEFT",
        1005 => "OBJPROP_ELLIPSE",
        1006 => "OBJPROP_SCALE",
        1004 => "OBJPROP_RAY_RIGHT",
        1007 => "OBJPROP_ANGLE",
        1008 => "OBJPROP_ARROWCODE",
        1011 => "OBJPROP_ANCHOR",
        1012 => "OBJPROP_XDISTANCE",
        1013 => "OBJPROP_YDISTANCE",
        1016 => "OBJPROP_DRAWLINES",
        1019 => "OBJPROP_XSIZE",
        1020 => "OBJPROP_YSIZE",
        1022 => "OBJPROP_PERIOD",
        1023 => "OBJPROP_DATE_SCALE",
        1024 => "OBJPROP_PRICE_SCALE",
        1025 => "OBJPROP_BGCOLOR",
        1026 => "OBJPROP_CORNER",
        1028 => "OBJPROP_READONLY",
        1029 => "OBJPROP_BORDER_TYPE",
        1031 => "OBJPROP_FILL",
        1032 => "OBJPROP_RAY",
        1033 => "OBJPROP_XOFFSET",
        1034 => "OBJPROP_YOFFSET",
        1035 => "OBJPROP_BORDER_COLOR",
        1036 => "OBJPROP_ALIGN",
        _ => "OBJPROP_OTHER",
    }
}
