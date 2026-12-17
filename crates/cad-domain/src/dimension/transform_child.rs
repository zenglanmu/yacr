#![allow(unused_imports, unused_macros)]
use super::*;

/// Transform one display child. `Spline`/`Shape`/`Opaque` and other kinds this
/// build cannot place under a similarity are refused, so the whole dimension is
/// refused rather than partially moved.
pub(crate) fn transform_child(
    child: &SemanticGeometry,
    transform: &Transform3,
    scale_factor: f64,
    delta: f64,
) -> CadResult<SemanticGeometry> {
    let p = |point: Point3| transform.apply_point(point);
    Ok(match child {
        SemanticGeometry::Line { start, end } => SemanticGeometry::Line {
            start: p(*start),
            end: p(*end),
        },
        SemanticGeometry::Point(point) => SemanticGeometry::Point(p(*point)),
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => SemanticGeometry::Polyline {
            points: points.iter().map(|point| p(*point)).collect(),
            bulges: bulges.clone(),
            closed: *closed,
            width: 0.0,
        },
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => SemanticGeometry::Circle {
            center: p(*center),
            normal: mapped_normal(*normal, transform),
            radius: radius.abs() * scale_factor,
        },
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => SemanticGeometry::Arc {
            center: p(*center),
            normal: mapped_normal(*normal, transform),
            radius: radius.abs() * scale_factor,
            start: start + delta,
            sweep: *sweep,
        },
        SemanticGeometry::Mesh(mesh) => {
            let normals = if mesh.normals.is_empty() {
                Vec::new()
            } else {
                mesh.normals
                    .iter()
                    .map(|n| mapped_normal(*n, transform))
                    .collect()
            };
            SemanticGeometry::Mesh(Mesh {
                vertices: mesh.vertices.iter().map(|point| p(*point)).collect(),
                triangles: mesh.triangles.clone(),
                normals,
                face_sources: mesh.face_sources.clone(),
                colors: mesh.colors.clone(),
                // A similarity moves the surface but not its parameterisation
                // (ADR-0038 D1: UV belongs to the surface), so both texture
                // fields are carried unchanged.
                uvs: mesh.uvs.clone(),
                texture: mesh.texture.clone(),
                // PBR is material data, not placement (ADR-0039 D1).
                pbr: mesh.pbr.clone(),
            })
        }
        SemanticGeometry::Text {
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            line_spacing,
            mirrored,
        } => SemanticGeometry::Text {
            text: text.clone(),
            position: p(*position),
            style: *style,
            height: height * scale_factor,
            rotation: rotation + delta,
            font: font.clone(),
            h_align: *h_align,
            v_align: *v_align,
            // The boundary is a world-space length, like `height`, so a
            // similarity scales it; nulling it would silently re-flow the text.
            wrap_width: wrap_width.map(|width| width * scale_factor),
            // A dimensionless scale is unaffected by a similarity transform.
            width_factor: *width_factor,
            // Both halves of the spacing are dimensionless ratios; keep them.
            line_spacing: *line_spacing,
            // A similarity keeps the glyph-mirror bit.
            mirrored: *mirrored,
        },
        other => {
            return Err(CadError::Unsupported(format!(
                "dimension display child {} cannot be transformed",
                child_kind(other)
            )));
        }
    })
}
pub(crate) fn child_kind(geometry: &SemanticGeometry) -> &'static str {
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
        SemanticGeometry::Image { .. } => "Image",
        SemanticGeometry::Mask { .. } => "Mask",
        SemanticGeometry::Dimension(_) => "Dimension",
        SemanticGeometry::Hatch(_) => "Hatch",
        SemanticGeometry::MultiLeader(_) => "MultiLeader",
        // A dimension's display never contains a table (defensive kind name).
        SemanticGeometry::Table(_) => "Table",
        // A dimension's display never contains a block attribute definition.
        SemanticGeometry::AttributeDefinition(_) => "AttributeDefinition",
        // A dimension's display never contains a point cloud.
        SemanticGeometry::PointCloud { .. } => "PointCloud",
    }
}
