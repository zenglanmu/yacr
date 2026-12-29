//! Freestanding ("free") openings:
//! `OPENINGFREE <x> <y> <z> <width> <depth> <height>`.
//!
//! A freestanding opening does not hang off a selected wall, floor or roof:
//! the command carries the world-axis-aligned cut box directly. The box is
//! centred on `(x, y, z)` with `width` along world X, `depth` along world Y
//! and `height` along world Z. Every selected whole top-level exact body whose
//! exact AABB strictly overlaps the box is cut by one exact `Boolean Subtract`
//! (the same precomputed box B-rep is the right operand of each call). A body
//! whose AABB is disjoint from the box, including a body that only touches the
//! box within [`OPENING_FREE_OVERLAP_TOLERANCE`], is skipped. The command cuts
//! any exact `Body3d`; it does not require the host to carry a BIM identity
//! or belong to a particular BIM category.
//!
//! Selection contract: 1..=8 selected references, all in the command document,
//! all whole top-level entities (no block-member instance path and no
//! sub-element), each a `Body3d` carrying an exact B-rep. Duplicate references
//! to the same entity are collapsed in first-seen order, so a host is cut at
//! most once. A non-body, a body without exact geometry or a body without a
//! measurable finite extent is refused by name (`openingfree.not_body`).
//!
//! Atomicity: one command is one revision and one undo step. All validation and
//! all host reads happen before the modeler runs. Every intersecting host is
//! cut by the modeler first; if any call fails, the whole command returns the
//! error and nothing is written (no host replacement and no opening element).
//! Only after every Boolean succeeds is the candidate drawing built and
//! published. With no modeler the command refuses with the stable
//! `unsupported-runtime: solid-modeler` marker. If no selected host intersects
//! the box the command refuses `openingfree.empty` and writes nothing.
//!
//! One logical opening: even when the box cuts several hosts, the command
//! inserts exactly one `opening` BIM element. Its `Dimensions.Width/Depth/Height`
//! are the cut box dimensions and `Dimensions.Volume` is the cut box volume
//! (`width * depth * height`) — the volume of the logical opening box, not the
//! sum of the material removed from the hosts (which the command does not
//! measure). `Identity Data` records the friendly category/name, the centre
//! (`CenterX/CenterY/CenterZ`), the box dimensions again, `FreeOpening=true`
//! and `HostIds`: the decimal ids of the hosts that intersected the box, in
//! first-seen selection order, joined with commas. `HostIds` is anchoring /
//! host-reference information; there is no wall/floor/roof host relationship.
//!
//! Marker entity: the free opening itself is not a solid and the command does
//! not fabricate one. The inserted entity that carries the BIM identity is an
//! unfilled closed `AcDbPolyline` rectangle outlining the cut box's top face
//! (world Z = `z + height / 2`), the same convention as the leaf-less slab
//! opening marker. It is selectable and never fills the hole. Layer, space and
//! draw order follow the first intersecting host (`draw_order + 1`), matching
//! the hosted opening markers. The host rows themselves are replaced in place
//! with their cut exact bodies; their ids, type keys, layer/space and stored
//! BIM rows are preserved.
//!
//! Diagnostic: one `openingfree.applied` row on the inserted marker, carrying
//! the auto-name, the box dimensions and centre, the number/list of cut hosts
//! and the number of skipped non-intersecting hosts. `outcome.objects` lists
//! the replaced host ids (first-seen order) followed by the marker id.
//!
//! Everything is refused before the modeler and before any write: malformed
//! payload, a non-finite/out-of-range centre or a non-positive/too-large box
//! dimension, a bad selection, a non-body or a body without an exact B-rep,
//! no modeler, a running solid boolean, or an empty intersection. Curved or
//! tilted cutters, non-rectangular boxes, trims/fills and automatic anchoring
//! remain pending.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{BimProperty, BimValue, DbEntity, DbObject};
use cad_domain::{
    BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell, BrepSurface, EntityId, ObjectId, Point3,
    Revision, SemanticGeometry, TaskStamp,
};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    brep_bounds, execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct,
    SolidRequest,
};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Most hosts one `OPENINGFREE` may cut.
const MAX_OPENING_FREE_HOSTS: usize = 8;

/// Largest accepted absolute centre coordinate (the architecture extent bound,
/// `MAX_ELEMENT_EXTENT`).
const MAX_OPENING_FREE_COORDINATE: f64 = super::MAX_ELEMENT_EXTENT;

/// AABB overlap below or equal to this is treated as touching, not
/// intersecting, so a box that merely grazes a host face is skipped rather
/// than handed to a coincident-face Boolean.
const OPENING_FREE_OVERLAP_TOLERANCE: f64 = 1e-9;

/// One selected host read before the modeler runs.
struct FreeOpeningHost {
    id: EntityId,
    entity: DbEntity,
    brep: BrepData,
    min: Point3,
    max: Point3,
}

impl Application {
    /// `OPENINGFREE <x> <y> <z> <width> <depth> <height>`: cut a world-axis-
    /// aligned free-standing opening box out of 1..=8 selected exact bodies.
    pub(crate) fn opening_free(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (x, y, z, width, depth, height) = free_opening_input(command)?;
        let x = validate_free_coordinate("openingfree.x", "x", x)?;
        let y = validate_free_coordinate("openingfree.y", "y", y)?;
        let z = validate_free_coordinate("openingfree.z", "z", z)?;
        let width = validate_length("openingfree.width", "the opening box width", width)?;
        let depth = validate_length("openingfree.depth", "the opening box depth", depth)?;
        let height = validate_length("openingfree.height", "the opening box height", height)?;
        let cut_min = Point3 {
            x: x - width * 0.5,
            y: y - depth * 0.5,
            z: z - height * 0.5,
        };
        let cut_max = Point3 {
            x: x + width * 0.5,
            y: y + depth * 0.5,
            z: z + height * 0.5,
        };

        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let hosts = read_free_opening_hosts(&drawing, session, document_id)?;

        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "openingfree.kernel_busy: a solid boolean is running; wait for it to settle".into(),
            ));
        }

        let mut intersecting = Vec::with_capacity(hosts.len());
        let mut skipped = 0usize;
        for host in hosts {
            if boxes_overlap(host.min, host.max, cut_min, cut_max) {
                intersecting.push(host);
            } else {
                skipped += 1;
            }
        }
        if intersecting.is_empty() {
            return Err(invalid(
                "openingfree.empty",
                format!(
                    "the opening box x {}..{} y {}..{} z {}..{} intersects none of the selected \
                     hosts; nothing to cut",
                    cut_min.x, cut_max.x, cut_min.y, cut_max.y, cut_min.z, cut_max.z
                ),
            ));
        }

        // Hand-built closed box B-rep for the cutter: the same right operand
        // for every host, so the modeler contract is one Subtract per cut host.
        let cutter = axis_aligned_box_brep(cut_min, cut_max);
        let mut cut_bodies = Vec::with_capacity(intersecting.len());
        for host in &intersecting {
            let result = execute_solid(
                modeler.as_ref(),
                &SolidRequest {
                    stamp: TaskStamp::new(command.document, session.generation),
                    operation: SolidOperation::Boolean {
                        op: BooleanOp::Subtract,
                        left: &host.brep,
                        right: &cutter,
                    },
                },
                &|| false,
            )?;
            let cut_brep = match result.outcome {
                SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
                SolidOutcome::Success(SolidProduct::Mass(_)) => {
                    return Err(CadError::Invariant(
                        "openingfree.unexpected_mass: the modeler answered a subtract with mass \
                         properties"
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
            let body =
                crate::app_drawing::solids::solid_body(cut_brep, self.solid_tessellator.as_deref())?;
            cut_bodies.push(body);
        }

        // At least one host was cut: one logical free opening element.
        let name = auto_name(&drawing, "opening", "Opening");
        let volume = width * depth * height;
        let host_id_list = intersecting
            .iter()
            .map(|host| host.id.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let psets = vec![
            super::pset(
                "Dimensions",
                vec![
                    real_property("Width", width),
                    real_property("Depth", depth),
                    real_property("Height", height),
                    real_property("Volume", volume),
                ],
            ),
            super::pset(
                "Identity Data",
                vec![
                    text_property("Category", "opening"),
                    text_property("Name", &name),
                    real_property("CenterX", x),
                    real_property("CenterY", y),
                    real_property("CenterZ", z),
                    real_property("Width", width),
                    real_property("Depth", depth),
                    real_property("Height", height),
                    bool_property("FreeOpening", true),
                    text_property("HostIds", &host_id_list),
                ],
            ),
        ];
        let element = native_element("opening", &name, psets);
        let marker = free_opening_marker(cut_min, cut_max);
        let marker_type_key = crate::app_drawing::class_name(&marker).to_string();

        let mut candidate = drawing.clone();
        let transaction = crate::app_drawing::next_transaction_id();
        let anchor = &intersecting[0];
        let marker_id = candidate.allocate_entity_id();
        let marker_entity = DbEntity {
            object: DbObject {
                id: ObjectId(marker_id.0),
                type_key: marker_type_key,
                revision: Revision(0),
                source_handle: None,
            },
            id: marker_id,
            layer: anchor.entity.layer,
            space: anchor.entity.space.clone(),
            geometry: marker,
            draw_order: anchor.entity.draw_order.saturating_add(1),
        };

        let mut changes: Vec<(EntityId, Option<DbEntity>)> =
            Vec::with_capacity(intersecting.len() + 1);
        let mut after_entities: Vec<DbEntity> = Vec::with_capacity(intersecting.len());
        for (host, body) in intersecting.iter().zip(cut_bodies.into_iter()) {
            let mut after_entity = host.entity.clone();
            after_entity.geometry = SemanticGeometry::Body3d(Box::new(body));
            changes.push((host.id, Some(after_entity.clone())));
            after_entities.push(after_entity);
        }
        changes.push((marker_id, Some(marker_entity.clone())));
        let change_set = candidate.apply_entity_changes_with_bim(
            "openingfree",
            transaction,
            changes,
            &[(marker_id, Some(element.clone()))],
        )?;

        let mut patches = Vec::with_capacity(intersecting.len() + 1);
        for (host, after_entity) in intersecting.iter().zip(after_entities.iter()) {
            let stored = candidate
                .entity(host.id)
                .cloned()
                .unwrap_or_else(|| after_entity.clone());
            patches.push(drawing_patch(
                host.id,
                Some(host.entity.clone()),
                Some(stored),
            ));
        }
        patches.push(drawing_patch(marker_id, None, Some(marker_entity)));

        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "openingfree".to_string(),
                patches,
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

        let mut objects: Vec<ObjectId> = intersecting
            .iter()
            .map(|host| ObjectId(host.id.0))
            .collect();
        objects.push(ObjectId(marker_id.0));
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(marker_id.0)),
                code: "openingfree.applied".into(),
                message: format!(
                    "OPENINGFREE: cut a {width} x {depth} x {height} box at ({x}, {y}, {z}) \
                     through {} host(s) [{host_id_list}] and inserted `{name}`; skipped {skipped} \
                     non-intersecting host(s)",
                    intersecting.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// The declared input of the `OPENINGFREE` payload; another payload is refused
/// by name rather than reinterpreted.
fn free_opening_input(command: &Command) -> CadResult<(f64, f64, f64, f64, f64, f64)> {
    match &command.payload {
        CommandPayload::Architecture(ArchCommand::OpeningFree(input)) => Ok((
            input.x, input.y, input.z, input.width, input.depth, input.height,
        )),
        _ => Err(invalid(
            "openingfree.payload",
            "OPENINGFREE takes <x> <y> <z> <width> <depth> <height>",
        )),
    }
}

/// A finite centre coordinate within the architecture extent bound.
fn validate_free_coordinate(code: &str, axis: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_OPENING_FREE_COORDINATE {
        return Err(invalid(
            code,
            format!(
                "the opening box centre {axis} must be finite with |{axis}| <= \
                 {MAX_OPENING_FREE_COORDINATE}, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// Validate the selection and read every selected host's exact body before the
/// modeler runs. Duplicate entity references collapse in first-seen order.
fn read_free_opening_hosts(
    drawing: &cad_db::DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
) -> CadResult<Vec<FreeOpeningHost>> {
    let refs = session.selection.refs();
    if refs.is_empty() || refs.len() > MAX_OPENING_FREE_HOSTS {
        return Err(invalid(
            "openingfree.selection",
            format!(
                "select 1..={MAX_OPENING_FREE_HOSTS} whole exact bodies to cut; {} row(s) are \
                 selected",
                refs.len()
            ),
        ));
    }
    let mut seen = BTreeSet::new();
    let mut hosts = Vec::with_capacity(refs.len());
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "openingfree.selection",
                format!(
                    "selected entity {} belongs to document {} rather than the command document \
                     {}",
                    reference.entity.0, reference.document.0, document.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "openingfree.selection",
                format!(
                    "selected entity {} is a block-member instance or a sub-element; OPENINGFREE \
                     cuts whole top-level bodies",
                    reference.entity.0
                ),
            ));
        }
        if !seen.insert(reference.entity) {
            continue;
        }
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "openingfree.selection",
                format!("entity {} no longer exists", reference.entity.0),
            )
        })?;
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            return Err(invalid(
                "openingfree.not_body",
                format!(
                    "selected entity {} ({}) is not a 3D body; OPENINGFREE cuts exact solid \
                     bodies",
                    entity.id.0, entity.object.type_key
                ),
            ));
        };
        let brep = body.exact_brep().cloned().ok_or_else(|| {
            invalid(
                "openingfree.not_body",
                format!(
                    "selected body {} carries no exact B-rep to cut",
                    entity.id.0
                ),
            )
        })?;
        let Some((min, max)) = brep_bounds(&brep) else {
            return Err(invalid(
                "openingfree.not_body",
                format!(
                    "selected body {} has no measurable exact extent",
                    entity.id.0
                ),
            ));
        };
        if !(finite_point(min) && finite_point(max)) {
            return Err(invalid(
                "openingfree.not_body",
                format!("selected body {}'s exact extent is not finite", entity.id.0),
            ));
        }
        hosts.push(FreeOpeningHost {
            id: entity.id,
            entity,
            brep,
            min,
            max,
        });
    }
    Ok(hosts)
}

fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

/// Strict AABB overlap: an axis with overlap no larger than
/// [`OPENING_FREE_OVERLAP_TOLERANCE`] counts as touching, not intersecting.
fn boxes_overlap(a_min: Point3, a_max: Point3, b_min: Point3, b_max: Point3) -> bool {
    let overlaps = |a0: f64, a1: f64, b0: f64, b1: f64| {
        a1.min(b1) - a0.max(b0) > OPENING_FREE_OVERLAP_TOLERANCE
    };
    overlaps(a_min.x, a_max.x, b_min.x, b_max.x)
        && overlaps(a_min.y, a_max.y, b_min.y, b_max.y)
        && overlaps(a_min.z, a_max.z, b_min.z, b_max.z)
}

/// One outward-wound planar face of the axis-aligned cutter box.
fn box_plane_face(id: u32, corners: [Point3; 4], normal: Point3, u_dir: Point3) -> BrepFace {
    let edges = (0..corners.len())
        .map(|index| BrepCurve::Line {
            start: corners[index],
            end: corners[(index + 1) % corners.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin: corners[0],
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        domain: None,
        tolerance: None,
    }
}

/// A closed world-axis-aligned box B-rep spanning `[min, max]`. Each face is
/// wound outward and carries an explicit unit normal / in-plane axis, so the
/// construction is stable even for very small accepted dimensions.
fn axis_aligned_box_brep(min: Point3, max: Point3) -> BrepData {
    let corner = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    let corners = [
        corner(min.x, min.y, min.z),
        corner(max.x, min.y, min.z),
        corner(max.x, max.y, min.z),
        corner(min.x, max.y, min.z),
        corner(min.x, min.y, max.z),
        corner(max.x, min.y, max.z),
        corner(max.x, max.y, max.z),
        corner(min.x, max.y, max.z),
    ];
    // (vertex cycle, outward normal, in-plane u axis): -Z, +Z, -Y, +X, +Y, -X.
    let cycles: [([usize; 4], Point3, Point3); 6] = [
        (
            [0, 3, 2, 1],
            corner(0.0, 0.0, -1.0),
            corner(0.0, 1.0, 0.0),
        ),
        (
            [4, 5, 6, 7],
            corner(0.0, 0.0, 1.0),
            corner(1.0, 0.0, 0.0),
        ),
        (
            [0, 1, 5, 4],
            corner(0.0, -1.0, 0.0),
            corner(1.0, 0.0, 0.0),
        ),
        (
            [1, 2, 6, 5],
            corner(1.0, 0.0, 0.0),
            corner(0.0, 1.0, 0.0),
        ),
        (
            [2, 3, 7, 6],
            corner(0.0, 1.0, 0.0),
            corner(-1.0, 0.0, 0.0),
        ),
        (
            [3, 0, 4, 7],
            corner(-1.0, 0.0, 0.0),
            corner(0.0, -1.0, 0.0),
        ),
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, (cycle, normal, u_dir))| {
            box_plane_face(
                id as u32,
                [
                    corners[cycle[0]],
                    corners[cycle[1]],
                    corners[cycle[2]],
                    corners[cycle[3]],
                ],
                *normal,
                *u_dir,
            )
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

/// The closed, unfilled boundary marker of a free opening: the outline of the
/// cut box's top face (world Z = `max.z`) as an `AcDbPolyline`, never a solid.
fn free_opening_marker(min: Point3, max: Point3) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![
            Point3 {
                x: min.x,
                y: min.y,
                z: max.z,
            },
            Point3 {
                x: max.x,
                y: min.y,
                z: max.z,
            },
            Point3 {
                x: max.x,
                y: max.y,
                z: max.z,
            },
            Point3 {
                x: min.x,
                y: max.y,
                z: max.z,
            },
        ],
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    }
}

fn bool_property(name: &str, value: bool) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Bool(value),
    }
}
