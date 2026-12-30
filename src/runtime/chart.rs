//! Neutral chart-object and chart-property state for Stage 5 MQL functions.

use std::collections::BTreeMap;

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

#[derive(Clone, Debug, Default)]
pub struct ChartState {
    pub objects: Vec<ChartObject>,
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
        1007 => matches!(object_type, 3 | 9 | 101 | 102),
        1008 => matches!(object_type, 23 | 24 | 25 | 26 | 31 | 32 | 100),
        1011 => matches!(
            object_type,
            23 | 24 | 25 | 26 | 31 | 32 | 100 | 101 | 102 | 105 | 106
        ),
        1012 | 1013 => matches!(object_type, 102 | 103 | 104 | 106 | 107 | 110),
        1019 | 1020 => matches!(object_type, 102 | 103 | 104 | 105 | 106 | 107 | 110),
        1025 => matches!(object_type, 103 | 107 | 110),
        1026 => matches!(object_type, 102 | 103 | 104 | 106 | 107 | 110),
        1028 => object_type == 107,
        1029 => object_type == 110,
        1031 => matches!(object_type, 5 | 6 | 7 | 16 | 20 | 21 | 22),
        1032 => object_type == 0,
        1035 => matches!(object_type, 103 | 107),
        _ => true,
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
