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

/// One exact intersection body produced for a pair, with the pair's first
/// entity (the row whose layer/space/display attributes the created
/// `AcDb3dSolid` inherits).
struct CreatedIntersection {
    first: EntityId,
    second: EntityId,
    brep: BrepData,
}

/// One `interference.candidate` row: AABB overlap plus the named reason the exact
/// volume is unavailable. No penetration volume is ever claimed here.
fn candidate(
    command: &str,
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
            "{}: entities {} and {} have overlapping AABBs \
             min=({:.6}, {:.6}, {:.6}) max=({:.6}, {:.6}, {:.6}); exact boolean interference \
             was not computed (reason: {} — {}); this is a candidate only, no penetration \
             volume is reported and no temporary entity is created",
            command,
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
    /// The command name printed in every diagnostic ("INTERFERENCECHECK" or
    /// "INTERFERE"): the pair engine is shared, the reporter is not.
    command: &'a str,
    exact_pairs_used: usize,
    diagnostics: &'a mut Vec<Diagnostic>,
    /// When set, every exact intersection with positive volume is also pushed
    /// here for the caller to commit (INTERFERE's `Create` answer). A read-only
    /// checker passes `None` and keeps its no-write contract.
    create: Option<&'a mut Vec<CreatedIntersection>>,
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
