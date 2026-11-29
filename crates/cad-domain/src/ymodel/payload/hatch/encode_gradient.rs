#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn encode_gradient(gradient: &HatchGradient) -> Value {
    match gradient {
        HatchGradient::TwoColor {
            name,
            reserved,
            angle_raw,
            shift,
            stops,
        } => fields(vec![
            ("kind", Value::String("gradient_two_color".to_string())),
            ("name", Value::String(name.clone())),
            ("reserved", Value::from(*reserved)),
            ("angle_raw", json::encode_f64(*angle_raw)),
            ("shift", json::encode_f64(*shift)),
            ("stops", encode_stops(stops)),
        ]),
        HatchGradient::SingleColor {
            name,
            reserved,
            angle_raw,
            shift,
            tint,
            stops,
        } => fields(vec![
            ("kind", Value::String("gradient_single_color".to_string())),
            ("name", Value::String(name.clone())),
            ("reserved", Value::from(*reserved)),
            ("angle_raw", json::encode_f64(*angle_raw)),
            ("shift", json::encode_f64(*shift)),
            ("tint", json::encode_f64(*tint)),
            ("stops", encode_stops(stops)),
        ]),
    }
}
pub(crate) fn encode_stops(stops: &[GradientStop]) -> Value {
    Value::Array(
        stops
            .iter()
            .map(|stop| {
                fields(vec![
                    ("value", json::encode_f64(stop.value)),
                    (
                        "rgb",
                        Value::Array(stop.rgb.iter().map(|byte| Value::from(*byte)).collect()),
                    ),
                ])
            })
            .collect(),
    )
}
pub(crate) fn decode_stops(value: &Value) -> Result<Vec<GradientStop>, PayloadError> {
    let Value::Array(items) = value else {
        return Err(PayloadError::new("fill.stops: expected an array"));
    };
    items
        .iter()
        .map(|item| {
            let mut reader = ObjectReader::new(item, "stop")?;
            let stop = GradientStop {
                value: reader.f64("value")?,
                rgb: reader.u8x3("rgb")?,
            };
            reader.finish()?;
            Ok(stop)
        })
        .collect()
}
