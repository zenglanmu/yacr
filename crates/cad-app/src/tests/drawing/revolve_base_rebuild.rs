//! Applied-history rebuild with a `REVOLVE` base feature (fake modeler).
//!
//! `FEATUREEDIT` on the angle and `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/
//! `FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` all replay the
//! recorded revolve base (profile rows plus an optional construction-axis LINE
//! plus the angle) and the downstream `BooleanSubtract`/`Shell` rows. The fake
//! modeler answers every operation with the unit box and logs the request, so
//! the command/rebuild layer is pinned independently of the kernel; the real
//! revolution is exercised by `cad-cli-tools/tests/solid_revolve_rebuild.rs`.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, EntityRenderAttributes, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, refusal_text, TARGET_BODY};
use super::solids::{p, unit_box};

const PROFILE_A: u128 = 2301;
const PROFILE_B: u128 = 2302;
const PROFILE_C: u128 = 2303;
const PROFILE_D: u128 = 2304;
const AXIS: u128 = 2310;

#[derive(Debug, Clone, PartialEq)]
enum RebuildCall {
    Revolve {
        profile: Vec<cad_domain::BrepCurve>,
        origin: Point3,
        axis: Point3,
        angle: f64,
    },
    Extrude {
        curves: usize,
        distance: f64,
        direction: Point3,
    },
    Subtract,
    Primitive,
}

struct FakeRevolveRebuildModeler {
    calls: Arc<Mutex<Vec<RebuildCall>>>,
}

impl SolidModeler for FakeRevolveRebuildModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-revolve-rebuild".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec![
                "revolve.profile".into(),
                "extrude.profile".into(),
                "booleans".into(),
                "primitives.box".into(),
            ],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            revolve_profile: true,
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
            SolidOperation::RevolveProfile {
                profile,
                origin,
                axis,
                angle,
            } => RebuildCall::Revolve {
                profile: profile.to_vec(),
                origin,
                axis,
                angle,
            },
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => RebuildCall::Extrude {
                curves: profile.len(),
                direction,
                distance,
            },
            SolidOperation::Boolean { op, .. } => {
                assert_eq!(op, BooleanOp::Subtract, "the rebuild must subtract");
                RebuildCall::Subtract
            }
            SolidOperation::Primitive { .. } => RebuildCall::Primitive,
            ref other => panic!("unexpected rebuild operation: {other:?}"),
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

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

/// A 2 × 3 rectangle at `z`, as four LINE rows.
fn rectangle_lines(z: f64) -> Vec<DbEntity> {
    vec![
        line(PROFILE_A, p(0.0, 0.0, z), p(2.0, 0.0, z)),
        line(PROFILE_B, p(2.0, 0.0, z), p(2.0, 3.0, z)),
        line(PROFILE_C, p(2.0, 3.0, z), p(0.0, 3.0, z)),
        line(PROFILE_D, p(0.0, 3.0, z), p(0.0, 0.0, z)),
    ]
}

/// The rectangle plus the construction axis LINE (x = 0, along Y) and the
/// existing target body used by seeded chains.
fn app_entities() -> Vec<DbEntity> {
    let mut entities = rectangle_lines(0.0);
    entities.push(line(AXIS, p(0.0, 0.0, 0.0), p(0.0, 3.0, 0.0)));
    entities.push(exact_target(TARGET_BODY));
    entities
}

fn app_with(entities: Vec<DbEntity>, construction: &[u128]) -> (Application, SessionState) {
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
    for id in construction {
        builder
            .set_entity_render_attributes(
                EntityId(*id),
                EntityRenderAttributes {
                    construction: true,
                    ..EntityRenderAttributes::default()
                },
            )
            .unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn with_modeler(app: &mut Application) -> Arc<Mutex<Vec<RebuildCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeRevolveRebuildModeler {
        calls: calls.clone(),
    })));
    calls
}

fn profile_inputs(include_axis: bool) -> Vec<EntityId> {
    let mut ids = [PROFILE_A, PROFILE_B, PROFILE_C, PROFILE_D]
        .into_iter()
        .map(EntityId)
        .collect::<Vec<_>>();
    if include_axis {
        ids.push(EntityId(AXIS));
    }
    ids
}

fn profile_refs(include_axis: bool) -> Vec<SelectionRef> {
    let mut refs = [PROFILE_A, PROFILE_B, PROFILE_C, PROFILE_D]
        .into_iter()
        .map(ref_of)
        .collect::<Vec<_>>();
    if include_axis {
        refs.push(ref_of(AXIS));
    }
    refs
}

fn row(
    order: u32,
    operation: FeatureOperation,
    inputs: Vec<EntityId>,
    value: Option<f64>,
) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation,
        target: EntityId(TARGET_BODY),
        inputs,
        value,
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
}

fn shell_row(order: u32, opening: Option<&str>) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation: FeatureOperation::Shell,
        target: EntityId(TARGET_BODY),
        inputs: Vec::new(),
        value: Some(0.1),
        suppressed: false,
        symmetric: false,
        opening: opening.map(str::to_owned),
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
}

fn seeded_chain(include_axis: bool) -> (Application, SessionState, Arc<Mutex<Vec<RebuildCall>>>) {
    let (mut app, mut session) = app_with(app_entities(), &[AXIS]);
    let calls = with_modeler(&mut app);
    session.feature_history = vec![
        row(
            0,
            FeatureOperation::Revolve,
            profile_inputs(include_axis),
            Some(360.0),
        ),
        row(
            1,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
    ];
    (app, session, calls)
}

fn body_geometry(app: &Application, id: EntityId) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("the target body exists")
        .geometry
        .clone()
}

fn transparency(app: &Application, id: EntityId) -> cad_domain::EntityTransparency {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(id)
        .attributes
        .transparency
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0)
}

fn run_edit(
    app: &mut Application,
    session: &mut SessionState,
    order: u32,
    value: f64,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
}

fn run_toggle(
    app: &mut Application,
    session: &mut SessionState,
    suppress: bool,
    order: u32,
) -> CadResult<CommandOutcome> {
    let id = if suppress {
        CommandId::FeatureSuppress
    } else {
        CommandId::FeatureUnsuppress
    };
    execute(
        app,
        session,
        id,
        CommandPayload::FeatureToggle {
            order,
            suppressed: suppress,
        },
    )
}

#[test]
fn revolve_command_records_the_inputs_and_edit_rebuilds_the_new_angle() {
    let (mut app, mut session) = app_with(app_entities(), &[AXIS]);
    let calls = with_modeler(&mut app);
    session
        .set_tool_parameter(ToolParameter::RevolveAngle, ToolValue::Number(360.0))
        .expect("a legal angle");
    // The construction line overrides the axis parameter, even an invalid code.
    session.force_tool_parameter(ToolParameter::RevolveAxis, ToolValue::Number(9.0));
    let before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Revolve),
        CommandPayload::ProfileRefs(profile_refs(true)),
    )
    .expect("the construction-line axis revolves");
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    let body = EntityId(outcome.objects[0].0);
    assert_eq!(session.feature_history.len(), 1, "one applied feature");
    let stored = &session.feature_history[0];
    assert_eq!(stored.operation, FeatureOperation::Revolve);
    assert_eq!(stored.target, body);
    assert_eq!(
        stored.inputs,
        profile_inputs(true),
        "four profile lines plus the construction axis"
    );
    assert_eq!(stored.value, Some(360.0), "the angle is recorded");
    assert!(!stored.symmetric);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        match &calls[0] {
            RebuildCall::Revolve {
                profile,
                origin,
                axis,
                angle,
            } => {
                assert_eq!(
                    profile.len(),
                    4,
                    "the construction line is not a profile edge"
                );
                assert_eq!(*origin, p(0.0, 0.0, 0.0));
                assert_eq!(*axis, p(0.0, 1.0, 0.0));
                assert!((*angle - std::f64::consts::TAU).abs() < 1e-12, "{angle}");
            }
            other => panic!("expected the revolve request, got {other:?}"),
        }
    }

    // FEATUREEDIT on the base row replays the recorded inputs at the new angle.
    let before_edit = revision(&app);
    let undo_before = undo_depth(&app);
    let outcome = run_edit(&mut app, &mut session, 0, 180.0).expect("the revolve base edits");
    assert_eq!(revision(&app).0, before_edit.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_eq!(session.feature_history[0].value, Some(180.0));
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2, "the command plus the edit rebuild");
        match &calls[1] {
            RebuildCall::Revolve {
                profile,
                origin,
                axis,
                angle,
            } => {
                assert_eq!(profile.len(), 4);
                assert!(profile
                    .iter()
                    .all(|curve| matches!(curve, cad_domain::BrepCurve::Line { .. })));
                assert_eq!(*origin, p(0.0, 0.0, 0.0));
                assert_eq!(*axis, p(0.0, 1.0, 0.0));
                assert!(
                    (*angle - std::f64::consts::PI).abs() < 1e-12,
                    "180 degrees is a half turn, got {angle}"
                );
            }
            other => panic!("expected the revolve rebuild, got {other:?}"),
        }
    }
}

#[test]
fn editing_a_revolve_base_validates_the_angle_before_the_kernel() {
    for bad in [0.0, -1.0, 360.1, f64::NAN, f64::INFINITY] {
        let (mut app, mut session, calls) = seeded_chain(true);
        let before = revision(&app);
        let error =
            run_edit(&mut app, &mut session, 0, bad).expect_err("an out-of-range angle is refused");
        let text = refusal_text(error);
        assert!(text.starts_with("revolve.angle_invalid:"), "{bad}: {text}");
        assert_eq!(revision(&app), before, "{bad} must not write");
        assert!(calls.lock().unwrap().is_empty(), "{bad}: no modeler call");
        assert_eq!(
            session.feature_history[0].value,
            Some(360.0),
            "{bad} keeps the recorded angle"
        );
    }

    // A symmetric revolve row has no defined geometry and is refused by name.
    let (mut app, mut session, calls) = seeded_chain(true);
    session.feature_history[0].symmetric = true;
    let error =
        run_edit(&mut app, &mut session, 0, 180.0).expect_err("a symmetric revolve row is refused");
    let text = refusal_text(error);
    assert!(
        text.starts_with("feature.rebuild_value:"),
        "the symmetric refusal names feature.rebuild_value, got {text}"
    );
    assert!(
        text.contains("revolve base row cannot be symmetric"),
        "{text}"
    );
    assert!(calls.lock().unwrap().is_empty());

    // A base row without a recorded angle refuses before the kernel too.
    let (mut app, mut session, calls) = seeded_chain(true);
    session.feature_history[0].value = None;
    let error =
        run_edit(&mut app, &mut session, 1, 3.0).expect_err("a missing revolve angle is refused");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.rebuild_value:"), "{text}");
    assert!(text.contains("the revolve row has no angle"), "{text}");
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn a_chain_without_a_base_or_a_sweep_base_without_settings_refuses_by_name() {
    // A sweep base row from an old archive carries no twist settings and
    // refuses before any modeler call instead of guessing the twist.
    let (mut app, mut session) = app_with(app_entities(), &[]);
    let calls = with_modeler(&mut app);
    session.feature_history = vec![
        row(
            0,
            FeatureOperation::Sweep,
            vec![EntityId(PROFILE_A)],
            Some(1.0),
        ),
        row(
            1,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
    ];
    let before = revision(&app);
    let error = run_edit(&mut app, &mut session, 1, 3.0)
        .expect_err("a sweep base without settings is refused");
    let text = refusal_text(error);
    assert!(
        text.starts_with("feature.sweep_settings_missing:"),
        "{text}"
    );
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());

    // A chain with no base at all still reports the missing-base error with
    // the extended base list (extrude, revolve, loft or sweep).
    let (mut app, mut session) = app_with(app_entities(), &[]);
    let calls = with_modeler(&mut app);
    session.feature_history = vec![row(
        0,
        FeatureOperation::BooleanSubtract,
        profile_inputs(false),
        Some(2.0),
    )];
    let before = revision(&app);
    let error =
        run_edit(&mut app, &mut session, 0, 3.0).expect_err("a chain with no base is refused");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.rebuild_missing_base:"), "{text}");
    assert!(
        text.contains("no applied extrude, revolve, loft or sweep base"),
        "{text}"
    );
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn suppressing_a_downstream_cut_rebuilds_the_revolve_base_and_unsuppressing_replays_it() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    run_toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert!(session.feature_history[1].suppressed);
    assert!(!session.feature_history[0].suppressed);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "suppressing the cut rebuilds the revolve base only: {calls:?}"
        );
        match &calls[0] {
            RebuildCall::Revolve {
                profile,
                origin,
                axis,
                angle,
            } => {
                assert_eq!(profile.len(), 4, "the axis stays out of the profile");
                assert_eq!(*origin, p(0.0, 0.0, 0.0));
                assert_eq!(*axis, p(0.0, 1.0, 0.0));
                assert!((*angle - std::f64::consts::TAU).abs() < 1e-12, "{angle}");
            }
            other => panic!("expected the revolve base, got {other:?}"),
        }
    }

    run_toggle(&mut app, &mut session, false, 1).expect("the cut unsuppresses");
    assert!(!session.feature_history[1].suppressed);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::ByLayer
    ));
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            4,
            "unsuppressing replays revolve + cutter + subtract: {calls:?}"
        );
        assert!(
            matches!(&calls[1], RebuildCall::Revolve { .. }),
            "{calls:?}"
        );
        assert!(
            matches!(
                &calls[2],
                RebuildCall::Extrude { curves: 4, distance, .. } if (*distance - 2.0).abs() < 1e-9
            ),
            "{calls:?}"
        );
        assert_eq!(calls[3], RebuildCall::Subtract);
    }
}

#[test]
fn editing_the_revolve_base_keeps_the_downstream_cut() {
    let (mut app, mut session, calls) = seeded_chain(true);
    run_edit(&mut app, &mut session, 0, 90.0).expect("the revolve base edits");
    assert_eq!(session.feature_history[0].value, Some(90.0));
    assert_eq!(
        session.feature_history[1].value,
        Some(2.0),
        "the blind cut depth is preserved"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        3,
        "revolve base + cutter extrude + subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { angle, .. } if (*angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12),
        "{calls:?}"
    );
    assert!(matches!(
        &calls[1],
        RebuildCall::Extrude { curves: 4, distance, .. } if (*distance - 2.0).abs() < 1e-9
    ));
    assert_eq!(calls[2], RebuildCall::Subtract);
}

#[test]
fn suppressing_the_revolve_base_is_display_only_and_releasing_it_replays_the_chain() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);
    let before_geometry = body_geometry(&app, body);

    run_toggle(&mut app, &mut session, true, 0).expect("the base row suppresses");
    assert!(session.feature_history[0].suppressed);
    assert!(
        calls.lock().unwrap().is_empty(),
        "suppressing the base row is display-only"
    );
    assert_eq!(
        body_geometry(&app, body),
        before_geometry,
        "the stored body is not rebuilt"
    );
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));

    run_toggle(&mut app, &mut session, false, 0).expect("the base row unsuppresses");
    assert!(!session.feature_history[0].suppressed);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        3,
        "releasing the base with a downstream row replays the full chain: {calls:?}"
    );
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert!(
        matches!(&calls[1], RebuildCall::Extrude { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[2], RebuildCall::Subtract);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::ByLayer
    ));
}

#[test]
fn suppressing_a_downstream_shell_rebuilds_the_revolve_base() {
    let (mut app, mut session) = app_with(app_entities(), &[AXIS]);
    let calls = with_modeler(&mut app);
    session.feature_history = vec![
        row(
            0,
            FeatureOperation::Revolve,
            profile_inputs(true),
            Some(360.0),
        ),
        shell_row(1, Some("-Y")),
    ];
    run_toggle(&mut app, &mut session, true, 1).expect("the shell suppresses");
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "the suppressed shell rebuilds the revolve base only: {calls:?}"
        );
        assert!(
            matches!(&calls[0], RebuildCall::Revolve { .. }),
            "{calls:?}"
        );
    }
    run_toggle(&mut app, &mut session, false, 1).expect("the shell unsuppresses");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        4,
        "revolve base + cavity primitive + subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[1], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[2], RebuildCall::Primitive);
    assert_eq!(calls[3], RebuildCall::Subtract);
}

#[test]
fn deleting_a_revolve_base_row_removes_the_body_and_deleting_a_cut_rebuilds_the_chain() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);
    let before_revision = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 0 }),
    )
    .expect("the revolve base deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(body)
            .is_none(),
        "the body is deleted"
    );
    assert!(
        session.feature_history.is_empty(),
        "every row for it is gone"
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert!(
        calls.lock().unwrap().is_empty(),
        "deleting the base needs no rebuild"
    );

    let (mut app, mut session, calls) = seeded_chain(true);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect("the downstream cut deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_eq!(session.feature_history.len(), 1, "the cut row is gone");
    assert_eq!(session.feature_history[0].order, 0);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1, "only the revolve base reran: {calls:?}");
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
}

#[test]
fn reordering_downstream_rows_on_a_revolve_chain_replays_the_chain() {
    let (mut app, mut session) = app_with(app_entities(), &[AXIS]);
    let calls = with_modeler(&mut app);
    session.feature_history = vec![
        row(
            0,
            FeatureOperation::Revolve,
            profile_inputs(true),
            Some(360.0),
        ),
        row(
            1,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
        shell_row(2, None),
    ];
    let base = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 0,
            new_order: 1,
        }),
    )
    .expect_err("the revolve base is the chain anchor");
    let text = refusal_text(base);
    assert!(text.starts_with("feature.reorder_base:"), "{text}");
    assert!(
        text.contains("base extrude, revolve, loft or sweep row"),
        "{text}"
    );
    assert!(calls.lock().unwrap().is_empty());

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 1,
            new_order: 2,
        }),
    )
    .expect("the two downstream rows swap");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.reordered"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(session.feature_history[1].order, 2);
    assert_eq!(session.feature_history[2].order, 1);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        5,
        "revolve + shell cavity/subtract + cutter/subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[1], RebuildCall::Primitive);
    assert_eq!(calls[2], RebuildCall::Subtract);
    assert!(
        matches!(&calls[3], RebuildCall::Extrude { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[4], RebuildCall::Subtract);
}

#[test]
fn rollback_and_rollforward_replay_the_revolve_base_chain() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);

    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("roll back to the revolve base");
    assert_eq!(
        session.feature_rollback,
        vec![crate::FeatureRollbackMark {
            target: body,
            order: 0
        }]
    );
    let first = calls.lock().unwrap().clone();
    assert_eq!(first.len(), 1, "only the revolve base ran: {first:?}");
    assert!(
        matches!(&first[0], RebuildCall::Revolve { .. }),
        "{first:?}"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("roll forward");
    assert!(session.feature_rollback.is_empty());
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        4,
        "revolve base + cutter extrude + subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[1], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert!(
        matches!(&calls[2], RebuildCall::Extrude { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[3], RebuildCall::Subtract);
}

#[test]
fn rollback_refuses_a_marker_before_a_revolve_base() {
    let mut entities = app_entities();
    entities.push(exact_target(TARGET_BODY + 1));
    let (mut app, mut session) = app_with(entities, &[AXIS]);
    let calls = with_modeler(&mut app);
    // Target B (TARGET_BODY) has an extrude base at order 0; target A
    // (TARGET_BODY + 1) revolves at order 5. Marker 3 sits between them.
    let mut rows = vec![
        row(
            0,
            FeatureOperation::Extrude,
            profile_inputs(false),
            Some(5.0),
        ),
        row(
            3,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
        row(
            5,
            FeatureOperation::Revolve,
            profile_inputs(true),
            Some(360.0),
        ),
        row(
            6,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
    ];
    rows[2].target = EntityId(TARGET_BODY + 1);
    rows[3].target = EntityId(TARGET_BODY + 1);
    session.feature_history = rows;
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(3),
    )
    .expect_err("target A's revolve base starts at order 5");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.rollback_before_base:"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}
