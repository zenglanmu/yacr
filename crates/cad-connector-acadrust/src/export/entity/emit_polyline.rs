#![allow(unused_imports, unused_macros)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_polyline(
    doc: &mut CadDocument,
    entity: &DbEntity,
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    width: f64,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
) -> CadResult<()> {
    let object = Some(entity.object.id);
    let z0 = points.first().map(|p| p.z).unwrap_or(0.0);
    let z_constant = points.iter().all(|p| (p.z - z0).abs() <= 1e-9);
    let has_bulge = bulges.iter().any(|b| b.abs() > 1e-12);
    let (common, reasons) = common_for(doc, entity, ctx);
    if z_constant {
        // Planar, z-constant: an exact LWPOLYLINE (bulges preserved).
        let mut lw = LwPolyline::new();
        lw.elevation = z0;
        lw.normal = Vector3::UNIT_Z;
        lw.is_closed = closed;
        // DXF group 43 (constant width). `0` is the writer's own "omit" state,
        // so a hairline polyline writes exactly the pre-width file. Per-vertex
        // 40/41 start/end widths stay 0: the domain models no taper.
        lw.constant_width = width;
        lw.vertices = points
            .iter()
            .enumerate()
            .map(|(index, p)| LwVertex {
                location: Vector2::new(p.x, p.y),
                bulge: bulges.get(index).copied().unwrap_or(0.0),
                start_width: 0.0,
                end_width: 0.0,
                vertex_id: 0,
            })
            .collect();
        lw.common = common;
        acc.push(EntityType::LwPolyline(lw), ctx)?;
        acc.record(
            object,
            "polyline",
            with_reasons(MappingOutcome::Exact, reasons),
        );
    } else {
        let mut poly = Polyline3D::from_points(points.iter().map(|p| v3(*p)).collect());
        poly.flags.closed = closed;
        poly.common = common;
        acc.push(EntityType::Polyline3D(poly), ctx)?;
        let mut reasons = reasons;
        if has_bulge {
            reasons.push("non-planar polyline bulges linearized to straight segments".into());
        }
        if width > 0.0 {
            // A POLYLINE3D has no constant-width group; keep the width in the
            // domain and report the export gap instead of dropping it silently.
            reasons
                .push("uniform polyline width is not exported for a non-planar POLYLINE3D".into());
        }
        if has_bulge {
            acc.record(object, "polyline_bulge", MappingOutcome::Converted(reasons));
        } else if width > 0.0 {
            // The width is the only lossy part: POLYLINE3D has no width group.
            acc.record(object, "polyline", MappingOutcome::Converted(reasons));
        } else {
            acc.record(
                object,
                "polyline",
                with_reasons(MappingOutcome::Exact, reasons),
            );
        }
    }
    Ok(())
}
/// The `SemanticGeometry` variant name, for diagnostics.
pub(crate) fn kind_name(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Line { .. } => "Line",
        SemanticGeometry::Polyline { .. } => "Polyline",
        SemanticGeometry::Circle { .. } => "Circle",
        SemanticGeometry::Arc { .. } => "Arc",
        SemanticGeometry::Ellipse { .. } => "Ellipse",
        SemanticGeometry::Spline { .. } => "Spline",
        SemanticGeometry::Point(_) => "Point",
        SemanticGeometry::Mesh(_) => "Mesh",
        SemanticGeometry::Body3d(_) => "Body3d",
        SemanticGeometry::Insert { .. } => "Insert",
        SemanticGeometry::Text { .. } => "Text",
        SemanticGeometry::Shape { .. } => "Shape",
        SemanticGeometry::Opaque { .. } => "Opaque",
        SemanticGeometry::Compound(_) => "Compound",
        SemanticGeometry::Dimension(_) => "Dimension",
        SemanticGeometry::Hatch(_) => "Hatch",
        SemanticGeometry::MultiLeader(_) => "MultiLeader",
        SemanticGeometry::Table(_) => "Table",
        SemanticGeometry::Image { .. } => "Image",
        SemanticGeometry::Mask { .. } => "Mask",
        SemanticGeometry::AttributeDefinition(_) => "AttributeDefinition",
        SemanticGeometry::PointCloud { .. } => "PointCloud",
    }
}
