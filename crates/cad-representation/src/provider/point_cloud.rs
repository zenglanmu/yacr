//! Point-cloud display provider.
//!
//! A `SemanticGeometry::PointCloud` resolves its content-addressed resource key
//! through the decoded-point-cloud cache on the representation context, applies
//! the entity's local-to-world transform, and emits `DisplayPrimitive::Points`
//! fragments. RGB colours are quantised into a small number of buckets because
//! the existing line/point render batch carries one colour per batch; the bucket
//! colour is a declared display approximation, not a fabricated exact colour.
//!
//! Very large clouds are uniformly decimated for display to a bounded budget;
//! the diagnostic reports the real shown/total count so omission is explicit.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::*;

/// Upper bound on points emitted into CPU display fragments for one point cloud
/// entity. Decoding still retains the full bounded cloud; display sampling is a
/// separate, reported step.
pub const MAX_DISPLAY_POINTS: usize = 1_000_000;

/// Number of quantisation levels per RGB channel (6 → 216 buckets).
const COLOR_LEVELS: u8 = 6;

#[allow(clippy::too_many_arguments)]
pub(crate) fn point_cloud_primitive(
    entity: &DbEntity,
    resource: Option<&str>,
    transform: &Transform3,
    visible: bool,
    context: &RepresentationContext,
    source: SelectionRef,
    _geometry_source: GeometrySource,
    representation: &mut DisplayRepresentation,
) {
    if !visible {
        return;
    }
    let Some(resource) = resource else {
        representation.completeness =
            representation
                .completeness
                .clone()
                .combine(Completeness::Partial(vec![
                    "point cloud has no resource key".into(),
                ]));
        representation.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "pointcloud.resource_unresolved".into(),
            message: "point cloud entity has no resource key".into(),
        });
        return;
    };
    let key = ResourceKey(resource.to_string());
    let Some(cloud) = context
        .point_clouds
        .as_ref()
        .and_then(|cache| cache.get(&key))
    else {
        representation.completeness =
            representation
                .completeness
                .clone()
                .combine(Completeness::Partial(vec![
                    "point cloud resource is not decoded".into(),
                ]));
        representation.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "pointcloud.resource_unresolved".into(),
            message: format!("point cloud resource `{resource}` is not available in this build"),
        });
        return;
    };
    if cloud.points.is_empty() {
        return;
    }
    for note in &cloud.notes {
        representation.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "pointcloud.note".into(),
            message: note.clone(),
        });
    }
    let total = cloud.points.len();
    let step = display_stride(total);
    let shown = total.div_ceil(step);
    if step > 1 {
        representation.completeness =
            representation
                .completeness
                .clone()
                .combine(Completeness::Partial(vec![format!(
                    "point cloud display decimated to {shown} of {total} points"
                )]));
        representation.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "pointcloud.display_decimated".into(),
            message: format!(
                "display draws every {step}th point ({shown} of {total}); the full decoded cloud \
                 remains in the document resource"
            ),
        });
    }

    // Bucket by quantised RGB. With no colours, one batch keeps the entity/layer
    // colour symbolic (resolved later by `build_expanded`).
    let mut buckets: BTreeMap<[u8; 3], Vec<Point3>> = BTreeMap::new();
    for index in (0..total).step_by(step) {
        let world = transform.apply_point(cloud.points[index]);
        if !cad_geometry::is_finite(world) {
            continue;
        }
        let color = cloud
            .colors
            .as_ref()
            .and_then(|colors| colors.get(index).copied())
            .map(quantize_color);
        buckets
            .entry(color.unwrap_or([255, 255, 255]))
            .or_default()
            .push(world);
    }
    let has_colors = cloud.colors.is_some();
    for (bucket, points) in buckets {
        if points.is_empty() {
            continue;
        }
        let color = if has_colors {
            [
                bucket[0] as f32 / 255.0,
                bucket[1] as f32 / 255.0,
                bucket[2] as f32 / 255.0,
            ]
        } else {
            DEFAULT_RENDER_COLOR
        };
        representation.fragments.push(DisplayFragment {
            source: source.clone(),
            geometry_source: GeometrySource::UserPoints,
            precision: Precision::Approximate { error_bound: None },
            alpha: 1.0,
            draw_order: entity.draw_order,
            color,
            color_unresolved: !has_colors,
            lineweight: DEFAULT_LINEWEIGHT_MM,
            lineweight_unresolved: true,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: true,
            linetype_scale: 1.0,
            primitive: DisplayPrimitive::Points(Arc::from(points.into_boxed_slice())),
        });
    }
}

/// Uniform display sampling stride for `total` points: 1 under the display
/// budget, otherwise the smallest stride that keeps the shown count within it.
pub(crate) fn display_stride(total: usize) -> usize {
    if total > MAX_DISPLAY_POINTS {
        total.div_ceil(MAX_DISPLAY_POINTS)
    } else {
        1
    }
}

fn quantize_color(rgb: [u8; 3]) -> [u8; 3] {
    let levels = u16::from(COLOR_LEVELS - 1);
    let quant = |channel: u8| -> u8 {
        let scaled = (u16::from(channel) * levels + 127) / 255;
        let value = scaled * 255 / levels;
        value as u8
    };
    [quant(rgb[0]), quant(rgb[1]), quant(rgb[2])]
}
