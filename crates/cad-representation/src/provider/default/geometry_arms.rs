//! Per-primitive arms of [`DefaultRepresentationProvider::build_geometry`].
//!
//! Split out of `default.rs` so the dispatcher stays readable; each body is the
//! exact original match arm.

use crate::*;
use cad_domain::Mesh;

use super::fragments::{
    chord_tessellation_params, conic_from_geometry, push_chord_fragment, push_mesh_fragment,
};

/// A `Mesh` renders as its triangles, or as the outline of a 2D SOLID under
/// `FILL OFF`.
pub(super) fn mesh_primitive(
    entity: &DbEntity,
    mesh: &Mesh,
    context: &RepresentationContext,
    source: SelectionRef,
    geometry_source: GeometrySource,
    representation: &mut DisplayRepresentation,
) {
    // `FILL OFF` draws a 2D SOLID as its outline. The type key is what tells a
    // 2D SOLID apart from every other mesh (a kernel display mesh, a dimension
    // arrowhead, a vendor proxy): only `AcDbSolid` is one of the filled areas
    // AutoCAD's `FILL` governs, and it is the only mesh this build stores with
    // a derivable area boundary. See `display_modes` for the rule and for the
    // meshes that stay filled by design.
    let outline = (!context.fill && entity.object.type_key == "AcDbSolid")
        .then(|| super::super::display_modes::solid_outline_primitive(mesh))
        .flatten();
    if let Some(primitive) = outline {
        representation.fragments.push(DisplayFragment {
            source,
            geometry_source,
            precision: Precision::Analytic,
            alpha: 1.0,
            draw_order: entity.draw_order,
            color: DEFAULT_RENDER_COLOR,
            color_unresolved: true,
            lineweight: DEFAULT_LINEWEIGHT_MM,
            lineweight_unresolved: true,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: true,
            linetype_scale: 1.0,
            primitive,
        });
    } else {
        representation.fragments.push(DisplayFragment {
            source,
            geometry_source,
            precision: Precision::Analytic,
            alpha: 1.0,
            draw_order: entity.draw_order,
            color: DEFAULT_RENDER_COLOR,
            color_unresolved: true,
            lineweight: DEFAULT_LINEWEIGHT_MM,
            lineweight_unresolved: true,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: true,
            linetype_scale: 1.0,
            primitive: DisplayPrimitive::Mesh(Arc::new(mesh.clone())),
        });
    }
    if mesh.triangles.is_empty() {
        representation.completeness = Completeness::Partial(vec!["mesh has no triangles".into()]);
    }
}

/// A `POINT` has no base-scene geometry; it is drawn by the overlay marker.
pub(super) fn point_primitive(entity: &DbEntity, representation: &mut DisplayRepresentation) {
    // The chord tessellator would degenerate a POINT to a zero-length `[p, p]`
    // segment (invisible), so it is skipped here and this records honestly that
    // the overlay marker draws it. `cad_geometry::tessellate_geometry` is
    // deliberately unchanged: its `[p, p]` output is what picking, bounds and
    // snapping consume.
    // Compose like every sibling branch (rather than assigning a fresh
    // `Partial`): harmless today because a fresh representation starts
    // `Complete`, but it keeps the arm correct if it ever composes with another
    // verdict.
    representation.completeness =
        representation
            .completeness
            .clone()
            .combine(Completeness::Partial(vec![
                "point is drawn by the overlay marker, not by base-scene geometry".into(),
            ]));
    representation.diagnostics.push(Diagnostic {
        object: Some(ObjectId(entity.id.0)),
        code: "representation.point_overlay".into(),
        message: "POINT has no base-scene geometry; it is drawn by the overlay marker".into(),
    });
}

/// A `Mask` renders as a colourless wipeout polygon (ADR 0022).
#[allow(clippy::too_many_arguments)]
pub(super) fn mask_primitive(
    entity: &DbEntity,
    geometry: &SemanticGeometry,
    context: &RepresentationContext,
    boundary: &[Point3],
    inverted: bool,
    source: SelectionRef,
    geometry_source: GeometrySource,
    representation: &mut DisplayRepresentation,
) {
    // The renderer fills a mask with its own clear colour in a final
    // `depth_compare: Always` pass, so it really hides what is beneath. Both
    // clip modes are rendered: a non-`inverted` mask fills the boundary, an
    // `inverted` one (DXF clip mode Inside) fills the complement, which the
    // renderer expresses by adding a viewport-covering ring to the same
    // even-odd fill (no stencil).
    if boundary.len() < 3 {
        // A boundary with fewer than three vertices has no area, so there is
        // nothing to fill: keep the polyline and say why.
        representation.completeness = representation
            .completeness
            .clone()
            .combine(Completeness::Partial(vec![MASK_BOUNDARY_DEGENERATE.into()]));
        representation.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "representation.mask_degenerate".into(),
            message: MASK_BOUNDARY_DEGENERATE.into(),
        });
        push_chord_fragment(
            entity,
            geometry,
            context,
            source,
            geometry_source,
            representation,
        );
    } else {
        representation.fragments.push(DisplayFragment {
            source,
            geometry_source,
            precision: Precision::Analytic,
            alpha: 1.0,
            draw_order: entity.draw_order,
            color: DEFAULT_RENDER_COLOR,
            color_unresolved: true,
            lineweight: DEFAULT_LINEWEIGHT_MM,
            lineweight_unresolved: true,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: true,
            linetype_scale: 1.0,
            primitive: DisplayPrimitive::Mask {
                boundary: Arc::from(boundary.to_vec().into_boxed_slice()),
                inverted,
                frame: context.wipeout_frames,
            },
        });
    }
}

/// A polyline with a real uniform width renders as a filled stroke band.
pub(super) fn wide_polyline(
    entity: &DbEntity,
    geometry: &SemanticGeometry,
    context: &RepresentationContext,
    width: f64,
    source: SelectionRef,
    geometry_source: GeometrySource,
    representation: &mut DisplayRepresentation,
) {
    // Width `0.0` keeps the byte-identical centreline `Lines` path; a
    // degenerate band falls back to it too, so a wide polyline can never
    // disappear. `FILL OFF` (and only then) draws the band's outline: the same
    // offsets the filled band is built from, joined into one closed loop. A
    // hundred-percent shared rule, so the outline can never disagree with the
    // fill about where the stroke is.
    if !context.fill {
        if let Some(points) = super::super::display_modes::wide_polyline_outline(
            geometry,
            chord_tessellation_params(context),
            width,
        ) {
            representation.fragments.push(DisplayFragment {
                source,
                geometry_source,
                precision: Precision::Analytic,
                alpha: 1.0,
                draw_order: entity.draw_order,
                color: DEFAULT_RENDER_COLOR,
                color_unresolved: true,
                lineweight: DEFAULT_LINEWEIGHT_MM,
                lineweight_unresolved: true,
                linetype: LinetypePattern::continuous(),
                linetype_unresolved: true,
                linetype_scale: 1.0,
                primitive: DisplayPrimitive::Lines(points.into_boxed_slice().into()),
            });
            return;
        }
    }
    match super::super::stroke::wide_polyline_mesh(
        geometry,
        chord_tessellation_params(context),
        width,
    ) {
        Some(mesh) => push_mesh_fragment(entity, mesh, source, geometry_source, representation),
        None => {
            representation.completeness = weaker_completeness(
                &representation.completeness,
                &Completeness::Partial(vec![
                    "polyline width stroke is degenerate; drawn as its centreline".into(),
                ]),
            );
            representation.diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: "representation.polyline_stroke_degenerate".into(),
                message: "the wide polyline centreline has fewer than two distinct \
                          finite vertices; the centreline is kept"
                    .into(),
            });
            push_chord_fragment(
                entity,
                geometry,
                context,
                source,
                geometry_source,
                representation,
            );
        }
    }
}

/// A circle/arc/ellipse renders as an analytic conic, or the chord fallback
/// when the conic cannot be built.
pub(super) fn conic_primitive(
    entity: &DbEntity,
    geometry: &SemanticGeometry,
    context: &RepresentationContext,
    source: SelectionRef,
    geometry_source: GeometrySource,
    representation: &mut DisplayRepresentation,
) {
    match conic_from_geometry(geometry) {
        Some(conic) => {
            representation.fragments.push(DisplayFragment {
                source,
                geometry_source,
                precision: Precision::Analytic,
                alpha: 1.0,
                draw_order: entity.draw_order,
                color: DEFAULT_RENDER_COLOR,
                color_unresolved: true,
                lineweight: DEFAULT_LINEWEIGHT_MM,
                lineweight_unresolved: true,
                linetype: LinetypePattern::continuous(),
                linetype_unresolved: true,
                linetype_scale: 1.0,
                primitive: DisplayPrimitive::Conic(Arc::new(conic)),
            });
        }
        None => {
            // Degenerate or non-finite axes: keep the legacy chord path so the
            // draw is unchanged. A non-finite source is reported rather than
            // silently tessellated to NaN.
            if !cad_geometry::geometry_is_finite(geometry) {
                representation.completeness =
                    representation
                        .completeness
                        .clone()
                        .combine(Completeness::Partial(vec![
                            "conic has non-finite axes; drawn as chords".into(),
                        ]));
                representation.diagnostics.push(Diagnostic {
                    object: Some(ObjectId(entity.id.0)),
                    code: "representation.conic_degenerate".into(),
                    message: "conic has non-finite axes; falling back to the chord tessellation"
                        .into(),
                });
            }
            push_chord_fragment(
                entity,
                geometry,
                context,
                source,
                geometry_source,
                representation,
            );
        }
    }
}
