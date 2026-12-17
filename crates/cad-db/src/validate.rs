//! Focused validation for drawing writes.
//!
//! The import builder is deliberately permissive: it records whatever the file
//! holds and reports completeness. The **write** path is different — a new or
//! edited entity must be safe to store, render and measure, so it is validated
//! before any state changes ([`crate::DrawingDatabase::apply_drawing_changes`]).
//!
//! There was no reusable geometry validator in `cad-domain` or `cad-db`, so this
//! module adds one. It is intentionally conservative: it rejects non-finite
//! coordinates and obvious degenerate cases (zero radius, collapsed axes, empty
//! polylines, malformed meshes, singular insert transforms) rather than storing
//! geometry that cannot be drawn. It does not attempt to be a full geometric
//! kernel check.
//!
//! Thresholds are fixed and documented rather than configurable: they are
//! existence checks (`> 0`, not "close to zero"), so a tolerance parameter would
//! only make the contract harder to reason about. `TolerancePolicy` is the
//! policy knob for *computation* (snapping, intersection, join); it is not the
//! right instrument for deciding whether a value is representable.

use cad_domain::*;

use crate::drawing::EntityGeometryCheck;
use crate::entity::DbEntity;
use crate::mesh_validation::{validate_mesh, validate_texture_references};

mod attribute;
mod geometry;
pub use attribute::*;

/// Smallest length/radius a stored curve may have. Chosen well above f64 noise
/// and below any real drawing unit, so legitimate tiny geometry survives while a
/// nominal zero is rejected.
pub const MIN_GEOMETRY_EXTENT: f64 = 1e-12;

/// Stable reason code: a spline's **non-empty** knot vector has a length other
/// than `control_points.len() + degree + 1`, so control points cannot be indexed
/// into the knot vector. An empty knot vector is the sanctioned "clamped uniform"
/// shorthand and is exempt (see [`validate_geometry`]).
pub const REASON_SPLINE_KNOT_COUNT: &str = "spline.knot_count";

/// Stable reason code: a spline's weight vector is non-empty but its length is
/// not `control_points.len()`. An empty weight vector is the sanctioned
/// "all ones" shorthand and is exempt (see [`validate_geometry`]).
pub const REASON_SPLINE_WEIGHT_COUNT: &str = "spline.weight_count";

/// Stable reason code: a spline's knot vector decreases somewhere, so the
/// parameter domain is not a subdivision of one interval.
pub const REASON_SPLINE_KNOT_ORDER: &str = "spline.knot_order";

/// Stable reason code: a text width factor is not finite and strictly positive.
/// Layout multiplies glyph advances by the stored factor, so zero, negative and
/// non-finite values cannot mean "normal" and must not be stored silently.
pub const REASON_TEXT_WIDTH_FACTOR: &str = "text.width_factor";

/// Stable reason code: a text line-spacing factor is not finite and strictly
/// positive. Layout advances each baseline by `factor × single line height`, so
/// zero, negative and non-finite values would overlap or invert the lines and
/// must not be stored silently.
pub const REASON_TEXT_LINE_SPACING: &str = "text.line_spacing_factor";

/// Stable reason code: a polyline width is negative or non-finite.
///
/// The polyline width is a **uniform stroke width** centred on the vertices
/// (`0.0` = hairline/default draw). It is a physical distance: a negative or
/// non-finite value can never be drawn, and the representation layer's
/// +/-`width / 2` offset would produce an inverted or NaN band. The field is
/// therefore refused here, never clamped, so a stored value is always finite
/// and `>= 0`.
pub const REASON_POLYLINE_WIDTH: &str = "polyline.width";

/// Stable reason code: a [`BodyKind::Solid`] body does not carry exact geometry
/// ([`BodyExact::Exact`]).
///
/// A solid claims a closed volumetric B-Rep, so a display mesh alone is not the
/// same claim: without the exact B-rep the body cannot be measured, picked
/// exactly or edited. The refusal names the code rather than storing a solid
/// whose only surviving evidence is a cache.
pub const REASON_BODY_SOLID_WITHOUT_EXACT: &str = "body.solid_without_exact";

/// Stable reason code: a [`BodyKind::Solid`] body carries an exact B-rep with no
/// faces (`BrepData::face_count() == 0`).
///
/// `Exact` without any face is an empty shell masquerading as a solid; it cannot
/// bound a volume and would tessellate to nothing, so it is refused.
pub const REASON_BODY_SOLID_WITH_EMPTY_BREP: &str = "body.solid_with_empty_brep";

/// Stable reason code: a [`BodyDisplay::edges`] polyline is malformed.
///
/// Every polyline must have at least two points and every point must be finite;
/// a shorter or non-finite one cannot be drawn and must not be stored silently.
pub const REASON_BODY_EDGE_POLYLINE: &str = "body.edge_polyline";

/// Stable reason code: a [`BodyDisplay::tolerance`] is not finite and strictly
/// positive.
///
/// The tolerance is the linear deflection the mesh was built at, so zero,
/// negative and non-finite values cannot describe a real tessellation.
pub const REASON_BODY_TOLERANCE: &str = "body.tolerance";

/// Stable reason code: a [`BodyKind::Wire`] body has neither display edges nor
/// exact geometry, so it draws nothing at all.
pub const REASON_BODY_WIRE_WITHOUT_GEOMETRY: &str = "body.wire_without_geometry";

/// Stable reason code: an exact B-rep's own modelling tolerance (body or face)
/// is present but not a usable length. `None` means "the source stated none" and
/// is legal; `Some(0.0)`, a negative value or a non-finite one is not a length
/// and would make the kernel's geometry checks meaningless.
pub const REASON_BODY_BREP_TOLERANCE: &str = "body.brep_tolerance";

/// Stable reason code: a point cloud's `transform` is not a finite affine
/// invertible matrix.
pub const REASON_POINTCLOUD_TRANSFORM: &str = "pointcloud.geometry.transform";

/// Stable reason code: a point cloud's local bounds are non-finite or inverted.
pub const REASON_POINTCLOUD_BOUNDS: &str = "pointcloud.geometry.bounds";

/// Stable reason code: a point cloud's resource key is not a canonical
/// `pointcloud` bundled-resource key.
pub const REASON_POINTCLOUD_RESOURCE: &str = "pointcloud.geometry.resource";

/// Stable reason code: a point cloud's `point_count` is zero.
pub const REASON_POINTCLOUD_POINT_COUNT: &str = "pointcloud.geometry.point_count";

/// Validate a [`SemanticGeometry`] before it is written.
///
/// Rejects non-finite coordinates and degenerate/unsupported-for-write cases:
/// a zero-length line, a polyline with fewer than two points or a negative /
/// non-finite uniform width ([`REASON_POLYLINE_WIDTH`]), a non-positive
/// circle/arc radius, a collapsed ellipse axis, a spline with too few control
/// points or an inconsistent knot/weight definition, a mesh with out-of-range or
/// repeated triangle indices or a `face_sources` list that is not parallel to the
/// triangles, a text run with a non-positive height, and a singular insert
/// transform.
///
/// `Opaque` payloads and `Compound` are accepted recursively: an opaque entity
/// has no numeric content this build can judge, and rejecting it would block a
/// legitimate style edit of an imported proxy.
///
/// The spline arm additionally enforces the structural relations of a NURBS
/// definition (see [`REASON_SPLINE_KNOT_COUNT`], [`REASON_SPLINE_WEIGHT_COUNT`])
/// and knot non-decreasing order ([`REASON_SPLINE_KNOT_ORDER`]). Both length
/// relations apply to a **non-empty** vector only: `knots: []` is the sanctioned
/// "clamped uniform" shorthand produced by the MULTILEADER leader-path
/// constructors and expanded by `cad-geometry`'s tessellator, and `weights: []` is
/// the sanctioned "all ones" shorthand expanded by `cad-geometry::NurbsCurve::new`.
/// `cad-app`'s grip model (`cad-app/src/grips/mod.rs`, `spline_is_consistent`)
/// already answers "no control-point grips" for a definition it cannot index into
/// rather than guessing a repair; this validation makes that inconsistent state
/// unrepresentable through the database. The grip-side check stays as defence in
/// depth: it also guards geometry that never went through a validated write
/// (import build, derived display) and it refuses per drag instead of per write.
pub fn validate_geometry(geometry: &SemanticGeometry) -> CadResult<()> {
    match geometry {
        SemanticGeometry::Line { start, end } => geometry::validate_line(start, end),
        SemanticGeometry::Polyline {
            points,
            bulges,
            width,
            ..
        } => geometry::validate_polyline(points, bulges, *width),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => geometry::validate_circle(center, normal, *radius),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => geometry::validate_arc(center, normal, *radius, *start, *sweep),
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => geometry::validate_ellipse(center, normal, major_axis, *ratio, *start, *sweep),
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            // `closed` is metadata about how the curve joins up (group 70 bit 1)
            // and constrains no structural NURBS relation: a closed spline keeps
            // the stored control polygon exactly as written.
            closed: _,
        } => geometry::validate_spline(*degree, knots, control_points, weights),
        SemanticGeometry::Point(p) => geometry::validate_point(p),
        SemanticGeometry::Mesh(mesh) => validate_mesh(mesh),
        SemanticGeometry::Body3d(body) => validate_body(body),
        SemanticGeometry::Insert {
            transform,
            attributes,
            ..
        } => geometry::validate_insert(transform, attributes),
        SemanticGeometry::Text {
            position,
            height,
            rotation,
            wrap_width,
            width_factor,
            line_spacing,
            ..
        } => geometry::validate_text(
            position,
            *height,
            *rotation,
            *wrap_width,
            *width_factor,
            line_spacing,
        ),
        SemanticGeometry::Shape {
            position,
            size,
            rotation,
            ..
        } => geometry::validate_shape(position, *size, *rotation),
        SemanticGeometry::Opaque { .. } => {
            // Opaque geometry has no numeric content to judge; a style-only edit
            // of an imported proxy must remain possible.
            Ok(())
        }
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels,
            adjust,
            ..
        } => geometry::validate_image(origin, u, v, *pixels, adjust),
        SemanticGeometry::Mask { boundary, .. } => geometry::validate_mask(boundary),
        SemanticGeometry::Compound(children) => geometry::validate_compound(children),
        SemanticGeometry::Dimension(dimension) => geometry::validate_dimension(dimension),
        SemanticGeometry::MultiLeader(multileader) => geometry::validate_multileader(multileader),
        SemanticGeometry::Table(table) => geometry::validate_table(table),
        SemanticGeometry::AttributeDefinition(definition) => {
            validate_attribute_text(&definition.text, &definition.tag)
        }
        SemanticGeometry::Hatch(hatch) => geometry::validate_hatch(hatch),
        SemanticGeometry::PointCloud {
            resource,
            transform,
            bounds_min,
            bounds_max,
            point_count,
            // The visibility flag is plain display state; both values are valid.
            visible: _,
        } => {
            geometry::validate_pointcloud(resource, transform, bounds_min, bounds_max, *point_count)
        }
    }
}

/// Validate a [`Body3d`] before it is written.
///
/// A body is a derived display on top of (optional) exact geometry, so the rules
/// keep the two consistent instead of judging the cache alone:
///
/// - the display mesh is validated exactly like a standalone mesh
///   ([`validate_mesh`]);
/// - every display edge polyline has at least two finite points
///   ([`REASON_BODY_EDGE_POLYLINE`]);
/// - a stored `tolerance` is finite and strictly positive
///   ([`REASON_BODY_TOLERANCE`]);
/// - an exact B-rep's own `tolerance` and every face `tolerance`, when stated, is
///   finite and strictly positive ([`REASON_BODY_BREP_TOLERANCE`]); `None` (the
///   source stated none) is legal and is never filled in;
/// - a [`BodyKind::Solid`] requires [`BodyExact::Exact`] and a non-empty B-rep
///   ([`REASON_BODY_SOLID_WITHOUT_EXACT`], [`REASON_BODY_SOLID_WITH_EMPTY_BREP`]);
/// - a [`BodyKind::Wire`] may have an empty mesh, but must still have display
///   edges or exact geometry ([`REASON_BODY_WIRE_WITHOUT_GEOMETRY`]).
///
/// `Sheet` and `Unknown` bodies are accepted with either exact or unavailable
/// geometry: a surface may legitimately be display-only, and `Unknown` is the
/// honest class for a body whose exact shape is missing.
pub fn validate_body(body: &Body3d) -> CadResult<()> {
    let finite = |p: Point3| p.x.is_finite() && p.y.is_finite() && p.z.is_finite();
    validate_mesh(&body.display.mesh)?;
    for (index, polyline) in body.display.edges.iter().enumerate() {
        if polyline.len() < 2 {
            return Err(degenerate_reason(
                REASON_BODY_EDGE_POLYLINE,
                &format!(
                    "edge polyline {index} has {} point(s); at least two are required",
                    polyline.len()
                ),
            ));
        }
        if !polyline.iter().all(|p| finite(*p)) {
            return Err(degenerate_reason(
                REASON_BODY_EDGE_POLYLINE,
                &format!("edge polyline {index} has a non-finite point"),
            ));
        }
    }
    if let Some(tolerance) = body.display.tolerance {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(degenerate_reason(
                REASON_BODY_TOLERANCE,
                &format!("body display tolerance must be positive and finite, got {tolerance}"),
            ));
        }
    }
    if let BodyExact::Exact(brep) = &body.exact {
        // A B-rep tolerance is a **length** the producer stated, so `None`
        // (unspecified) is legal and a stated one must be a usable length. This
        // mirrors the display-tolerance rule above; it never fills `None` in.
        if let Some(tolerance) = brep.tolerance {
            if !tolerance.is_finite() || tolerance <= 0.0 {
                return Err(degenerate_reason(
                    REASON_BODY_BREP_TOLERANCE,
                    &format!("exact B-rep tolerance must be positive and finite, got {tolerance}"),
                ));
            }
        }
        for (index, face) in brep
            .shells
            .iter()
            .flat_map(|shell| &shell.faces)
            .enumerate()
        {
            if let Some(tolerance) = face.tolerance {
                if !tolerance.is_finite() || tolerance <= 0.0 {
                    return Err(degenerate_reason(
                        REASON_BODY_BREP_TOLERANCE,
                        &format!(
                            "exact B-rep face tolerance {index} must be positive and finite, got \
                             {tolerance}"
                        ),
                    ));
                }
            }
        }
    }
    match body.kind {
        BodyKind::Solid => match &body.exact {
            BodyExact::Exact(brep) if !brep.is_empty() => {}
            BodyExact::Exact(_) => {
                return Err(degenerate_reason(
                    REASON_BODY_SOLID_WITH_EMPTY_BREP,
                    "a solid requires an exact B-rep with at least one face",
                ));
            }
            BodyExact::Unavailable { .. } => {
                return Err(degenerate_reason(
                    REASON_BODY_SOLID_WITHOUT_EXACT,
                    "a solid requires an exact B-rep; the display mesh alone is not enough",
                ));
            }
        },
        BodyKind::Wire => {
            let has_edges = body
                .display
                .edges
                .iter()
                .any(|polyline| polyline.len() >= 2);
            let has_exact = body.exact_brep().is_some_and(|brep| !brep.is_empty());
            if !has_edges && !has_exact {
                return Err(degenerate_reason(
                    REASON_BODY_WIRE_WITHOUT_GEOMETRY,
                    "a wire body needs display edges or exact geometry",
                ));
            }
        }
        // A sheet may be display-only, and `Unknown` is the honest class for a
        // body whose exact shape is missing; neither adds a rule here.
        BodyKind::Sheet | BodyKind::Unknown => {}
    }
    Ok(())
}

/// Validate a whole entity before it is written.
///
/// Beyond [`validate_geometry`] this enforces the database invariants:
/// - the change key (`id`) and the entity's own `id` agree, and
///   `object.id.0 == id.0` — the documented identity relationship is that an
///   entity's `ObjectId` and `EntityId` share the same numeric value (the
///   importer allocates both from the same counter);
/// - the entity's layer exists;
/// - the entity's space is a real space: `Model`, an existing `Paper` layout, or
///   an existing `Block` definition;
/// - an `INSERT` names an existing `Block` definition (a dangling block
///   reference could never be expanded).
///
/// This is the plain, standalone check: an **empty** staged block/layer set. The
/// combined atomic block+entity and layer+entity write paths use
/// [`validate_entity_in`] so a block or layer created/updated by the *same*
/// batch is a valid target.
pub fn validate_entity(
    db: &crate::DrawingDatabase,
    id: EntityId,
    entity: &DbEntity,
) -> CadResult<()> {
    validate_entity_in(
        db,
        id,
        entity,
        &std::collections::BTreeSet::new(),
        &std::collections::BTreeSet::new(),
        &std::collections::BTreeSet::new(),
        EntityGeometryCheck::NewWrite,
    )
}

/// [`validate_entity`] with the block, layer and layout ids a combined batch
/// stages.
///
/// `staged_blocks` are the definitions the *same* transaction creates/updates:
/// they do not exist in `db` yet, so both `SpaceId::Block(id)` and
/// `SemanticGeometry::Insert { block: id , attributes: Vec::new()}` must accept them for the batch to be
/// expressible in one revision. `staged_layers` is the same widening for the
/// entity's `layer` reference, and `staged_layouts` for `SpaceId::Paper(id)`: an
/// undo record that restores a layer/layout and the entities that sit in it
/// lands both in one revision, so the entity batch must accept a row that only
/// exists after the batch. Every other reference still has to resolve against
/// the stored table, so the staged sets widen the check by exactly the batch,
/// never by a guess.
///
/// `geometry_check` selects the geometry rule ([`EntityGeometryCheck`]); nothing
/// else about the check depends on it.
pub(crate) fn validate_entity_in(
    db: &crate::DrawingDatabase,
    id: EntityId,
    entity: &DbEntity,
    staged_blocks: &std::collections::BTreeSet<BlockId>,
    staged_layers: &std::collections::BTreeSet<LayerId>,
    staged_layouts: &std::collections::BTreeSet<LayoutId>,
    geometry_check: EntityGeometryCheck,
) -> CadResult<()> {
    if entity.id != id {
        return Err(CadError::Invariant(format!(
            "change key {id:?} does not match entity id {:?}",
            entity.id
        )));
    }
    if entity.object.id.0 != id.0 {
        return Err(CadError::Invariant(format!(
            "entity {id:?} has object id {:?}; the object and entity id must share the same value",
            entity.object.id
        )));
    }
    // The only mode-dependent step: a history replay reinstalls a row the
    // database already held, whose geometry the importer may have stored without
    // this validator's approval.
    if geometry_check == EntityGeometryCheck::NewWrite {
        validate_geometry(&entity.geometry)?;
        // Referential half of the mesh texture rule (ADR-0038 D3): the image a
        // mesh names must be part of this document.
        validate_texture_references(db, &entity.geometry)?;
        // ADR-0055: an `ATTDEF` resolves its text style through the STYLE table.
        // The rule runs on the write path only; a stored row replayed from
        // history is restored verbatim (an imported definition may name a style
        // the source never resolved), exactly like the geometry rule above.
        if let SemanticGeometry::AttributeDefinition(definition) = &entity.geometry {
            if !db.styles.contains_key(&definition.text.style) {
                return Err(CadError::Invariant(format!(
                    "entity {id:?} attribute definition references missing style {:?}",
                    definition.text.style
                )));
            }
        }
    }
    if !db.layers.contains_key(&entity.layer) && !staged_layers.contains(&entity.layer) {
        return Err(CadError::Invariant(format!(
            "entity {id:?} references missing layer {:?}",
            entity.layer
        )));
    }
    match &entity.space {
        SpaceId::Model => {}
        SpaceId::Paper(layout) => {
            if !db.layouts.contains_key(layout) && !staged_layouts.contains(layout) {
                return Err(CadError::Invariant(format!(
                    "entity {id:?} references missing layout {layout:?}"
                )));
            }
        }
        SpaceId::Block(block) => {
            if !db.blocks.contains_key(block) && !staged_blocks.contains(block) {
                return Err(CadError::Invariant(format!(
                    "entity {id:?} references missing block {block:?}"
                )));
            }
        }
    }
    if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
        if !db.blocks.contains_key(block) && !staged_blocks.contains(block) {
            return Err(CadError::Invariant(format!(
                "entity {id:?} references missing block {block:?}"
            )));
        }
    }
    Ok(())
}

pub(crate) fn degenerate(message: &str) -> CadError {
    CadError::Invariant(format!("invalid entity geometry: {message}"))
}

/// A degenerate-geometry refusal that carries a stable reason code.
///
/// The shape is `<category>: <code>: <detail>`, the same "code then colon then
/// message" form the layer refusal codes use (`layer.name_empty`,
/// `layer.duplicate_name`): the code is the machine-stable part, the detail names
/// the actual values so a caller can explain the refusal without guessing.
pub(crate) fn degenerate_reason(code: &str, detail: &str) -> CadError {
    CadError::Invariant(format!("invalid entity geometry: {code}: {detail}"))
}
