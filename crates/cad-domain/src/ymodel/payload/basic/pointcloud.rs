#![allow(unused_imports, unused_macros)]
use super::*;

/// `cad:PointCloud`: a decoded point cloud referenced by a bundled resource.
///
/// `resource` is always written as a JSON string or `null` (like
/// `cad:Image.file`), so the payload field set stays exactly the descriptor's.
pub(crate) fn encode_pointcloud(
    resource: Option<&str>,
    transform: &Transform3,
    bounds_min: Point3,
    bounds_max: Point3,
    point_count: u64,
    visible: bool,
) -> Value {
    object(
        "cad:PointCloud",
        vec![
            ("transform", encode_transform3(transform)),
            (
                "resource",
                resource.map_or(Value::Null, |key| Value::String(key.to_string())),
            ),
            ("bounds_min", json::encode_point3(bounds_min)),
            ("bounds_max", json::encode_point3(bounds_max)),
            ("point_count", Value::from(point_count)),
            ("visible", Value::Bool(visible)),
        ],
    )
}

pub(crate) fn decode_pointcloud(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:PointCloud")?;
    let transform = decode_transform3(&reader.take("transform")?)?;
    let resource = reader.opt_string("resource")?;
    let bounds_min = reader.point3("bounds_min")?;
    let bounds_max = reader.point3("bounds_max")?;
    let point_count = reader.u64("point_count")?;
    let visible = reader.bool("visible")?;
    reader.finish()?;
    Ok(SemanticGeometry::PointCloud {
        resource,
        transform,
        bounds_min,
        bounds_max,
        point_count,
        visible,
    })
}
