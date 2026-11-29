//! `EXTRUDE` command contracts.
//!
//! A **fake** modeler answers `ExtrudeProfile` with the unit box, so the command
//! layer (profile validation, direction/sign mapping, one-transaction insert) is
//! pinned independently of the kernel. The real extrusion is exercised by
//! `cad-kernel-solidcore/tests/extrude_profile.rs`.
//!
//! Every refusal below happens before the transaction: zero revision, zero undo,
//! and the profile rows stay exactly as they were.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::solids::{p, unit_box};

const LINE_A: u128 = 940;
const LINE_B: u128 = 941;
const LINE_C: u128 = 942;
const LINE_D: u128 = 943;
const ARC: u128 = 944;
const TARGET_BODY: u128 = 950;

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

/// A 2 × 3 rectangle at `z`, as four LINE rows.
fn rectangle(z: f64) -> Vec<DbEntity> {
    vec![
        line(LINE_A, p(0.0, 0.0, z), p(2.0, 0.0, z)),
        line(LINE_B, p(2.0, 0.0, z), p(2.0, 3.0, z)),
        line(LINE_C, p(2.0, 3.0, z), p(0.0, 3.0, z)),
        line(LINE_D, p(0.0, 3.0, z), p(0.0, 0.0, z)),
    ]
}

fn refs() -> Vec<SelectionRef> {
    [LINE_A, LINE_B, LINE_C, LINE_D]
        .into_iter()
        .map(ref_of)
        .collect()
}

fn command_with_refs(refs: Vec<SelectionRef>) -> (CommandId, CommandPayload) {
    (
        CommandId::Extended(ExtendedCommandId::Extrude),
        CommandPayload::ExtrudeProfile(refs),
    )
}

#[derive(Debug, Clone, PartialEq)]
struct ExtrudeCall {
    curves: usize,
    direction: Point3,
    distance: f64,
}

struct FakeExtrudeModeler {
    calls: Arc<Mutex<Vec<ExtrudeCall>>>,
}

impl SolidModeler for FakeExtrudeModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-extrude".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let SolidOperation::ExtrudeProfile {
            profile,
            direction,
            distance,
        } = request.operation
        else {
            panic!("EXTRUDE must send an ExtrudeProfile operation");
        };
        self.calls.lock().unwrap().push(ExtrudeCall {
            curves: profile.len(),
            direction,
            distance,
        });
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn with_modeler(app: &mut Application) -> Arc<Mutex<Vec<ExtrudeCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeExtrudeModeler {
        calls: calls.clone(),
    })));
    calls
}

fn set_distance(session: &mut SessionState, distance: f64) {
    session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(distance))
        .expect("the distance is a legal stored value");
}

fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

#[test]
fn extrude_inserts_one_new_solid_and_keeps_the_profile() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let calls = with_modeler(&mut app);
    set_distance(&mut session, 5.0);
    let before = revision(&app);
    let (id, payload) = command_with_refs(refs());
    let outcome = execute(&mut app, &mut session, id, payload).expect("the profile extrudes");

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 1);
    let created = outcome.objects[0];
    let profile_objects: Vec<ObjectId> = [LINE_A, LINE_B, LINE_C, LINE_D]
        .into_iter()
        .map(ObjectId)
        .collect();
    assert!(
        !profile_objects.contains(&created),
        "the new body is not a profile row"
    );
    assert_eq!(session.feature_history.len(), 1, "one applied feature");
    let history = &session.feature_history[0];
    assert_eq!(history.order, 0);
    assert_eq!(history.operation, cad_db::FeatureOperation::Extrude);
    assert_eq!(history.target, EntityId(created.0));
    assert_eq!(history.inputs.len(), 4, "the four profile lines");
    assert_eq!(history.value, Some(5.0));
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(created.0))
        .expect("the new body row exists");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    // The four profile rows are untouched.
    for profile in refs() {
        assert!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity(profile.entity)
                .is_some(),
            "profile row {} remains",
            profile.entity.0
        );
    }

    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].curves, 4);
    assert_eq!(calls[0].distance, 5.0, "the magnitude, not the sign");
    assert_eq!(calls[0].direction.z, 1.0, "positive extrudes along +Z");
    drop(calls);

    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "extrude.applied")
        .expect("the success names the profile and distance");
    assert!(applied.message.contains("5"), "{}", applied.message);
}

#[test]
fn a_negative_distance_extrudes_along_minus_z() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let calls = with_modeler(&mut app);
    set_distance(&mut session, -2.5);
    let (id, payload) = command_with_refs(refs());
    execute(&mut app, &mut session, id, payload).expect("the profile extrudes");
    let calls = calls.lock().unwrap();
    assert_eq!(calls[0].distance, 2.5);
    assert_eq!(calls[0].direction.z, -1.0);
}

#[test]
fn an_open_chain_is_refused_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(vec![
        line(LINE_A, p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0)),
        line(LINE_B, p(2.0, 0.0, 0.0), p(2.0, 3.0, 0.0)),
    ]);
    with_modeler(&mut app);
    set_distance(&mut session, 1.0);
    let before = revision(&app);
    let (id, payload) = command_with_refs(vec![ref_of(LINE_A), ref_of(LINE_B)]);
    let text = refusal_text(execute(&mut app, &mut session, id, payload).unwrap_err());
    assert!(text.starts_with("extrude.profile_not_closed:"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn an_arc_profile_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![ent(
        ARC,
        SemanticGeometry::Arc {
            center: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 1.0,
            start: 0.0,
            sweep: std::f64::consts::PI,
        },
        ARC as i64,
    )]);
    with_modeler(&mut app);
    set_distance(&mut session, 1.0);
    let (id, payload) = command_with_refs(vec![ref_of(ARC)]);
    let text = refusal_text(execute(&mut app, &mut session, id, payload).unwrap_err());
    assert!(text.starts_with("extrude.profile_unsupported:"), "{text}");
}

#[test]
fn a_non_planar_chain_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![
        line(LINE_A, p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0)),
        line(LINE_B, p(2.0, 0.0, 0.0), p(2.0, 3.0, 1.0)),
        line(LINE_C, p(2.0, 3.0, 1.0), p(0.0, 3.0, 1.0)),
        line(LINE_D, p(0.0, 3.0, 1.0), p(0.0, 0.0, 0.0)),
    ]);
    with_modeler(&mut app);
    set_distance(&mut session, 1.0);
    let (id, payload) = command_with_refs(refs());
    let text = refusal_text(execute(&mut app, &mut session, id, payload).unwrap_err());
    assert!(text.starts_with("extrude.not_planar:"), "{text}");
}

#[test]
fn a_zero_distance_is_refused_by_name() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    with_modeler(&mut app);
    let before = revision(&app);
    let (id, payload) = command_with_refs(refs());
    let text = refusal_text(execute(&mut app, &mut session, id, payload).unwrap_err());
    assert!(text.starts_with("extrude.distance_invalid:"), "{text}");
    assert_eq!(revision(&app), before);
}

#[test]
fn a_carrier_without_a_modeler_refuses_by_name() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    set_distance(&mut session, 1.0);
    let (id, payload) = command_with_refs(refs());
    let text = refusal_text(execute(&mut app, &mut session, id, payload).unwrap_err());
    assert!(text.contains("solid-modeler"), "{text}");
}

// ---- the Push/Pull entry's read-only profile predicate ---------------------
//
// The host arms `EXTRUDE` when Push/Pull starts on this selection. The
// predicate must accept exactly the rows the command would accept, and it must
// not write anything: these tests read it on a live application and then assert
// the revision and undo stack are untouched.

fn closed_rect(id: u128) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Polyline {
            points: vec![
                p(0.0, 0.0, 0.0),
                p(2.0, 0.0, 0.0),
                p(2.0, 3.0, 0.0),
                p(0.0, 3.0, 0.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        id as i64,
    )
}

#[test]
fn a_closed_polyline_is_a_push_pull_profile_and_the_probe_writes_nothing() {
    let (app, _session) = app_with(vec![closed_rect(LINE_A)]);
    let before = revision(&app);
    assert!(app.closed_profile_selection(DocumentId(1), &[ref_of(LINE_A)]));
    assert_eq!(revision(&app), before, "the probe is a pure read");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_line_ring_is_a_push_pull_profile() {
    let (app, _session) = app_with(rectangle(0.0));
    assert!(app.closed_profile_selection(DocumentId(1), &refs()));
}

#[test]
fn a_circle_is_a_push_pull_profile_but_an_open_chain_is_not() {
    let (app, _session) = app_with(vec![
        ent(
            LINE_A,
            SemanticGeometry::Circle {
                center: p(1.0, 1.0, 0.0),
                normal: p(0.0, 0.0, 1.0),
                radius: 1.0,
            },
            LINE_A as i64,
        ),
        line(LINE_B, p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0)),
    ]);
    assert!(app.closed_profile_selection(DocumentId(1), &[ref_of(LINE_A)]));
    assert!(!app.closed_profile_selection(DocumentId(1), &[ref_of(LINE_B)]));
    assert!(
        !app.closed_profile_selection(DocumentId(1), &[]),
        "an empty selection is not a profile"
    );
}

#[test]
fn a_sub_element_or_instance_reference_is_never_a_profile() {
    let (app, _session) = app_with(vec![closed_rect(LINE_A)]);
    let mut face = ref_of(LINE_A);
    face.sub_element = Some(SubElementId {
        source_key: "face-0".into(),
        topology_revision: Revision(0),
    });
    assert!(!app.closed_profile_selection(DocumentId(1), &[face]));

    let mut instance = ref_of(LINE_A);
    instance.instance = InstancePath(vec![EntityId(77)]);
    assert!(!app.closed_profile_selection(DocumentId(1), &[instance]));
}

// EXTRUDECUT: profile + target body, exact cutter + exact subtract.

#[derive(Debug, Clone, PartialEq)]
enum CutCall {
    Extrude {
        curves: usize,
        direction: Point3,
        distance: f64,
    },
    Subtract,
}

struct FakeCutModeler {
    calls: Arc<Mutex<Vec<CutCall>>>,
}

impl SolidModeler for FakeCutModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-extrude-cut".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into(), "booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let call = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => CutCall::Extrude {
                curves: profile.len(),
                direction,
                distance,
            },
            SolidOperation::Boolean { op, .. } => {
                assert_eq!(op, BooleanOp::Subtract, "EXTRUDECUT must subtract");
                CutCall::Subtract
            }
            ref other => panic!("EXTRUDECUT sent an unexpected operation: {other:?}"),
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn exact_target(id: u128) -> DbEntity {
    let body =
        crate::app_drawing::solids::solid_body(unit_box(), None).expect("the unit box tessellates");
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(body)),
        draw_order: id as i64,
    }
}

fn cut_app() -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
    let mut entities = rectangle(0.0);
    entities.push(exact_target(TARGET_BODY));
    let (mut app, session) = app_with(entities);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeCutModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}

#[test]
fn extrudecut_extrudes_the_profile_through_the_target_and_subtracts_in_place() {
    let (mut app, mut session, calls) = cut_app();
    let mut selection = refs();
    selection.push(ref_of(TARGET_BODY));
    session.selection = SelectionSet::from_refs(selection);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .expect("EXTRUDECUT");
    assert_eq!(outcome.objects, vec![ObjectId(TARGET_BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place; the profile rows stay"
    );
    let target = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(TARGET_BODY))
        .expect("the target row still exists");
    assert!(matches!(target.geometry, SemanticGeometry::Body3d(_)));
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 2, "one extrude then one subtract");
    let CutCall::Extrude {
        curves,
        direction,
        distance,
    } = calls[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert_eq!(curves, 4);
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the target is above the profile"
    );
    assert!((distance - 2.0).abs() < 1e-9, "through-all distance");
    assert_eq!(calls[1], CutCall::Subtract);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the success is reported"
    );
    assert_eq!(
        session.feature_history.len(),
        1,
        "the cut is one applied feature"
    );
    let history = &session.feature_history[0];
    assert_eq!(history.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert_eq!(history.target, EntityId(TARGET_BODY));
    assert_eq!(history.inputs.len(), 4, "the four profile lines");
    assert_eq!(history.value, Some(2.0));
}

#[test]
fn extrudecut_requires_both_a_profile_and_a_target() {
    let (mut app, mut session, _) = cut_app();
    session.selection = SelectionSet::from_refs(refs());
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("extrudecut.target_required")),
        "{error:?}"
    );

    session.selection = SelectionSet::from_refs([ref_of(TARGET_BODY)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("extrudecut.profile_required")),
        "{error:?}"
    );
}

// ---------------------------------------------------------------------------
// GEOMCONSTRAINT: the shared 2D solver through the command/transaction path.
// ---------------------------------------------------------------------------

const C_LINE_A: u128 = 1101;
const C_LINE_B: u128 = 1102;

fn constraint_app() -> (Application, SessionState) {
    app_with(vec![
        line(C_LINE_A, p(0.0, 0.0, 0.0), p(4.0, 3.0, 0.0)),
        line(C_LINE_B, p(0.0, 5.0, 0.0), p(4.0, 8.0, 0.0)),
    ])
}

fn apply(kind: crate::SketchConstraint) -> (Application, SessionState, crate::CommandOutcome) {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A), ref_of(C_LINE_B)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(kind),
    )
    .expect("the constraint solves");
    (app, session, outcome)
}

fn line_of(app: &Application, id: u128) -> (Point3, Point3) {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("line");
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("expected a line, got {other:?}"),
    }
}

#[test]
fn geomconstraint_horizontal_solves_both_lines_and_undoes() {
    let (mut app, mut session, outcome) = apply(crate::SketchConstraint::Horizontal);
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    assert!((a0.y - a1.y).abs() < 1e-6, "{a0:?} {a1:?}");
    assert!((b0.y - b1.y).abs() < 1e-6, "{b0:?} {b1:?}");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|d| d.code == "constraint.applied"));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    let (a0, a1) = line_of(&app, C_LINE_A);
    assert!((a1.y - 3.0).abs() < 1e-9, "{a0:?} {a1:?}");
}

#[test]
fn geomconstraint_parallel_and_equal_hold_on_two_lines() {
    let (app, _, _) = apply(crate::SketchConstraint::Parallel);
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    let d1 = [a1.x - a0.x, a1.y - a0.y];
    let d2 = [b1.x - b0.x, b1.y - b0.y];
    assert!((d1[0] * d2[1] - d1[1] * d2[0]).abs() < 1e-6);

    let (app, _, _) = apply(crate::SketchConstraint::Equal);
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    let left = (a1.x - a0.x).hypot(a1.y - a0.y);
    let right = (b1.x - b0.x).hypot(b1.y - b0.y);
    assert!((left - right).abs() < 1e-6, "{left} != {right}");
}

#[test]
fn geomconstraint_refuses_missing_or_wrong_selection_before_writing() {
    let (mut app, mut session) = constraint_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Horizontal),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.selection_required")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);

    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Parallel),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.needs_two_lines")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
}

#[test]
fn geomconstraint_solves_the_whole_session_relation_set() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Horizontal),
    )
    .expect("HORIZONTAL");
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_B)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Vertical),
    )
    .expect("VERTICAL");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    assert!(
        (a0.y - a1.y).abs() < 1e-6,
        "the earlier HORIZONTAL survived: {a0:?} {a1:?}"
    );
    assert!(
        (b0.x - b1.x).abs() < 1e-6,
        "the later VERTICAL applied: {b0:?} {b1:?}"
    );
    assert_eq!(session.constraint_relations.len(), 2);
}

#[test]
fn a_conflicting_constraint_leaves_relations_and_geometry_untouched() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    for kind in [
        crate::SketchConstraint::Length,
        crate::SketchConstraint::Horizontal,
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::GeomConstraint),
            CommandPayload::SketchConstraint(kind),
        )
        .expect("the consistent prefix solves");
    }
    let before = line_of(&app, C_LINE_A);
    let relations = session.constraint_relations.len();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Vertical),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.conflict")),
        "{error:?}"
    );
    assert_eq!(line_of(&app, C_LINE_A), before, "the geometry is unchanged");
    assert_eq!(
        session.constraint_relations.len(),
        relations,
        "no relation was kept"
    );
}

#[test]
fn dimconstraint_sets_and_replaces_the_driving_length() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 10.0),
    )
    .expect("DIMCONSTRAINT 10");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let length = (a1.x - a0.x).hypot(a1.y - a0.y);
    assert!((length - 10.0).abs() < 1e-6, "{length}");
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(session.constraint_relations[0].value, Some(10.0));

    // A second dimension on the same line edits the driving value; it must not
    // add a conflicting duplicate relation.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 12.5),
    )
    .expect("DIMCONSTRAINT 12.5");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let length = (a1.x - a0.x).hypot(a1.y - a0.y);
    assert!((length - 12.5).abs() < 1e-6, "{length}");
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(session.constraint_relations[0].value, Some(12.5));
}

#[test]
fn dimconstraint_refuses_a_non_positive_value_before_writing() {
    let (mut app, mut session) = constraint_app();
    let before = revision(&app);
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    for value in [0.0, -1.0, f64::NAN] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(SketchDimensionKind::Length, value),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.value_invalid")),
            "{error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert!(session.constraint_relations.is_empty());
}

#[test]
fn delconstraint_drops_the_selected_relations_without_moving_geometry() {
    let (mut app, mut session, _) = apply(crate::SketchConstraint::Equal);
    assert_eq!(session.constraint_relations.len(), 1);
    let before_a = line_of(&app, C_LINE_A);
    let before_b = line_of(&app, C_LINE_B);
    let before_revision = revision(&app);

    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    )
    .expect("DELCONSTRAINT");
    assert!(session.constraint_relations.is_empty());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "constraint.deleted"));
    assert_eq!(line_of(&app, C_LINE_A), before_a, "geometry is untouched");
    assert_eq!(line_of(&app, C_LINE_B), before_b, "geometry is untouched");
    assert_eq!(
        revision(&app),
        before_revision,
        "no drawing revision is written"
    );
}

#[test]
fn dimconstraint_angular_sets_the_angle_between_two_lines() {
    let (mut app, mut session) = app_with(vec![
        line(C_LINE_A, p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0)),
        line(C_LINE_B, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)),
    ]);
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A), ref_of(C_LINE_B)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Angular, 45.0),
    )
    .expect("DIMCONSTRAINT ANGULAR 45");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    let d1 = [a1.x - a0.x, a1.y - a0.y];
    let d2 = [b1.x - b0.x, b1.y - b0.y];
    let angle = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
    assert!(
        (angle.abs() - 45.0_f64.to_radians()).abs() < 1e-6,
        "{angle}"
    );
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(
        session.constraint_relations[0].kind,
        crate::SketchConstraint::Angle
    );
    assert_eq!(session.constraint_relations[0].value, Some(45.0));
}

#[test]
fn dimconstraint_angular_refuses_a_reflex_or_missing_value() {
    let (mut app, mut session) = app_with(vec![
        line(C_LINE_A, p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0)),
        line(C_LINE_B, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)),
    ]);
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A), ref_of(C_LINE_B)]);
    let before = revision(&app);
    for value in [0.0, 180.0, 200.0, f64::NAN] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(SketchDimensionKind::Angular, value),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.angle_invalid")),
            "{error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert!(session.constraint_relations.is_empty());
}

#[test]
fn dimconstraint_radius_and_diameter_drive_a_circle() {
    let (mut app, mut session) = app_with(Vec::new());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)]),
    )
    .expect("CIRCLE");
    let circle = EntityId(outcome.objects[0].0);
    session.selection = SelectionSet::from_refs([ref_of(circle.0)]);

    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 5.0),
    )
    .expect("DIMCONSTRAINT RADIUS 5");
    let radius_of = |app: &Application| match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(circle)
        .expect("circle")
        .geometry
    {
        SemanticGeometry::Circle { radius, .. } => *radius,
        other => panic!("expected a circle, got {other:?}"),
    };
    assert!((radius_of(&app) - 5.0).abs() < 1e-9, "{}", radius_of(&app));
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(
        session.constraint_relations[0].kind,
        crate::SketchConstraint::Radius
    );
    assert_eq!(session.constraint_relations[0].value, Some(5.0));

    // DIAMETER is the same drive under another spelling: it replaces the
    // radius relation and sets r = d / 2.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Diameter, 12.0),
    )
    .expect("DIMCONSTRAINT DIAMETER 12");
    assert!((radius_of(&app) - 6.0).abs() < 1e-9, "{}", radius_of(&app));
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(
        session.constraint_relations[0].kind,
        crate::SketchConstraint::Diameter
    );
    assert_eq!(session.constraint_relations[0].value, Some(12.0));
}

#[test]
fn dimconstraint_radius_refuses_a_line_and_a_non_positive_value() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 5.0),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.not_a_circle")),
        "{error:?}"
    );

    let (mut app2, mut session2) = app_with(Vec::new());
    let outcome = execute(
        &mut app2,
        &mut session2,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)]),
    )
    .expect("CIRCLE");
    session2.selection = SelectionSet::from_refs([ref_of(outcome.objects[0].0)]);
    for value in [0.0, -1.0, f64::NAN] {
        let error = execute(
            &mut app2,
            &mut session2,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(SketchDimensionKind::Radius, value),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.radius_invalid")),
            "{error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert!(session.constraint_relations.is_empty());
}

mod feature_edit;

mod feature_suppress;

mod rebuild_chain;
mod rollback;
