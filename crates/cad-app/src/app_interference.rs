//! `INTERFERENCECHECK`: bounded, read-only interference evaluation of between
//! two and eight selected whole bodies or meshes, checked pairwise. An empty
//! selection is not an arity refusal: it auto-collects every top-level
//! `Body3d`/`Mesh` row in the current document's model space (ascending entity
//! id order) and applies the same 2..=8 limit. The optional `IGNOREHIDDEN`
//! keyword (payload `ignore_hidden: true`) drops rows whose layer is not
//! visible in the drawing's layer table or that the session `hidden_entities`
//! set names, before the 2..=8 limit is applied. Bare `INTERFERENCECHECK`
//! (payload `None` or `ignore_hidden: false`) keeps the original unfiltered
//! collection, selection order and error precedence exactly.
//!
//! One `interference.bounds` diagnostic is emitted per selected row first, then
//! every pair is screened in selection order. Axis-aligned display boxes are the
//! first filter: disjoint boxes **prove** the pair cannot interfere, so the
//! kernel is never called for it. Overlapping boxes are then routed:
//!
//! * when both operands are exact closed `Body3d` solids and the carrier
//!   injected a [`cad_kernel_adapter::SolidModeler`], the modeler computes the
//!   real `Boolean { op: Intersect }` and its `MassProperties`. The report
//!   (`interference.volume`) carries the intersection volume, surface area and
//!   centroid at the kernel's **requested** relative accuracy — an estimate,
//!   never a proved bound. At most four overlapping pairs per command take
//!   this exact path; any further eligible overlapping pair is reported as
//!   `interference.candidate` with `interference.pair_budget`;
//! * an empty kernel intersection or a zero-volume result is reported as
//!   `interference.none` (contact or no penetration), never as a 0-volume
//!   candidate;
//! * a mesh, a body without an exact closed B-rep, a carrier without a modeler,
//!   a busy background boolean, or a kernel refusal/failure keeps the
//!   `interference.candidate` diagnostic with a named reason; no volume is
//!   fabricated. These non-exact outcomes never consume the exact-pair budget.
//!
//! # Synchronous carve-out (iron rule 10)
//!
//! Like `MASSPROP` of exact bodies, this is one bounded read: the modeler is
//! called synchronously on the command thread with an always-`false`
//! cancellation probe. While a background solid boolean owns the kernel mutex
//! the command refuses by name (`interference.kernel_busy`) instead of blocking
//! behind it. There is no batch progress and no mid-kernel cancellation; at most
//! four two-body intersections (one boolean plus one mass-properties
//! integration each) are the declared budget. The command is read-only: it
//! never writes the drawing, creates no temporary entity and adds no undo entry.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_domain::{BodyExact, BodyKind, BrepData, TaskStamp};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, MassAccuracy, SolidMassProperties, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest,
};

/// Intersection volumes at or below this value count as zero (contact or a
/// degenerate overlap), in drawing units³.
const VOLUME_TOLERANCE: f64 = 1e-9;

/// The density requested for the intersection mass properties: drawing units are
/// unitless, and volume/area/centroid are geometric anyway.
const INTERSECTION_DENSITY: f64 = 1.0;

/// Maximum number of whole bodies/meshes one selection may carry.
const INTERFERENCE_MAX_ENTITIES: usize = 8;

/// Maximum number of overlapping pairs that take the exact boolean path in one
/// command; further eligible overlapping pairs report `interference.pair_budget`.
const INTERFERENCE_MAX_EXACT_PAIRS: usize = 4;

/// Stable kernel code for an empty boolean result (both `Ok(None)` and an empty
/// upstream error map here).
const KERNEL_EMPTY_RESULT: &str = "solid.empty_result";

/// Named reasons embedded in an `interference.candidate` message.
const REASON_MESH: &str = "interference.mesh_not_supported";
const REASON_NOT_CLOSED: &str = "interference.not_closed_solid";
const REASON_NO_EXACT: &str = "interference.no_exact_brep";
const REASON_NO_MODELER: &str = "interference.no_modeler";
const REASON_KERNEL_BUSY: &str = "interference.kernel_busy";
const REASON_KERNEL_REFUSED: &str = "interference.kernel_refused";
const REASON_KERNEL_FAILED: &str = "interference.kernel_failed";
const REASON_KERNEL_UNEXPECTED: &str = "interference.kernel_unexpected_product";
const REASON_MASS_REFUSED: &str = "interference.mass_refused";
const REASON_MASS_FAILED: &str = "interference.mass_failed";
const REASON_MASS_UNEXPECTED: &str = "interference.mass_unexpected_product";
const REASON_MASS_INVALID: &str = "interference.mass_invalid";
const REASON_PAIR_BUDGET: &str = "interference.pair_budget";

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The AABB of one point stream; `None` for an empty or non-finite stream.
fn bounds<'a>(points: impl Iterator<Item = &'a Point3>) -> Option<(Point3, Point3)> {
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };
    let mut any = false;
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return None;
        }
        any = true;
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    any.then_some((min, max))
}

/// The world AABB of one selectable body or mesh row.
fn entity_bounds(entity: &DbEntity) -> Option<(Point3, Point3)> {
    match &entity.geometry {
        // The display cache is already in world space (the same cache the
        // renderer and section views use), so no placement is re-applied here.
        SemanticGeometry::Body3d(body) => bounds(
            body.display
                .mesh
                .vertices
                .iter()
                .chain(body.display.edges.iter().flatten()),
        ),
        SemanticGeometry::Mesh(mesh) => bounds(mesh.vertices.iter()),
        _ => None,
    }
}

/// The exact closed B-rep of one operand, or a named reason plus detail when the
/// operand is not an exact closed solid (mesh, inexact body, non-solid body).
fn exact_solid(entity: &DbEntity) -> Result<&BrepData, (&'static str, String)> {
    match &entity.geometry {
        SemanticGeometry::Body3d(body) => match &body.kind {
            BodyKind::Solid => match &body.exact {
                BodyExact::Exact(brep) if !brep.is_empty() => Ok(brep.as_ref()),
                BodyExact::Exact(_) => {
                    Err((REASON_NO_EXACT, "the body's exact B-rep is empty".into()))
                }
                BodyExact::Unavailable { reason } => Err((
                    REASON_NO_EXACT,
                    format!("the body has no exact B-rep ({reason})"),
                )),
            },
            other => Err((
                REASON_NOT_CLOSED,
                format!("the body is {other:?}, not a closed solid"),
            )),
        },
        SemanticGeometry::Mesh(_) => Err((
            REASON_MESH,
            "the operand is a display mesh, not an exact B-rep solid; mesh interference is not \
             computed"
                .into(),
        )),
        _ => Err((
            REASON_NOT_CLOSED,
            "the operand is not a body or mesh".into(),
        )),
    }
}

/// The first kernel diagnostic as one readable detail, or a named absence.
fn kernel_detail(diagnostics: &[Diagnostic]) -> String {
    match diagnostics.first() {
        Some(diagnostic) => format!("{}: {}", diagnostic.code, diagnostic.message),
        None => "the kernel produced no diagnostics".into(),
    }
}

/// One `interference.candidate` row: AABB overlap plus the named reason the exact
/// volume is unavailable. No penetration volume is ever claimed here.
fn candidate(
    id_a: u128,
    id_b: u128,
    overlap_min: Point3,
    overlap_max: Point3,
    reason_code: &str,
    detail: &str,
) -> Diagnostic {
    Diagnostic {
        object: None,
        code: "interference.candidate".into(),
        message: format!(
            "INTERFERENCECHECK: entities {} and {} have overlapping AABBs \
             min=({:.6}, {:.6}, {:.6}) max=({:.6}, {:.6}, {:.6}); exact boolean interference \
             was not computed (reason: {} — {}); this is a candidate only, no penetration \
             volume is reported and no temporary entity is created",
            id_a,
            id_b,
            overlap_min.x,
            overlap_min.y,
            overlap_min.z,
            overlap_max.x,
            overlap_max.y,
            overlap_max.z,
            reason_code,
            detail
        ),
    }
}

/// The read-only result for the selected rows. `objects` is the selected entity
/// ids (unchanged from the original screening), never a temporary entity.
fn selected_outcome(
    rows: &[(EntityId, Point3, Point3)],
    diagnostics: Vec<Diagnostic>,
) -> CommandOutcome {
    CommandOutcome {
        objects: rows.iter().map(|(id, _, _)| ObjectId(id.0)).collect(),
        changes: None,
        diagnostics,
        measurement: None,
        point_report: None,
    }
}

/// The working state shared by every pair evaluated in one `INTERFERENCECHECK`:
/// the cloned drawing, the request stamp, the exact-pair budget already spent
/// and the diagnostic sink returned to the caller.
struct PairContext<'a> {
    drawing: &'a DrawingDatabase,
    stamp: TaskStamp,
    exact_pairs_used: usize,
    diagnostics: &'a mut Vec<Diagnostic>,
}

/// The legacy arity refusal, worded the same for the bare and filtered forms.
fn selection_error(count: usize) -> CadError {
    invalid(
        "interference.selection",
        format!(
            "INTERFERENCECHECK needs between 2 and {} selected bodies or meshes, got {}",
            INTERFERENCE_MAX_ENTITIES, count
        ),
    )
}

/// Whether one validated body/mesh row is hidden for `IGNOREHIDDEN`: its layer
/// is not visible in the drawing's layer table, or the session's
/// `hidden_entities` set (`HIDEOBJECTS`/`ISOLATEOBJECTS`) names it. Temporary
/// layer overrides and assembly-component visibility are outside this
/// command's declared hidden definition.
fn reference_is_hidden(
    session: &SessionState,
    drawing: &DrawingDatabase,
    document: DocumentId,
    entity: &DbEntity,
) -> bool {
    if drawing
        .layer(entity.layer)
        .is_some_and(|layer| !layer.visible)
    {
        return true;
    }
    session.hidden_entities.contains(&SelectionRef {
        document,
        entity: entity.id,
        instance: InstancePath::default(),
        sub_element: None,
    })
}

impl Application {
    /// `INTERFERENCECHECK`: read-only interference evaluation of two to eight
    /// selected bodies/meshes, pairwise in selection order. With no selection
    /// the model-space top-level `Body3d`/`Mesh` rows are collected
    /// automatically in ascending entity id order; an explicit selection keeps
    /// its pick order and is validated byte-for-byte as before. With
    /// `ignore_hidden` the validated rows whose layer is not visible or that the
    /// session `hidden_entities` set names are dropped, and the 2..=8 limit is
    /// applied to the surviving rows; a hidden non-body still reports its old
    /// validation error first.
    pub(crate) fn interference_check(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let ignore_hidden = match &command.payload {
            CommandPayload::None => false,
            CommandPayload::InterferenceCheck { ignore_hidden } => *ignore_hidden,
            _ => {
                return Err(invalid(
                    "interference.invalid_payload",
                    "INTERFERENCECHECK takes no payload; select 2 to 8 bodies/meshes",
                ))
            }
        };
        let mut references = session.selection.refs().to_vec();
        let mut auto_drawing = None;
        if references.is_empty() {
            // No selection means "check the whole model": collect only the
            // top-level bodies/meshes of the model space, never block members
            // or paper/drawing-copy entities. Without IGNOREHIDDEN layer
            // visibility is deliberately not filtered, matching the
            // explicit-selection validation below.
            let drawing = self.drawing(command.document)?.clone();
            references = drawing
                .entities()
                .filter(|entity| entity.space == SpaceId::Model)
                .filter(|entity| {
                    matches!(
                        &entity.geometry,
                        SemanticGeometry::Body3d(_) | SemanticGeometry::Mesh(_)
                    )
                })
                .map(|entity| SelectionRef {
                    document: command.document,
                    entity: entity.id,
                    instance: InstancePath::default(),
                    sub_element: None,
                })
                .collect();
            references.sort_by_key(|reference| reference.entity.0);
            auto_drawing = Some(drawing);
        }
        // Bare checks keep the original arity-first order. With IGNOREHIDDEN
        // the 2..=8 limit applies to the surviving visible rows, so it is
        // checked after per-reference validation and filtering below.
        if !ignore_hidden
            && (references.len() < 2 || references.len() > INTERFERENCE_MAX_ENTITIES)
        {
            return Err(selection_error(references.len()));
        }
        let drawing = match auto_drawing {
            Some(drawing) => drawing,
            None => self.drawing(command.document)?.clone(),
        };
        let mut rows = Vec::with_capacity(references.len());
        for reference in &references {
            if reference.document != command.document {
                return Err(invalid(
                    "interference.foreign_document",
                    "a selected body belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "interference.not_addressable",
                    "INTERFERENCECHECK reads whole body/mesh rows, never a block member or face/edge",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "interference.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let (min, max) = entity_bounds(entity).ok_or_else(|| {
                invalid(
                    "interference.not_solid",
                    format!(
                        "entity {} is not a body or mesh with a finite display box",
                        entity.id.0
                    ),
                )
            })?;
            if ignore_hidden
                && reference_is_hidden(session, &drawing, command.document, entity)
            {
                continue;
            }
            rows.push((entity.id, min, max));
        }
        if ignore_hidden && (rows.len() < 2 || rows.len() > INTERFERENCE_MAX_ENTITIES) {
            return Err(selection_error(rows.len()));
        }
        for (i, row) in rows.iter().enumerate() {
            for other in &rows[i + 1..] {
                if row.0 == other.0 {
                    // Two-body selections keep the original wording; a larger
                    // selection names the per-row rule.
                    let message = if rows.len() == 2 {
                        "select two different bodies/meshes"
                    } else {
                        "select each body or mesh once"
                    };
                    return Err(invalid("interference.same_entity", message));
                }
            }
        }
        let mut diagnostics = Vec::with_capacity(rows.len() + 8);
        for (id, min, max) in &rows {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "interference.bounds".into(),
                message: format!(
                    "INTERFERENCECHECK: entity {} AABB min=({:.6}, {:.6}, {:.6}) \
                     max=({:.6}, {:.6}, {:.6})",
                    id.0, min.x, min.y, min.z, max.x, max.y, max.z
                ),
            });
        }
        let mut context = PairContext {
            drawing: &drawing,
            stamp: TaskStamp::new(command.document, session.generation),
            exact_pairs_used: 0,
            diagnostics: &mut diagnostics,
        };
        for (i, a) in rows.iter().enumerate() {
            for b in &rows[i + 1..] {
                self.check_interference_pair(&mut context, a, b)?;
            }
        }
        Ok(selected_outcome(&rows, diagnostics))
    }

    /// Evaluate one selected pair `a, b` in selection order and append its
    /// diagnostics. Only an `execute_solid` transport error propagates; every
    /// geometric outcome is a diagnostic.
    fn check_interference_pair(
        &mut self,
        context: &mut PairContext<'_>,
        a: &(EntityId, Point3, Point3),
        b: &(EntityId, Point3, Point3),
    ) -> CadResult<()> {
        let tolerance = 1e-9;
        let id_a = a.0 .0;
        let id_b = b.0 .0;
        let separated = a.1.x > b.2.x + tolerance
            || b.1.x > a.2.x + tolerance
            || a.1.y > b.2.y + tolerance
            || b.1.y > a.2.y + tolerance
            || a.1.z > b.2.z + tolerance
            || b.1.z > a.2.z + tolerance;
        if separated {
            context.diagnostics.push(Diagnostic {
                object: None,
                code: "interference.none".into(),
                message: format!(
                    "INTERFERENCECHECK: entities {} and {} are AABB-disjoint, so they cannot \
                     interfere (an exact boolean check is unnecessary)",
                    id_a, id_b
                ),
            });
            return Ok(());
        }
        let overlap_min = Point3 {
            x: a.1.x.max(b.1.x),
            y: a.1.y.max(b.1.y),
            z: a.1.z.max(b.1.z),
        };
        let overlap_max = Point3 {
            x: a.2.x.min(b.2.x),
            y: a.2.y.min(b.2.y),
            z: a.2.z.min(b.2.z),
        };

        // Route the pair. Mesh / non-exact operands keep the candidate report
        // with a named reason; no kernel is asked to approximate them and the
        // exact-pair budget is not consumed.
        let drawing = context.drawing;
        let first = exact_solid(drawing.entity(a.0).expect("validated above"));
        let second = exact_solid(drawing.entity(b.0).expect("validated above"));
        let (brep_a, brep_b) = match (first, second) {
            (Ok(brep_a), Ok(brep_b)) => (brep_a, brep_b),
            (Err((code, detail)), _) | (_, Err((code, detail))) => {
                context.diagnostics.push(candidate(
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    code,
                    &detail,
                ));
                return Ok(());
            }
        };

        // The exact path shares the process-global kernel mutex with background
        // booleans: fail fast by name instead of blocking the command thread.
        if self.solid_boolean_running() {
            context.diagnostics.push(Diagnostic {
                object: None,
                code: "interference.kernel_busy".into(),
                message: format!(
                    "INTERFERENCECHECK: a background solid boolean is running; the exact \
                     intersection of entities {} and {} is not evaluated (the bounded \
                     synchronous read refuses instead of queueing behind the kernel)",
                    id_a, id_b
                ),
            });
            context.diagnostics.push(candidate(
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_KERNEL_BUSY,
                "a solid boolean is running; wait for it to settle",
            ));
            return Ok(());
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            context.diagnostics.push(candidate(
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_NO_MODELER,
                "no exact B-rep kernel in this carrier; the display meshes are never substituted",
            ));
            return Ok(());
        };
        if context.exact_pairs_used >= INTERFERENCE_MAX_EXACT_PAIRS {
            context.diagnostics.push(candidate(
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_PAIR_BUDGET,
                "the exact intersection budget of 4 pairs is exhausted; rerun with a smaller \
                 selection",
            ));
            return Ok(());
        }
        context.exact_pairs_used += 1;

        // One read-only intersection followed by one integration per exact pair.
        // The stamp is the current document/generation because the seam is
        // synchronous: there is no late result to reject.
        let stamp = context.stamp.clone();
        let intersect = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: stamp.clone(),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Intersect,
                    left: brep_a,
                    right: brep_b,
                },
            },
            &|| false,
        )?;
        let intersection = match intersect.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                context.diagnostics.push(candidate(
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_KERNEL_UNEXPECTED,
                    "the modeler answered the intersection with mass properties instead of a body",
                ));
                return Ok(());
            }
            SolidOutcome::Unsupported { reason } => {
                let detail = format!("{}: {}", reason.code, reason.detail);
                context.diagnostics.push(candidate(
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_KERNEL_REFUSED,
                    &detail,
                ));
                return Ok(());
            }
            SolidOutcome::Failed {
                diagnostics: kernel,
            } => {
                // An empty boolean result is a correct geometric answer: the
                // bodies only touch or do not actually overlap. Never a
                // zero-volume candidate success.
                if kernel
                    .first()
                    .is_some_and(|diagnostic| diagnostic.code == KERNEL_EMPTY_RESULT)
                {
                    context.diagnostics.push(Diagnostic {
                        object: None,
                        code: "interference.none".into(),
                        message: format!(
                            "INTERFERENCECHECK: entities {} and {} have overlapping AABBs, but \
                             the exact boolean intersection is empty (the solids only touch or \
                             do not actually overlap); no interference volume and no temporary \
                             entity",
                            id_a, id_b
                        ),
                    });
                    return Ok(());
                }
                let detail = kernel_detail(&kernel);
                context.diagnostics.push(candidate(
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_KERNEL_FAILED,
                    &detail,
                ));
                return Ok(());
            }
        };

        let mass_result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp,
                operation: SolidOperation::MassProperties {
                    brep: &intersection,
                    density: INTERSECTION_DENSITY,
                },
            },
            &|| false,
        )?;
        let mass: SolidMassProperties = match mass_result.outcome {
            SolidOutcome::Success(SolidProduct::Mass(mass)) => mass,
            SolidOutcome::Success(SolidProduct::Body { .. }) => {
                context.diagnostics.push(candidate(
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_MASS_UNEXPECTED,
                    "the modeler answered the intersection mass-properties request with a body",
                ));
                return Ok(());
            }
            SolidOutcome::Unsupported { reason } => {
                let detail = format!("{}: {}", reason.code, reason.detail);
                context.diagnostics.push(candidate(
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_MASS_REFUSED,
                    &detail,
                ));
                return Ok(());
            }
            SolidOutcome::Failed {
                diagnostics: kernel,
            } => {
                let detail = kernel_detail(&kernel);
                context.diagnostics.push(candidate(
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_MASS_FAILED,
                    &detail,
                ));
                return Ok(());
            }
        };
        let centroid = mass.centroid;
        let centroid_finite =
            centroid.x.is_finite() && centroid.y.is_finite() && centroid.z.is_finite();
        if !mass.volume.is_finite()
            || !mass.surface_area.is_finite()
            || mass.surface_area < 0.0
            || !centroid_finite
            || mass.volume < 0.0
        {
            context.diagnostics.push(candidate(
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_MASS_INVALID,
                &format!(
                    "the kernel returned non-finite or negative mass properties \
                     (volume={}, surface_area={})",
                    mass.volume, mass.surface_area
                ),
            ));
            return Ok(());
        }
        if mass.volume <= VOLUME_TOLERANCE {
            context.diagnostics.push(Diagnostic {
                object: None,
                code: "interference.none".into(),
                message: format!(
                    "INTERFERENCECHECK: entities {} and {} have overlapping AABBs, but the \
                     exact boolean intersection encloses zero volume (contact or degenerate \
                     overlap, volume={:.6}); no interference volume and no temporary entity",
                    id_a, id_b, mass.volume
                ),
            });
            return Ok(());
        }
        let accuracy = match mass.accuracy {
            MassAccuracy::Requested { relative } => format!(
                "kernel estimate at requested relative accuracy {relative:e}, not a proved bound"
            ),
        };
        context.diagnostics.push(Diagnostic {
            object: None,
            code: "interference.volume".into(),
            message: format!(
                "INTERFERENCECHECK: entities {} and {} intersect; exact boolean intersection \
                 volume={:.6} surface_area={:.6} centroid={} (drawing units); {accuracy}; no \
                 temporary entity is created and the drawing, revision and undo history are \
                 unchanged",
                id_a,
                id_b,
                mass.volume,
                mass.surface_area,
                crate::app_massprop::format_point(centroid),
            ),
        });
        Ok(())
    }
}
