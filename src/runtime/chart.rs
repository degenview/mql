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
}
