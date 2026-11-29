#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn decode_camera(value: Value, field: &str) -> Result<ViewCamera, NamedViewError> {
    let Value::Object(map) = value else {
        return Err(invalid(field, "expected a JSON object"));
    };
    let mut map = map;
    let eye = take_point(&mut map, "eye")?;
    let target = take_point(&mut map, "target")?;
    let up = take_point(&mut map, "up")?;
    let Value::Object(mut projection_map) = take(&mut map, "projection")? else {
        return Err(invalid("projection", "expected a JSON object"));
    };
    let kind = take_string(&mut projection_map, "kind")?;
    let projection = match kind.as_str() {
        "orthographic" => ViewProjection::Orthographic {
            scale: take_number(&mut projection_map, "scale")?,
        },
        "perspective" => ViewProjection::Perspective {
            vertical_fov_radians: take_number(&mut projection_map, "vertical_fov")?,
        },
        other => {
            return Err(invalid(
                "projection.kind",
                format!("unknown projection {other:?}"),
            ))
        }
    };
    if let Some(key) = projection_map.keys().min() {
        return Err(invalid(
            "projection",
            format!("unknown field {key:?} (this writer cannot preserve it)"),
        ));
    }
    if let Some(key) = map.keys().min() {
        return Err(invalid(
            field,
            format!("unknown field {key:?} (this writer cannot preserve it)"),
        ));
    }
    Ok(ViewCamera {
        eye,
        target,
        up,
        projection,
    })
}
pub(crate) fn work_plane_to_json(plane: WorkPlane) -> Value {
    let mut map = Map::new();
    map.insert("origin".to_string(), json::encode_point3(plane.origin));
    map.insert("u".to_string(), json::encode_point3(plane.u));
    map.insert("v".to_string(), json::encode_point3(plane.v));
    Value::Object(map)
}
pub(crate) fn decode_work_plane(value: Value) -> Result<WorkPlane, NamedViewError> {
    let Value::Object(mut map) = value else {
        return Err(invalid("work_plane", "expected a JSON object"));
    };
    let origin = take_point(&mut map, "origin")?;
    let u = take_point(&mut map, "u")?;
    let v = take_point(&mut map, "v")?;
    if let Some(key) = map.keys().min() {
        return Err(invalid(
            "work_plane",
            format!("unknown field {key:?} (this writer cannot preserve it)"),
        ));
    }
    Ok(WorkPlane { origin, u, v })
}
pub(crate) fn space_to_json(space: &SpaceId) -> Value {
    let mut map = Map::new();
    match space {
        SpaceId::Model => {
            map.insert("kind".to_string(), Value::String("model".to_string()));
        }
        SpaceId::Paper(layout) => {
            map.insert("kind".to_string(), Value::String("paper".to_string()));
            map.insert("layout".to_string(), Value::from(layout.seq() as u64));
        }
        SpaceId::Block(block) => {
            map.insert("kind".to_string(), Value::String("block".to_string()));
            map.insert("block".to_string(), Value::from(block.seq() as u64));
        }
    }
    Value::Object(map)
}
pub(crate) fn decode_space(value: Value) -> Result<SpaceId, NamedViewError> {
    use crate::{BlockId, LayoutId};
    let Value::Object(mut map) = value else {
        return Err(invalid("space", "expected a JSON object"));
    };
    let kind = take_string(&mut map, "kind")?;
    let space = match kind.as_str() {
        "model" => SpaceId::Model,
        "paper" => {
            let raw = take_u64(&mut map, "layout")?;
            SpaceId::Paper(LayoutId::from_seq(raw))
        }
        "block" => {
            let raw = take_u64(&mut map, "block")?;
            SpaceId::Block(BlockId::from_seq(raw))
        }
        other => return Err(invalid("space.kind", format!("unknown space {other:?}"))),
    };
    if let Some(key) = map.keys().min() {
        return Err(invalid(
            "space",
            format!("unknown field {key:?} (this writer cannot preserve it)"),
        ));
    }
    Ok(space)
}
pub(crate) fn take_u64(map: &mut Map<String, Value>, key: &str) -> Result<u128, NamedViewError> {
    let raw = take(map, key)?
        .as_u64()
        .map(u128::from)
        .ok_or_else(|| invalid(key, "expected an unsigned integer"))?;
    if raw > crate::ymodel::id::MAX_ID as u128 {
        return Err(invalid(
            key,
            format!("{raw} is above the persisted identifier ceiling"),
        ));
    }
    Ok(raw)
}
