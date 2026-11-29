#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn decode_style(value: &Value) -> Result<GuideStyle, GuideError> {
    let style = value.as_object().ok_or_else(|| {
        GuideError::Invalid(
            markers::GUIDE_STYLE_INVALID,
            "style: expected an object".into(),
        )
    })?;
    if style.len() != 2 || !style.contains_key("color") || !style.contains_key("dashed") {
        return Err(GuideError::Invalid(
            markers::GUIDE_STYLE_INVALID,
            "style: expected exactly `color` and `dashed`".into(),
        ));
    }
    let color = style
        .get("color")
        .and_then(Value::as_array)
        .filter(|channels| channels.len() == 3)
        .and_then(|channels| {
            let mut bytes = [0_u8; 3];
            for (index, channel) in channels.iter().enumerate() {
                bytes[index] = u8::try_from(channel.as_u64()?).ok()?;
            }
            Some(bytes)
        })
        .ok_or_else(|| {
            GuideError::Invalid(
                markers::GUIDE_STYLE_INVALID,
                "style.color: expected three 0..=255 channels".into(),
            )
        })?;
    let dashed = style
        .get("dashed")
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            GuideError::Invalid(
                markers::GUIDE_STYLE_INVALID,
                "style.dashed: expected a boolean".into(),
            )
        })?;
    Ok(GuideStyle { color, dashed })
}
pub(crate) fn encode_point(point: Point3) -> Value {
    Value::Object(Map::from_iter([
        ("x".to_string(), Value::from(point.x)),
        ("y".to_string(), Value::from(point.y)),
        ("z".to_string(), Value::from(point.z)),
    ]))
}
pub(crate) fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
pub(crate) fn length(vector: Point3) -> f64 {
    vector.x.hypot(vector.y).hypot(vector.z)
}
pub(crate) fn decode_point(value: Option<&Value>, name: &str) -> Result<Point3, GuideError> {
    let value = value
        .ok_or_else(|| GuideError::Invalid(markers::GUIDE_INVALID, format!("{name}: missing")))?;
    let object = value.as_object().ok_or_else(|| {
        GuideError::Invalid(
            markers::GUIDE_INVALID,
            format!("{name}: expected an object"),
        )
    })?;
    if object.len() != 3 {
        return Err(GuideError::Invalid(
            markers::GUIDE_INVALID,
            format!("{name}: expected x, y and z"),
        ));
    }
    let component = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite())
            .ok_or_else(|| {
                GuideError::Invalid(
                    markers::GUIDE_INVALID,
                    format!("{name}.{key}: expected a finite number"),
                )
            })
    };
    Ok(Point3 {
        x: component("x")?,
        y: component("y")?,
        z: component("z")?,
    })
}
