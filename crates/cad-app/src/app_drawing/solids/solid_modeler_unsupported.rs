#![allow(unused_imports, unused_macros)]
use super::*;

/// The stable refusal a carrier without a modeler reports.
pub const SOLID_MODELER_UNSUPPORTED: &str = "unsupported-runtime: solid-modeler";
/// The stable refusal for a boolean result this build cannot store faithfully.
///
/// A `Body3d { kind: Solid }` is stored as **one connected shell**. The modeler
/// answers a disjoint `UNION` (a multi-lump body) with two or more shells, and a
/// cavity arrives as an extra inner shell; both are shapes every later lift
/// (`MASSPROP`, another boolean) refuses, so committing one would store a row the
/// build cannot use. The command refuses instead of writing it.
pub const BOOLEAN_RESULT_NOT_SINGLE_SHELL: &str = "solid.boolean_result_not_single_shell";
/// The ACIS class key every created/combined body is stored under.
pub(crate) const SOLID_TYPE_KEY: &str = "AcDb3dSolid";
/// Whether a folded boolean result is one connected, non-empty shell.
///
/// The check runs **before** any staging (the worker refuses the result, and the
/// host re-checks before it begins its transaction), so a refused shape never
/// bumps the revision, never records an undo step and never deletes an operand.
/// Only the neutral B-rep is inspected: the display tessellation is derived from
/// it, so validating the mesh instead would be a proxy for the same fact.
pub(crate) fn validate_boolean_result(brep: &BrepData) -> CadResult<()> {
    let shells = brep.shells.len();
    let faces = brep.face_count();
    if shells == 1 && faces > 0 {
        return Ok(());
    }
    Err(CadError::Unsupported(format!(
        "{BOOLEAN_RESULT_NOT_SINGLE_SHELL}: the modeler returned {shells} shell(s) with {faces} \
         face(s); this build stores one connected shell per body, so a multi-lump or cavity (void) \
         result cannot be represented faithfully and nothing was written"
    )))
}
impl Application {
    /// Create one primitive solid body and commit it as an `AcDb3dSolid` row.
    ///
    /// The sequence is: payload/point validation (no modeler call, no state
    /// change) → the modeler → tessellation of the returned exact B-rep →
    /// one validated insert. Every refusal happens before the transaction, so a
    /// failed create never bumps the revision or records an undo step.
    pub(crate) fn create_solid_primitive(
        &mut self,
        session: &SessionState,
        command: &Command,
        kind: PrimitiveKind,
    ) -> CadResult<CommandOutcome> {
        // Both accepted shapes describe the same input type; the explicit points
        // form is the pre-existing contract and is mapped onto the same typed
        // value, so there is exactly one spec path and one set of refusals.
        let input = match &command.payload {
            CommandPayload::Points(points) => SolidPrimitiveCommand::Points(points.clone()),
            CommandPayload::Solid(input) => input.clone(),
            _ => {
                return Err(CadError::InvalidInput(format!(
                    "{}.requires_points: {} takes an explicit Points([..]) or Solid(..) payload \
                     (no interactive prompt in this build)",
                    kind.as_str(),
                    kind.as_str().to_ascii_uppercase()
                )))
            }
        };
        // Construction mapping and validation run before any modeler call: a bad
        // payload is an input error, never an `Unsupported`/`Failed` kernel answer.
        // Plan-form constructions take their base z from the session `ELEV`
        // token here; the create funnel's `Body3d` exemption then leaves the
        // already-placed body alone (no double translation).
        let spec = solid_spec::solid_primitive_spec(kind, &input, session.drafting_extras.elev())?;

        // Both sides of the seam share one kernel mutex: a synchronous create
        // issued while a boolean worker owns it would block the command thread.
        // Refuse by name, before the modeler call and before any staging.
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "solid.boolean_busy: a boolean is running; wait for it to settle before creating another solid"
                    .into(),
            ));
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(SOLID_MODELER_UNSUPPORTED.into()));
        };
        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::Primitive { spec },
        };
        // Synchronous by contract; mid-command cancellation is not wired in C1
        // (see the module docs).
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;

        let (brep, kernel_diagnostics) = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(format!(
                    "{}.unexpected_mass: the modeler answered a primitive create with mass \
                     properties",
                    kind.as_str()
                )));
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )));
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    kernel_failure_message(&diagnostics)
                )));
            }
        };

        let body = solid_body(brep, self.solid_tessellator.as_deref())?;
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Body3d(Box::new(body)),
            SOLID_TYPE_KEY,
            match kind {
                PrimitiveKind::Box => "create box",
                PrimitiveKind::Wedge => "create wedge",
                PrimitiveKind::Pyramid => "create pyramid",
                PrimitiveKind::Cylinder => "create cylinder",
                PrimitiveKind::Sphere => "create sphere",
                PrimitiveKind::Cone => "create cone",
                PrimitiveKind::Torus => "create torus",
            },
        )?;
        // Non-fatal kernel notes are carried through, never dropped: they are the
        // only place a "created, but the kernel said X" answer is visible.
        outcome.diagnostics.extend(kernel_diagnostics);
        Ok(outcome)
    }

    /// `UNION` / `SUBTRACT` / `INTERSECT` as a real **background** job (C2).
    ///
    /// Everything that can refuse happens here, before any worker or staging:
    /// payload shape, selection arity, whole-body refs, layer/space agreement and
    /// the operand class. Exact operands must be `Body3d { Solid, Exact }` rows
    /// stored as `AcDb3dSolid`; mesh operands are `Mesh` rows or imported
    /// `Body3d { kind: Unknown }` display bodies. Mixing the two refuses
    /// `boolean.operand_class_mismatch` (P-MESH-1a). A curved/unliftable exact
    /// operand is deliberately **not** pre-judged: the modeler decides, and its
    /// `Unsupported` answer becomes the job's `Failed` terminal.
    ///
    /// On success this starts the job and returns [`CommandOutcome::none`] with a
    /// `solid.boolean_started` diagnostic: the drawing, its revision and history
    /// stay untouched until the host polls a current, non-stale result and commits
    /// it in one transaction.
    pub(crate) fn boolean_solids(
        &mut self,
        session: &SessionState,
        command: &Command,
        op: BooleanOp,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, op_name(op))?;
        let refs = session.selection.refs().to_vec();
        // No selection and no kernel of either class: there is no operand to pick
        // a seam from, so the command keeps the single stable refusal. With a
        // selection, the operand class decides which missing modeler is named.
        if refs.is_empty() && self.solid_modeler.is_none() && self.mesh_modeler.is_none() {
            return Err(CadError::Unsupported(SOLID_MODELER_UNSUPPORTED.into()));
        }
        // A boolean combines bodies, never a face/edge of one or a block member.
        if refs
            .iter()
            .any(|reference| reference.sub_element.is_some() || !reference.instance.0.is_empty())
        {
            return Err(invalid(
                "boolean.sub_element_not_supported",
                format!(
                    "{} combines whole bodies; a sub-element or instance-path reference is not a body",
                    op_label(op)
                ),
            ));
        }
        if refs.len() < 2 {
            return Err(invalid(
                "boolean.needs_two",
                format!(
                    "{} needs at least two selected bodies, got {}",
                    op_label(op),
                    refs.len()
                ),
            ));
        }
        let (entities, mut diagnostics) = {
            let Some(document) = self.workspace.documents.get(&command.document) else {
                return Err(CadError::InvalidInput("document not open".into()));
            };
            let drawing = document.drawing.as_ref();
            let (operands, diagnostics) = Self::resolve_selection(
                drawing,
                command.document,
                &refs,
                "boolean",
                op_name(op),
                "boolean",
                false,
            )?;
            if operands.len() < 2 {
                return Err(invalid(
                    "boolean.needs_two",
                    format!(
                        "{} needs at least two distinct selected bodies",
                        op_label(op)
                    ),
                ));
            }
            (operands, diagnostics)
        };
        let layer = entities[0].layer;
        let space = entities[0].space.clone();
        for entity in &entities {
            if entity.layer != layer {
                return Err(invalid(
                    "boolean.layer_mismatch",
                    format!(
                        "entity {} is on layer {} but the first operand is on layer {}",
                        entity.id.0, entity.layer.0, layer.0
                    ),
                ));
            }
            if entity.space != space {
                return Err(invalid(
                    "boolean.space_mismatch",
                    format!(
                        "entity {} is in another space than the first operand; a boolean never \
                         crosses model/paper space",
                        entity.id.0
                    ),
                ));
            }
        }
        // Classify every operand before choosing a kernel: exact B-rep solids
        // and triangle meshes have different seams, and mixing them is a named
        // refusal (`boolean.operand_class_mismatch`), never a silent tessellation
        // of the exact body (ADR-0061 P-MESH-1a).
        let mut exact = Vec::new();
        let mut meshes = Vec::new();
        for entity in entities {
            match classify_boolean_operand(&entity) {
                Some(BooleanOperand::Exact(brep)) => exact.push((entity, *brep)),
                Some(BooleanOperand::Mesh) => meshes.push(entity),
                None => {
                    return Err(invalid(
                        "boolean.non_solid_operand",
                        format!(
                            "entity {} is {}; {} needs exact {SOLID_TYPE_KEY} solids or closed \
                             mesh bodies",
                            entity.id.0,
                            describe_operand(&entity),
                            op_label(op)
                        ),
                    ))
                }
            }
        }
        if !exact.is_empty() && !meshes.is_empty() {
            return Err(invalid(
                "boolean.operand_class_mismatch",
                format!(
                    "{} cannot combine exact solid bodies with mesh bodies; select operands of one \
                     class (exact {SOLID_TYPE_KEY} rows or closed meshes)",
                    op_label(op)
                ),
            ));
        }
        // The result replaces the group in place: inherit the lowest draw order
        // instead of jumping above every entity.
        let draw_order = exact
            .iter()
            .map(|(entity, _)| entity.draw_order)
            .chain(meshes.iter().map(|entity| entity.draw_order))
            .min()
            .unwrap_or(0);
        if !meshes.is_empty() {
            return self.boolean_meshes(command, op, meshes, diagnostics, op_label(op));
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(SOLID_MODELER_UNSUPPORTED.into()));
        };
        let snapshots: Vec<SolidBooleanOperand> = exact
            .into_iter()
            .map(|(snapshot, brep)| SolidBooleanOperand {
                id: snapshot.id,
                revision: snapshot.object.revision,
                brep,
                snapshot,
            })
            .collect();
        let operand_count = snapshots.len();
        let plan = SolidBooleanPlan {
            document: command.document,
            op,
            layer,
            space,
            draw_order,
            operands: snapshots,
        };
        self.start_solid_boolean(plan, modeler)?;
        diagnostics.push(Diagnostic {
            object: None,
            code: "solid.boolean_started".into(),
            message: format!(
                "{}: started in the background for {operand_count} bodies; the drawing changes when \
                 the job settles",
                op_label(op)
            ),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
/// The lower-case stable tag of a boolean (diagnostic/selection stem).
pub(crate) fn op_name(op: BooleanOp) -> &'static str {
    match op {
        BooleanOp::Union => "union",
        BooleanOp::Subtract => "subtract",
        BooleanOp::Intersect => "intersect",
    }
}
/// The upper-case command word of a boolean.
pub(crate) fn op_label(op: BooleanOp) -> &'static str {
    match op {
        BooleanOp::Union => "UNION",
        BooleanOp::Subtract => "SUBTRACT",
        BooleanOp::Intersect => "INTERSECT",
    }
}
/// A plan-level boolean refusal: `InvalidInput` carrying its stable code.
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// The exact B-rep of a boolean operand, or `None` when the row is not one.
///
/// The stored class key, the topological kind and the exact geometry are all
/// required: a `Sheet`/`Wire`/`Unknown` body or a `BodyExact::Unavailable` row
/// would give the kernel nothing exact to combine.
pub(crate) fn boolean_operand_brep(entity: &DbEntity) -> Option<BrepData> {
    if entity.object.type_key != SOLID_TYPE_KEY {
        return None;
    }
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return None;
    };
    if body.kind != BodyKind::Solid {
        return None;
    }
    match &body.exact {
        BodyExact::Exact(brep) => Some(brep.as_ref().clone()),
        BodyExact::Unavailable { .. } => None,
    }
}
/// A short honest description of a rejected operand row.
///
/// Only an `AcDb3dSolid` row holding an exact `Body3d { Solid, Exact }` is an
/// operand, so the sentence names the stored type **and** what its geometry
/// actually is. An exact solid stored under another key (for example an
/// imported `AcDbBody` row) is described as such instead of being called a
/// malformed `AcDb3dSolid`.
pub(crate) fn describe_operand(entity: &DbEntity) -> String {
    let type_key = &entity.object.type_key;
    match &entity.geometry {
        SemanticGeometry::Body3d(body) => {
            let kind = match body.kind {
                BodyKind::Solid => "solid",
                BodyKind::Sheet => "sheet",
                BodyKind::Wire => "wire",
                BodyKind::Unknown => "unknown-topology",
            };
            let exact = if body.exact_brep().is_some() {
                "exact"
            } else {
                "non-exact"
            };
            if type_key == SOLID_TYPE_KEY {
                format!("a row of type {type_key} holding a {exact} {kind} body")
            } else {
                format!(
                    "a row of type {type_key} holding a {exact} {kind} body (only {SOLID_TYPE_KEY} \
                     rows are operands)"
                )
            }
        }
        _ => format!("a row of type {type_key} that is not a body"),
    }
}
