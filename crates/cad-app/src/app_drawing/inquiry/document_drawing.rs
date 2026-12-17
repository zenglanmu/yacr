#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn document_drawing(
    app: &Application,
    command: &Command,
) -> CadResult<Arc<cad_db::DrawingDatabase>> {
    let document = app
        .workspace
        .documents
        .get(&command.document)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
    if document.id != command.document {
        return Err(CadError::StaleResult);
    }
    Ok(document.drawing.clone())
}
pub(crate) fn require_none_payload(command: &Command, name: &str) -> CadResult<()> {
    if matches!(command.payload, CommandPayload::None) {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!("{name} needs no payload")))
    }
}
pub(crate) fn fmt_point(p: Point3) -> String {
    format!("({:.6}, {:.6}, {:.6})", p.x, p.y, p.z)
}
pub(crate) fn space_label(space: &SpaceId) -> String {
    match space {
        SpaceId::Model => "Model".to_string(),
        SpaceId::Paper(layout) => format!("Paper({})", layout.0),
        SpaceId::Block(block) => format!("Block({})", block.0),
    }
}
pub(crate) fn layer_label(database: &cad_db::DrawingDatabase, layer: LayerId) -> String {
    match database.layer(layer) {
        Some(row) => row.name.clone(),
        None => format!("unresolved({})", layer.0),
    }
}
pub(crate) fn handle_label(entity: &cad_db::DbEntity) -> String {
    entity
        .object
        .source_handle
        .as_deref()
        .map(str::trim)
        .filter(|handle| !handle.is_empty())
        .unwrap_or("-")
        .to_string()
}
/// Canonical display-property projection for the `LIST` report.
///
/// It reads [`cad_db::DrawingDatabase::entity_render_attributes`] and the
/// entity's baked hidden flag through [`cad_db::DrawingDatabase::entity_hidden`]
/// (the authoritative imported display state for top-level rows), plus the
/// canonical round-trippable `SETENTITYPROPERTY` strings (`ByLayer`/`ByBlock`
/// stay symbolic; an explicit value is shown verbatim). `ltscale` is the
/// **effective** factor: [`cad_db::sanitize_linetype_scale`] maps a meaningless
/// non-finite/non-positive stored value to the identity `1.0` (the single rule
/// the importer and representation also use). Thickness and extrusion have no
/// stored model in this build, so the report says `not-modelled` instead of
/// inventing them.
pub(crate) fn display_summary(
    database: &cad_db::DrawingDatabase,
    entity: &cad_db::DbEntity,
) -> String {
    let attributes = database.entity_render_attributes(entity.id);
    let value = |key: &str| {
        crate::property_value::property_value(database, entity, key)
            .unwrap_or_else(|| "unresolved".to_string())
    };
    format!(
        "color={} linetype={} ltscale={:.6} lineweight={} transparency={} visible={} \
         source={:?} annotative={} thickness=not-modelled extrusion=not-modelled",
        value("color"),
        value("linetype"),
        cad_db::sanitize_linetype_scale(attributes.linetype_scale),
        value("lineweight"),
        value("transparency"),
        !database.entity_hidden(entity.id),
        attributes.geometry_source,
        attributes.annotative.annotative
    )
}
/// The type-specific names the report resolves from the drawing tables.
///
/// A TEXT keeps its `StyleId`; the name is resolved from the style table and
/// reported as `-` when the row is missing (never fabricated). A DIMENSION
/// carries its style **name** snapshot in the geometry, which is reported
/// verbatim. Every other kind returns an empty string so the stable prefix of
/// the report is unchanged.
pub(crate) fn type_summary(
    database: &cad_db::DrawingDatabase,
    geometry: &SemanticGeometry,
) -> String {
    match geometry {
        SemanticGeometry::Text { style, .. } => format!(
            " text_style={}",
            database
                .style(*style)
                .map(|row| row.name.as_str())
                .unwrap_or("-")
        ),
        SemanticGeometry::Dimension(dimension) => {
            format!(" dim_style={}", dimension.style_name())
        }
        _ => String::new(),
    }
}
/// A single-line, locale-neutral truncation of a text entity's stored string.
pub(crate) fn truncate_text(text: &str) -> String {
    const LIMIT: usize = 40;
    let mut out = String::new();
    for (index, ch) in text.chars().enumerate() {
        if index >= LIMIT {
            out.push_str("...");
            break;
        }
        match ch {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}
/// Compact geometry parameters for the `LIST` report.
///
/// Every arm reports only values the entity really stores; a value this build
/// cannot resolve is spelled out (`unresolved(...)`, `-`) rather than invented.
pub(crate) fn geometry_summary(
    database: &cad_db::DrawingDatabase,
    geometry: &SemanticGeometry,
) -> String {
    match geometry {
        SemanticGeometry::Line { start, end } => format!(
            "line start={} end={} length={:.6}",
            fmt_point(*start),
            fmt_point(*end),
            distance(*start, *end)
        ),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => format!(
            "circle center={} normal={} radius={radius:.6}",
            fmt_point(*center),
            fmt_point(*normal)
        ),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => format!(
            "arc center={} normal={} radius={radius:.6} start={start:.6} sweep={sweep:.6}",
            fmt_point(*center),
            fmt_point(*normal)
        ),
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => format!(
            "ellipse center={} normal={} major_axis={} ratio={ratio:.6} start={start:.6} \
             sweep={sweep:.6}",
            fmt_point(*center),
            fmt_point(*normal),
            fmt_point(*major_axis)
        ),
        SemanticGeometry::AttributeDefinition(definition) => format!(
            "attdef tag={:?} default={:?} height={:.6}",
            definition.tag, definition.default_value, definition.text.height
        ),
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => format!(
            "polyline vertices={} bulges={} closed={closed}",
            points.len(),
            bulges.len()
        ),
        SemanticGeometry::Spline {
            degree,
            control_points,
            ..
        } => format!(
            "spline degree={degree} control_points={}",
            control_points.len()
        ),
        SemanticGeometry::Point(position) => format!("point position={}", fmt_point(*position)),
        SemanticGeometry::Mesh(mesh) => format!(
            "mesh vertices={} triangles={}",
            mesh.vertices.len(),
            mesh.triangle_count()
        ),
        SemanticGeometry::Insert { block, .. } => format!(
            "insert block={} name={}",
            block.0,
            database.block_name(*block).unwrap_or("-")
        ),
        SemanticGeometry::Text {
            text,
            position,
            height,
            ..
        } => format!(
            "text \"{}\" position={} height={height:.6}",
            truncate_text(text),
            fmt_point(*position)
        ),
        SemanticGeometry::Shape {
            shape_name,
            code,
            position,
            size,
            ..
        } => format!(
            "shape name={} code={code} position={} size={size:.6}",
            if shape_name.is_empty() {
                "-"
            } else {
                shape_name.as_str()
            },
            fmt_point(*position)
        ),
        SemanticGeometry::Opaque {
            type_key,
            version,
            payload,
        } => format!(
            "opaque type={type_key} version={version} payload_bytes={}",
            payload.len()
        ),
        SemanticGeometry::Image {
            pixels,
            file,
            visible,
            ..
        } => format!(
            "image file={} pixels={}x{} visible={visible}",
            file.as_deref().unwrap_or("-"),
            pixels[0],
            pixels[1]
        ),
        SemanticGeometry::Mask { boundary, inverted } => {
            format!("mask boundary={} inverted={inverted}", boundary.len())
        }
        SemanticGeometry::Compound(children) => {
            format!("compound children={}", children.len())
        }
        SemanticGeometry::Dimension(dimension) => format!(
            "dimension kind={:?} measurement={:.6} display_items={}",
            dimension.kind(),
            dimension.measurement(),
            dimension.display().len()
        ),
        SemanticGeometry::Hatch(hatch) => {
            format!(
                "hatch loops={} display_items={}",
                hatch.loops().len(),
                hatch.display().len()
            )
        }
        SemanticGeometry::MultiLeader(leader) => {
            let content = match leader.content().kind() {
                MLeaderContentKind::None => "none",
                MLeaderContentKind::Text => "text",
                MLeaderContentKind::Block => "block",
                MLeaderContentKind::Tolerance => "tolerance",
            };
            format!(
                "multileader style={} content={content} roots={} lines={}",
                leader.style_name(),
                leader.roots().len(),
                leader.lines().len()
            )
        }
        SemanticGeometry::Table(table) => format!(
            "table style={} name={} rows={} columns={} display_items={}",
            if table.style_name().is_empty() {
                "-"
            } else {
                table.style_name()
            },
            if table.name().is_empty() {
                "-"
            } else {
                table.name()
            },
            table.rows().len(),
            table.columns().len(),
            table.display().len()
        ),
        // A body reports its stored topology class, whether the exact B-rep is
        // present, and the display cache's own counts; no volume, area or
        // bounding box is derived from the tessellation.
        SemanticGeometry::Body3d(body) => {
            let exact = match &body.exact {
                BodyExact::Exact(_) => "brep".to_string(),
                BodyExact::Unavailable { reason } => format!("unavailable({reason})"),
            };
            format!(
                "body kind={:?} exact={exact} mesh_vertices={} mesh_triangles={} edges={}",
                body.kind,
                body.display.mesh.vertices.len(),
                body.display.mesh.triangle_count(),
                body.display.edges.len()
            )
        }
        SemanticGeometry::PointCloud {
            resource,
            point_count,
            visible,
            ..
        } => format!(
            "pointcloud resource={} points={point_count} visible={visible}",
            resource.as_deref().unwrap_or("-")
        ),
    }
}
