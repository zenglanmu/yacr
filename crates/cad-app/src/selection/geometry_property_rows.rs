#![allow(unused_imports, unused_macros)]
use super::*;

use std::collections::BTreeSet;

/// The number of distinct persisted source faces, or no row at all when the
/// mesh carries no face identity.
///
/// `0` would read as "this mesh has no faces", which is false for a mesh that
/// simply was not built from SketchUp faces; omitting the row is the honest
/// answer. The same key is what `ERASE`/`PAINT`/`PRESSPULL` address.
fn face_rows(mesh: &cad_domain::Mesh) -> Vec<PropertyRow> {
    let distinct: BTreeSet<&str> = mesh
        .face_sources
        .iter()
        .filter_map(|source| source.as_ref().map(|id| id.source_key.as_str()))
        .collect();
    if distinct.is_empty() {
        Vec::new()
    } else {
        vec![PropertyRow::new("faces", distinct.len().to_string())]
    }
}

/// Geometry-specific basics for each supported semantic geometry.
///
/// Only true, computed values are emitted. Curved lengths are not invented
/// here; callers that need an exact length use the measure engine.
pub(crate) fn geometry_property_rows(geometry: &SemanticGeometry) -> Vec<PropertyRow> {
    match geometry {
        SemanticGeometry::Line { start, end } => vec![
            PropertyRow::new("start", point_label(*start)),
            PropertyRow::new("end", point_label(*end)),
            PropertyRow::new("length", format!("{:.6}", distance(*start, *end))),
        ],
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => vec![
            PropertyRow::new("vertices", points.len().to_string()),
            PropertyRow::new("closed", closed.to_string()),
            PropertyRow::new("bulges", bulges.len().to_string()),
        ],
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => vec![
            PropertyRow::new("center", point_label(*center)),
            PropertyRow::new("normal", point_label(*normal)),
            PropertyRow::new("radius", format!("{radius:.6}")),
        ],
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => vec![
            PropertyRow::new("center", point_label(*center)),
            PropertyRow::new("radius", format!("{radius:.6}")),
            PropertyRow::new("start_angle", format!("{start:.6}")),
            PropertyRow::new("sweep", format!("{sweep:.6}")),
        ],
        SemanticGeometry::Ellipse {
            center,
            ratio,
            start,
            sweep,
            ..
        } => vec![
            PropertyRow::new("center", point_label(*center)),
            PropertyRow::new("ratio", format!("{ratio:.6}")),
            PropertyRow::new("start_angle", format!("{start:.6}")),
            PropertyRow::new("sweep", format!("{sweep:.6}")),
        ],
        SemanticGeometry::Spline {
            degree,
            control_points,
            ..
        } => vec![
            PropertyRow::new("degree", degree.to_string()),
            PropertyRow::new("control_points", control_points.len().to_string()),
        ],
        SemanticGeometry::Point(p) => vec![PropertyRow::new("position", point_label(*p))],
        // ADR-0055: the attribute editing panel is a later lane. Returning no
        // rows keeps the shared identity/space/layer rows and adds no new i18n
        // key that nothing can edit yet.
        SemanticGeometry::AttributeDefinition(_) => Vec::new(),
        SemanticGeometry::Mesh(mesh) => {
            let mut rows = vec![PropertyRow::new(
                "vertices",
                mesh.vertices.len().to_string(),
            )];
            rows.extend(face_rows(mesh));
            rows.push(PropertyRow::new(
                "triangles",
                mesh.triangle_count().to_string(),
            ));
            rows
        }
        SemanticGeometry::Insert { block, .. } => {
            vec![PropertyRow::new("block", block.0.to_string())]
        }
        SemanticGeometry::Text {
            text,
            position,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            line_spacing,
            ..
        } => vec![
            PropertyRow::new("text", text.clone()),
            PropertyRow::new("position", point_label(*position)),
            PropertyRow::new("height", format!("{height:.6}")),
            PropertyRow::new(
                "font",
                font.clone().unwrap_or_else(|| "unknown".to_string()),
            ),
            // The stored `rotation` is in radians (see the domain field); the
            // panel shows degrees, the unit the TEXT creation parameter and the
            // DXF group use. The stored angle is shown as-is, never wrapped.
            PropertyRow::new("rotation", format!("{:.6}", rotation.to_degrees())),
            // The stored horizontal/vertical alignment pair, rendered as the
            // two wire tokens the payload uses (`left/baseline`, `center/middle`).
            PropertyRow::new(
                "attachment",
                format!("{}/{}", align_h_token(*h_align), align_v_token(*v_align)),
            ),
            // Stored preset width scale; `1.000000` is the neutral value.
            PropertyRow::new("width_factor", format!("{width_factor:.6}")),
            // Both stored halves of the line spacing: the factor and the style
            // token (`at_least`/`exactly`), never a normalized layout value.
            PropertyRow::new(
                "line_spacing",
                format!(
                    "{:.6} {}",
                    line_spacing.factor,
                    line_spacing_style_token(line_spacing.style)
                ),
            ),
            // `None` is the stored "no wrap boundary" value. The row reports
            // that fact instead of inventing a width or dropping the key.
            PropertyRow::new(
                "wrap_width",
                match wrap_width {
                    Some(width) => format!("{width:.6}"),
                    None => "none".to_string(),
                },
            ),
        ],
        SemanticGeometry::Shape {
            shape_name,
            code,
            position,
            size,
            font,
            ..
        } => vec![
            PropertyRow::new(
                "shape",
                if shape_name.is_empty() {
                    code.to_string()
                } else {
                    shape_name.clone()
                },
            ),
            PropertyRow::new("position", point_label(*position)),
            PropertyRow::new("size", format!("{size:.6}")),
            PropertyRow::new(
                "font",
                font.clone().unwrap_or_else(|| "unknown".to_string()),
            ),
        ],
        SemanticGeometry::Opaque {
            type_key,
            version,
            payload,
        } => vec![
            PropertyRow::new("opaque_type", type_key.clone()),
            PropertyRow::new("opaque_version", version.to_string()),
            PropertyRow::new("payload_bytes", payload.len().to_string()),
        ],
        // True, stored metadata only: no geometric length is invented for an
        // image (its world extent lives in the placement vectors).
        SemanticGeometry::Image {
            pixels,
            file,
            visible,
            ..
        } => vec![
            PropertyRow::new("pixels", format!("{} x {}", pixels[0], pixels[1])),
            PropertyRow::new("file", file.clone().unwrap_or_else(|| "none".to_string())),
            PropertyRow::new("visible", visible.to_string()),
        ],
        // Reuse the existing `vertices` / `file` / `visible` rows so the
        // property panel needs no new copy: these are the stored point count,
        // content-addressed resource key and visibility flag.
        SemanticGeometry::PointCloud {
            resource,
            point_count,
            visible,
            ..
        } => vec![
            PropertyRow::new("vertices", point_count.to_string()),
            PropertyRow::new(
                "file",
                resource.clone().unwrap_or_else(|| "none".to_string()),
            ),
            PropertyRow::new("visible", visible.to_string()),
        ],
        SemanticGeometry::Mask { boundary, inverted } => vec![
            PropertyRow::new("boundary", boundary.len().to_string()),
            PropertyRow::new("inverted", inverted.to_string()),
        ],
        SemanticGeometry::Compound(children) => {
            vec![PropertyRow::new("children", children.len().to_string())]
        }
        SemanticGeometry::Dimension(dimension) => vec![
            PropertyRow::new("subtype", format!("{:?}", dimension.kind())),
            PropertyRow::new("measurement", format!("{:.6}", dimension.measurement())),
            PropertyRow::new("display", dimension.display().len().to_string()),
        ],
        SemanticGeometry::Hatch(hatch) => {
            let fill = match hatch.fill() {
                HatchFill::Solid => "solid".to_string(),
                HatchFill::Pattern(pattern) => format!("pattern {}", pattern.name),
                HatchFill::Gradient(gradient) => format!("gradient {}", gradient.name()),
            };
            vec![
                PropertyRow::new("loops", hatch.loops().len().to_string()),
                PropertyRow::in_group(
                    "style",
                    format!("{:?}", hatch.style()),
                    PropertyGroup::Display,
                ),
                PropertyRow::new("fill", fill),
                PropertyRow::new("display", hatch.display().len().to_string()),
            ]
        }
        // Stored metadata only: the derived display is not re-described here.
        SemanticGeometry::MultiLeader(multileader) => vec![
            PropertyRow::in_group(
                "style",
                multileader.style_name().to_string(),
                PropertyGroup::Text,
            ),
            // The stored annotation content kind (`172`/style `170`): MTEXT,
            // BLOCK, TOLERANCE or NONE. It is read-only here — the editable text
            // stays the selection's text capability (TEXTEDIT / MLEADEREDIT
            // TEXT), and the block/tolerance models have no editable field.
            PropertyRow::in_group(
                "content",
                multileader.content().kind().token(),
                PropertyGroup::Text,
            ),
            PropertyRow::new("roots", multileader.roots().len().to_string()),
            PropertyRow::new("lines", multileader.lines().len().to_string()),
            PropertyRow::new("display", multileader.display().len().to_string()),
        ],
        // Stored metadata only: the derived display is not re-described here.
        SemanticGeometry::Table(table) => vec![
            PropertyRow::new("rows", table.rows().len().to_string()),
            PropertyRow::new("columns", table.columns().len().to_string()),
            PropertyRow::new(
                "cells",
                table
                    .rows()
                    .iter()
                    .map(|row| row.cells.len())
                    .sum::<usize>()
                    .to_string(),
            ),
            PropertyRow::in_group(
                "style_name",
                table.style_name().to_string(),
                PropertyGroup::Text,
            ),
            PropertyRow::new("name", table.name().to_string()),
        ],
        // Stored display-cache facts only. The body's source class lives in the
        // entity `type_key` (it is not re-derived from the geometry), and no
        // volume/area row is invented from the display tessellation.
        SemanticGeometry::Body3d(body) => {
            let mut rows = vec![PropertyRow::new(
                "vertices",
                body.display.mesh.vertices.len().to_string(),
            )];
            rows.extend(face_rows(&body.display.mesh));
            rows.push(PropertyRow::new(
                "triangles",
                body.display.mesh.triangle_count().to_string(),
            ));
            rows
        }
    }
}
/// Wire token for the horizontal text alignment (matches the payload's
/// `h_align` token, so the property row and the stored form agree).
fn align_h_token(align: cad_domain::TextAlignH) -> &'static str {
    match align {
        cad_domain::TextAlignH::Left => "left",
        cad_domain::TextAlignH::Center => "center",
        cad_domain::TextAlignH::Right => "right",
    }
}
/// Wire token for the vertical text alignment (matches `v_align`).
fn align_v_token(align: cad_domain::TextAlignV) -> &'static str {
    match align {
        cad_domain::TextAlignV::Baseline => "baseline",
        cad_domain::TextAlignV::Bottom => "bottom",
        cad_domain::TextAlignV::Middle => "middle",
        cad_domain::TextAlignV::Top => "top",
    }
}
/// Token for the line-spacing style half (`at_least` / `exactly`).
fn line_spacing_style_token(style: cad_domain::TextLineSpacingStyle) -> &'static str {
    match style {
        cad_domain::TextLineSpacingStyle::AtLeast => "at_least",
        cad_domain::TextLineSpacingStyle::Exactly => "exactly",
    }
}
pub(crate) fn point_label(p: Point3) -> String {
    format!("{:.6}, {:.6}, {:.6}", p.x, p.y, p.z)
}
pub(crate) fn distance(a: Point3, b: Point3) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}
/// Convenience: build a model-space selection ref for a plain entity (no
/// instance path, no sub-element).
pub fn model_ref(document: cad_domain::DocumentId, entity: EntityId) -> SelectionRef {
    SelectionRef {
        document,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}
