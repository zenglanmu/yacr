//! Clip, dash and attribute helpers for provider expansion.
//!
//! Split out of `expand.rs`; each function body is unchanged.

use crate::layout::{clip_conic, clip_polyline, WorldRectBoundary};
use crate::*;

use cad_db::LayerScope;

use super::clip::ClipDepth;
use super::clip_emit::emit_clipped;
use super::default::attribute_value_fragments;
use super::depth::{
    depth_straddle_message, filter_runs_by_depth, primitive_depth_kind, primitive_depth_span,
};

/// Clip one analytic conic against every piece of `region`.
///
/// A rectangle piece goes through `clip_conic_to_rect`, so an axis-aligned
/// block clip produces exactly the parameter slices it always did. `Err` is the
/// shared clipper's refusal (non-finite parameters): the caller keeps the whole
/// conic, never the slices it happened to get.
pub(super) fn clip_conic_region(
    conic: &ConicSegment,
    region: &WorldRectBoundary,
) -> Result<Vec<ConicSegment>, ClipRefusal> {
    let mut pieces = Vec::new();
    for piece in region.pieces() {
        pieces.extend(clip_conic(conic, piece)?);
    }
    Ok(pieces)
}

/// Record one `XCLIP` degradation: a `Partial` completeness plus a diagnostic.
pub(super) fn report_xclip(
    out: &mut DisplayRepresentation,
    entity: &DbEntity,
    code: &str,
    message: &str,
) {
    out.completeness = weaker_completeness(
        &out.completeness,
        &Completeness::Partial(vec![message.to_string()]),
    );
    out.diagnostics.push(Diagnostic {
        object: Some(ObjectId(entity.id.0)),
        code: code.into(),
        message: message.to_string(),
    });
}

/// The dash pattern a layer's linetype **name** resolves to in this drawing.
///
/// [`cad_db::LayerAttributes::linetype`] is a name (DXF group `6`), not a
/// pattern, so the pattern has to come from the drawing's linetype table —
/// matched case-insensitively, the way the source table names linetypes.
///
/// `None` means the drawing defines no entry under that name (including the
/// empty name): the caller then draws the line continuous **and** flags it
/// unresolved, never a fabricated pattern.
pub(super) fn layer_linetype_pattern(
    database: &DrawingDatabase,
    layer: &LayerAttributes,
) -> Option<LinetypePattern> {
    let name = layer.linetype.trim();
    if name.is_empty() {
        return None;
    }
    database
        .linetypes()
        .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(name))
        .map(|linetype| linetype.pattern.clone())
}

/// Transform a world-space polyline, subdivide it into dashes and push the
/// resulting line/segment fragments.
///
/// Shared by `Lines` fragments and by the chord expansion of a `Conic`
/// fragment, so the two paths cannot diverge.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_polyline(
    entity: &DbEntity,
    points: &[Point3],
    transform: &Transform3,
    path: &InstancePath,
    source: &SelectionRef,
    attributes: &EntityRenderAttributes,
    own_alpha: f32,
    own_color: [f32; 3],
    color_unresolved: bool,
    own_lineweight: f32,
    lineweight_unresolved: bool,
    own_linetype: &LinetypePattern,
    linetype_unresolved: bool,
    linetype_scale: f32,
    // Inherited display order (see `expand_entity`): the INSERT's order for a
    // block's children, the entity's own at the root.
    draw_order: i64,
    // World-space clip region of the containing INSERT's `XCLIP` boundary, if
    // any. The polyline is clipped **after** dash subdivision so a dash crossing
    // the boundary is cut exactly and a fully outside dash disappears; a
    // multi-piece region is clipped piece by piece.
    clip: Option<&WorldRectBoundary>,
    // World-space clip **depth** band of the containing INSERT's `XCLIP`, if any.
    // Applied per run (per dash in packed mode) before the XY cut: a run wholly
    // outside the band disappears, a run crossing it is kept whole and reported.
    depth: Option<ClipDepth>,
    packed_configured: bool,
    global_lt_scale: f64,
    out: &mut DisplayRepresentation,
) {
    // Dash subdivision happens on the transformed world-space polyline so arc
    // length is measured in final units.
    let world: Vec<Point3> = points.iter().map(|p| transform.apply_point(*p)).collect();
    let packed = packed_configured && own_alpha == 1.0;
    let (runs, fallback_reason) = if packed {
        let (segments, reason) = if own_linetype.is_continuous() {
            (world.windows(2).flatten().copied().collect(), None)
        } else {
            match cad_geometry::dash_polyline_segments(
                &world,
                &own_linetype.elements,
                linetype_scale as f64 * global_lt_scale,
            ) {
                Ok(segments) => (segments, None),
                Err(issue) => (
                    world.windows(2).flatten().copied().collect(),
                    Some(issue.reason().to_string()),
                ),
            }
        };
        (vec![segments], reason)
    } else {
        subdivide_dashes(&world, own_linetype, linetype_scale as f64, global_lt_scale)
    };
    if let Some(reason) = fallback_reason {
        out.completeness = weaker_completeness(
            &out.completeness,
            &Completeness::Partial(vec![format!(
                "linetype dashes could not be generated: {reason}"
            )]),
        );
        out.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "representation.linetype_fallback".into(),
            message: format!("linetype dashes fell back to continuous: {reason}"),
        });
    }
    let runs = match depth {
        Some(band) => filter_runs_by_depth(entity, runs, band, packed, out),
        None => runs,
    };
    let runs = match clip {
        Some(region) => clip_polyline_runs(runs, region, packed),
        None => runs,
    };
    let runs = if packed {
        // Preserve all segments (including corners) but avoid duplicating paths
        // and styles once per dash. Bound each packed fragment so downstream GPU
        // buffers stay small.
        let mut packed = Vec::new();
        let mut chunk: Vec<Point3> = Vec::new();
        for run in runs {
            for pair in run.as_chunks::<2>().0 {
                if let Some(origin) = chunk.first() {
                    if pair.iter().any(|p| {
                        [p.x - origin.x, p.y - origin.y, p.z - origin.z]
                            .iter()
                            .any(|v| !v.is_finite() || v.abs() > 8192.0)
                    }) {
                        packed.push(std::mem::take(&mut chunk));
                    }
                }
                chunk.extend_from_slice(pair);
                if chunk.len() == 65_536 {
                    packed.push(std::mem::take(&mut chunk));
                }
            }
        }
        if !chunk.is_empty() {
            packed.push(chunk);
        }
        packed
    } else {
        runs
    };
    for run in runs {
        if run.len() < 2 {
            continue;
        }
        let mut source = source.clone();
        source.instance = path.clone();
        out.fragments.push(DisplayFragment {
            source,
            geometry_source: attributes.geometry_source.clone(),
            precision: precision_for_source(&attributes.geometry_source),
            alpha: own_alpha,
            color: own_color,
            color_unresolved,
            lineweight: own_lineweight,
            lineweight_unresolved,
            linetype: own_linetype.clone(),
            linetype_unresolved,
            linetype_scale,
            draw_order,
            primitive: if packed {
                DisplayPrimitive::LineSegments(Arc::from(run.into_boxed_slice()))
            } else {
                DisplayPrimitive::Lines(Arc::from(run.into_boxed_slice()))
            },
        });
    }
}

/// Clip every run of a polyline bundle to `region`.
///
/// A packed bundle is a flat list of independent endpoint pairs (`LineSegments`
/// semantics), so each pair is clipped on its own; an unpacked run is one
/// continuous polyline and is clipped as a whole so the surviving pieces stay
/// joined. A multi-piece region (a nested intersection) is clipped piece by
/// piece: the union of the surviving runs is exactly the visible part.
///
/// A rectangle piece goes through `clip_polyline_to_rect` (Liang–Barsky), so a
/// rectangular block clip produces exactly the runs it produced before polygons
/// were supported.
fn clip_polyline_runs(
    runs: Vec<Vec<Point3>>,
    region: &WorldRectBoundary,
    packed: bool,
) -> Vec<Vec<Point3>> {
    let mut out = Vec::new();
    for piece in region.pieces() {
        for run in &runs {
            if packed {
                for pair in run.as_chunks::<2>().0 {
                    out.extend(clip_polyline(pair, piece));
                }
            } else {
                out.extend(clip_polyline(run, piece));
            }
        }
    }
    out
}

/// Draw one `INSERT` attribute value through the shared text path.
///
/// The value is stored in the reference's block-local frame, so it takes the
/// same composed transform, the same block-clip/depth treatment and the same
/// appearance resolution as a block member. The text itself is produced by
/// [`attribute_value_fragments`] (the one text renderer), never by a second
/// shaping path.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_attribute_value(
    database: &DrawingDatabase,
    entity: &DbEntity,
    value: &AttributeValue,
    context: &RepresentationContext,
    transform: &Transform3,
    path: &InstancePath,
    layers: LayerScope,
    parent_alpha: f32,
    parent_color: Option<[f32; 3]>,
    parent_lineweight: Option<f32>,
    parent_linetype: &LinetypePattern,
    parent_linetype_scale: f32,
    draw_order: i64,
    clip: Option<&WorldRectBoundary>,
    depth: Option<ClipDepth>,
    out: &mut DisplayRepresentation,
) {
    let layer = database.layer_attributes(layers.effective_layer(value.layer));
    let alpha = resolve_alpha(value.appearance.transparency, parent_alpha, layer.opacity);
    let (color, color_unresolved) =
        resolve_color(value.appearance.color, parent_color, layer.color.rgb);
    let (lineweight, lineweight_unresolved) = resolve_lineweight(
        value.appearance.lineweight,
        parent_lineweight,
        layer.lineweight,
    );
    let layer_linetype = layer_linetype_pattern(database, &layer);
    let (linetype, linetype_unresolved, linetype_scale) = resolve_linetype(
        value.appearance.linetype.clone(),
        value.appearance.linetype_scale,
        Some((parent_linetype, parent_linetype_scale)),
        layer_linetype.as_ref(),
    );

    let representation = attribute_value_fragments(entity, context, value);
    out.completeness = weaker_completeness(&out.completeness, &representation.completeness);
    out.diagnostics.extend(representation.diagnostics);
    for fragment in representation.fragments {
        // Text primitives (unshaped) and glyph outlines (shaped) both transform
        // the same way every other primitive does.
        let primitive = fragment.primitive.transformed(transform);
        if let Some(band) = depth {
            match primitive_depth_span(&primitive) {
                Some((min, max)) if band.excludes(min, max) => continue,
                Some((min, max)) if !band.contains(min, max) => report_xclip(
                    out,
                    entity,
                    "representation.xclip_depth_straddle",
                    &depth_straddle_message(band),
                ),
                Some(_) => {}
                None => report_xclip(
                    out,
                    entity,
                    "representation.xclip_depth_unsupported",
                    &format!(
                        "the attribute text has no finite z extent, so the clip depth band is not \
                         applied to it and it is kept ({})",
                        primitive_depth_kind(&primitive)
                    ),
                ),
            }
        }
        let mut source = fragment.source.clone();
        source.instance = path.clone();
        let geometry_source = fragment.geometry_source;
        let precision = fragment.precision;
        let emit = |primitive: DisplayPrimitive, out: &mut DisplayRepresentation| {
            out.fragments.push(DisplayFragment {
                source: source.clone(),
                geometry_source: geometry_source.clone(),
                precision: precision.clone(),
                alpha,
                color,
                color_unresolved,
                lineweight,
                lineweight_unresolved,
                linetype: linetype.clone(),
                linetype_unresolved,
                linetype_scale,
                draw_order,
                primitive,
            });
        };
        match clip {
            None => emit(primitive, out),
            Some(region) => emit_clipped(entity, primitive, region, &emit, out),
        }
    }
}
