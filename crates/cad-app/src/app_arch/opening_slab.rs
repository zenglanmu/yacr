//! Floor- and roof-hosted rectangular openings:
//! `OPENING FLOOR <x> <y> <width> <depth>` / `OPENING ROOF <x> <y> <width> <depth>`.
//!
//! The host is the **selected** `AcDb3dSolid` carrying a `bim` block of category
//! `floor` or `roof`. Its stored `Dimensions.Thickness`/`Dimensions.Area` and
//! exact B-rep extents are the only source for the slab's z-band and horizontal
//! footprint: a footprint whose stored area differs from its extent rectangle
//! (non-rectangular slab) or a thickness that disagrees with the body's z-span
//! is refused by name rather than cut against a guess.
//!
//! One command = one revision: the slab body is replaced (a vertical prism
//! cutter through the full thickness, with a margin, subtracted by the kernel),
//! the opening's closed horizontal boundary marker is inserted on the slab's
//! top face, and the `opening` BIM identity is attached in the same
//! transaction/undo step. `OPENING` is leaf-less: no solid body stands in for
//! the hole.
//!
//! Everything is a named refusal before any write: a non-slab host, another
//! host's payload, a non-rectangular footprint, an opening outside the slab,
//! a non-positive/non-finite size, no modeler, or a running solid boolean.

use super::opening::opening_footprint;
use super::*;

use cad_domain::{Body3d, ObjectId, Point3, SemanticGeometry};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    brep_bounds, execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct,
    SolidRequest,
};

/// Which slab a floor/roof opening is hosted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SlabOpeningHost {
    Floor,
    Roof,
}

impl SlabOpeningHost {
    fn category(self) -> &'static str {
        match self {
            SlabOpeningHost::Floor => "floor",
            SlabOpeningHost::Roof => "roof",
        }
    }

    fn label(self) -> &'static str {
        match self {
            SlabOpeningHost::Floor => "floor",
            SlabOpeningHost::Roof => "roof",
        }
    }

}

/// The declared bare-opening defaults for a slab host: 1 x 1 centred on it.
const SLAB_OPENING_DEFAULT_WIDTH: f64 = 1.0;
const SLAB_OPENING_DEFAULT_DEPTH: f64 = 1.0;
/// Extra length beyond each slab face so the cut is never a coincident-face
/// boolean.
const SLAB_CUT_MARGIN: f64 = 0.05;
/// Tolerance for the stored-pset vs exact-extent consistency checks.
const SLAB_TOLERANCE: f64 = 1e-6;

/// A slab host read from its stored BIM psets and exact B-rep extents.
struct SlabHost {
    id: EntityId,
    entity: DbEntity,
    body: Body3d,
    thickness: f64,
    /// World-space AABB of the exact body (footprint + z-band).
    min: Point3,
    max: Point3,
    /// The host slab's `Level` pset copied onto the opening.
    level: Option<BimPropertySet>,
}

impl Application {
    /// `OPENING FLOOR|ROOF <x> <y> <width> <depth>` and the bare slab-host form.
    pub(crate) fn host_slab_opening(
        &mut self,
        session: &SessionState,
        command: &Command,
        host_id: EntityId,
        host_kind: SlabOpeningHost,
        input: Option<&SlabOpeningInput>,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?;
        let host = read_slab_host(drawing, host_id, host_kind)?;
        let (center_x, center_y, width, depth) = match input {
            Some(input) => (
                input.center_x,
                input.center_y,
                input.width,
                input.depth,
            ),
            None if matches!(command.payload, CommandPayload::None) => (
                (host.min.x + host.max.x) * 0.5,
                (host.min.y + host.max.y) * 0.5,
                SLAB_OPENING_DEFAULT_WIDTH,
                SLAB_OPENING_DEFAULT_DEPTH,
            ),
            None => {
                return Err(invalid(
                    "opening.payload",
                    format!(
                        "OPENING takes <x> <y> <width> <depth> for a {} host",
                        host_kind.label()
                    ),
                ))
            }
        };
        let width = validate_length("opening.width", "the opening width", width)?;
        let depth = validate_length("opening.depth", "the opening depth", depth)?;
        let x_span = host.max.x - host.min.x;
        let y_span = host.max.y - host.min.y;
        if width >= x_span {
            return Err(invalid(
                "opening.width",
                format!(
                    "the opening width {width} does not fit the {}'s x-span {x_span}",
                    host_kind.label()
                ),
            ));
        }
        if depth >= y_span {
            return Err(invalid(
                "opening.depth",
                format!(
                    "the opening depth {depth} does not fit the {}'s y-span {y_span}",
                    host_kind.label()
                ),
            ));
        }
        let usable_x = (host.min.x + width * 0.5, host.max.x - width * 0.5);
        if !center_x.is_finite() || center_x < usable_x.0 || center_x > usable_x.1 {
            return Err(invalid(
                "opening.offset",
                format!(
                    "the opening centre x {center_x} is outside the {}'s usable {}..{}",
                    host_kind.label(),
                    usable_x.0,
                    usable_x.1
                ),
            ));
        }
        let usable_y = (host.min.y + depth * 0.5, host.max.y - depth * 0.5);
        if !center_y.is_finite() || center_y < usable_y.0 || center_y > usable_y.1 {
            return Err(invalid(
                "opening.offset",
                format!(
                    "the opening centre y {center_y} is outside the {}'s usable {}..{}",
                    host_kind.label(),
                    usable_y.0,
                    usable_y.1
                ),
            ));
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "opening.kernel_busy: a solid boolean is running; wait for it to settle".into(),
            ));
        }
        let Some(slab_brep) = host.body.exact_brep().cloned() else {
            return Err(invalid(
                "opening.host",
                format!("the selected {} has no exact B-rep to cut", host_kind.label()),
            ));
        };
        // The cutter is an axis-aligned vertical prism spanning the opening
        // footprint and the full slab thickness plus a margin on both faces.
        let z0 = host.min.z - SLAB_CUT_MARGIN;
        let cut_depth = host.thickness + 2.0 * SLAB_CUT_MARGIN;
        let centre = Point3 {
            x: center_x,
            y: center_y,
            z: z0,
        };
        let cutter_curves = opening_footprint(
            centre,
            1.0,
            0.0,
            0.0,
            1.0,
            width * 0.5,
            depth * 0.5,
        );
        let cutter = self.exact_solid(
            session,
            command,
            &cutter_curves,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            cut_depth,
            "opening",
        )?;
        let Some(cutter_brep) = cutter.exact_brep().cloned() else {
            return Err(CadError::Invariant(
                "opening.unexpected_missing_brep: the cutter came back without exact geometry"
                    .into(),
            ));
        };
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    left: &slab_brep,
                    right: &cutter_brep,
                },
            },
            &|| false,
        )?;
        let cut_brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "opening.unexpected_mass: the modeler answered a subtract with mass properties"
                        .into(),
                ))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };
        let slab_after =
            crate::app_drawing::solids::solid_body(cut_brep, self.solid_tessellator.as_deref())?;
        let marker = slab_opening_marker(center_x, center_y, width, depth, host.max.z);
        let marker_type_key = crate::app_drawing::class_name(&marker).to_string();
        let name = auto_name(drawing, "opening", "Opening");
        let mut psets = vec![
            super::pset(
                "Opening Data",
                vec![
                    real_property("Width", width),
                    real_property("Depth", depth),
                    real_property("CenterX", center_x),
                    real_property("CenterY", center_y),
                    text_property("HostId", host.id.0.to_string()),
                ],
            ),
            super::pset(
                "Identity Data",
                vec![
                    text_property("Category", "opening"),
                    text_property("Name", &name),
                    text_property("Host", format!("{}", host.id.0)),
                ],
            ),
        ];
        if let Some(level) = host.level.clone() {
            psets.push(level);
        }
        let element = native_element("opening", &name, psets);
        let mut candidate = drawing.clone();
        let transaction = crate::app_drawing::next_transaction_id();
        let mut slab_after_entity = host.entity.clone();
        slab_after_entity.geometry = SemanticGeometry::Body3d(Box::new(slab_after));
        let marker_id = candidate.allocate_entity_id();
        let marker_entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(marker_id.0),
                type_key: marker_type_key,
                revision: Revision(0),
                source_handle: None,
            },
            id: marker_id,
            layer: host.entity.layer,
            space: host.entity.space.clone(),
            geometry: marker,
            draw_order: host.entity.draw_order.saturating_add(1),
        };
        let change_set = candidate.apply_entity_changes_with_bim(
            "opening",
            transaction,
            vec![
                (host.id, Some(slab_after_entity.clone())),
                (marker_id, Some(marker_entity.clone())),
            ],
            &[(marker_id, Some(element.clone()))],
        )?;
        let stored_slab = candidate
            .entity(host.id)
            .cloned()
            .unwrap_or(slab_after_entity.clone());
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "opening".to_string(),
                patches: vec![
                    drawing_patch(host.id, Some(host.entity.clone()), Some(stored_slab)),
                    drawing_patch(marker_id, None, Some(marker_entity)),
                ],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            vec![cad_db::BimPatch {
                id: marker_id,
                before: None,
                after: Some(element),
            }],
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(host.id.0), ObjectId(marker_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(marker_id.0)),
                code: "opening.created".into(),
                message: format!(
                    "OPENING: cut a {width} x {depth} opening at ({center_x}, {center_y}) through \
                     {} {} and inserted `{name}`",
                    host_kind.label(),
                    host.id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// Read the selected slab's stored thickness/area, exact extents, and `Level`.
fn read_slab_host(
    drawing: &cad_db::DrawingDatabase,
    id: EntityId,
    host: SlabOpeningHost,
) -> CadResult<SlabHost> {
    let entity = drawing.entity(id).cloned().ok_or_else(|| {
        invalid(
            "opening.host",
            format!("entity {} no longer exists", id.0),
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "opening.host",
            "the selected entity is not a 3D body",
        ));
    };
    let element = drawing.bim_element(id).ok_or_else(|| {
        invalid(
            "opening.host",
            "the selected body carries no BIM identity; host the opening in a WALL, FLOOR or ROOF",
        )
    })?;
    if element.category.as_deref() != Some(host.category()) {
        return Err(invalid(
            "opening.host",
            format!(
                "the selected element is a {:?}, not a {}",
                element.category.as_deref().unwrap_or("non-BIM element"),
                host.label()
            ),
        ));
    }
    let number = |name: &str| {
        element.pset_real("Dimensions", name).ok_or_else(|| {
            invalid(
                "opening.host",
                format!(
                    "the {}'s stored BIM data has no Dimensions.{name}",
                    host.label()
                ),
            )
        })
    };
    let thickness = validate_length(
        "opening.host",
        "the host slab thickness",
        number("Thickness")?,
    )?;
    let area = number("Area")?;
    if !area.is_finite() || area <= 0.0 {
        return Err(invalid(
            "opening.host",
            format!(
                "the {}'s stored Dimensions.Area {area} is not positive",
                host.label()
            ),
        ));
    }
    let Some(brep) = body.exact_brep() else {
        return Err(invalid(
            "opening.host",
            format!("the selected {} has no exact B-rep to cut", host.label()),
        ));
    };
    let Some((min, max)) = brep_bounds(brep) else {
        return Err(invalid(
            "opening.host",
            format!(
                "the selected {} has no measurable exact extent",
                host.label()
            ),
        ));
    };
    if !(min.x.is_finite()
        && min.y.is_finite()
        && min.z.is_finite()
        && max.x.is_finite()
        && max.y.is_finite()
        && max.z.is_finite())
    {
        return Err(invalid(
            "opening.host",
            format!("the selected {}'s exact extent is not finite", host.label()),
        ));
    }
    let (x_span, y_span, z_span) = (max.x - min.x, max.y - min.y, max.z - min.z);
    if x_span <= SLAB_TOLERANCE || y_span <= SLAB_TOLERANCE || z_span <= SLAB_TOLERANCE {
        return Err(invalid(
            "opening.host",
            format!(
                "the selected {} has a degenerate extent ({x_span} x {y_span} x {z_span})",
                host.label()
            ),
        ));
    }
    if (z_span - thickness).abs() > SLAB_TOLERANCE * thickness.max(1.0) {
        return Err(invalid(
            "opening.host",
            format!(
                "the {}'s stored thickness {thickness} does not match its body's z-span {z_span}",
                host.label()
            ),
        ));
    }
    let extent_area = x_span * y_span;
    if (area - extent_area).abs() > SLAB_TOLERANCE * extent_area.max(1.0) {
        return Err(invalid(
            "opening.host",
            format!(
                "the {}'s footprint is not rectangular: stored area {area} differs from its extent \
                 area {extent_area}; rectangular slab hosts only",
                host.label()
            ),
        ));
    }
    let body = (**body).clone();
    Ok(SlabHost {
        id,
        entity,
        body,
        thickness,
        min,
        max,
        level: level_pset_from_element(element),
    })
}

/// The closed horizontal boundary marker of a slab opening: the outline of the
/// cut on the slab's top face (world XY plane at `top`), never a filled solid.
fn slab_opening_marker(
    center_x: f64,
    center_y: f64,
    width: f64,
    depth: f64,
    top: f64,
) -> SemanticGeometry {
    let (hw, hd) = (width * 0.5, depth * 0.5);
    SemanticGeometry::Polyline {
        points: vec![
            Point3 {
                x: center_x - hw,
                y: center_y - hd,
                z: top,
            },
            Point3 {
                x: center_x + hw,
                y: center_y - hd,
                z: top,
            },
            Point3 {
                x: center_x + hw,
                y: center_y + hd,
                z: top,
            },
            Point3 {
                x: center_x - hw,
                y: center_y + hd,
                z: top,
            },
        ],
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    }
}
