//! `REVOLVE` command contracts.
//!
//! A **fake** modeler answers `RevolveProfile` with the unit box, so the command
//! layer (profile validation, construction-line axis identification and plane
//! check, world-axis fallback, one-transaction insert) is pinned independently of
//! the kernel. The real kernel is not linked into `cad-app`: whether solidcore
//! accepts an arbitrary axis origin/direction is NOT VERIFIED by this file.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DrawingDatabaseBuilder, EntityRenderAttributes, Layer};
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::line;
use super::solids::{p, unit_box};

const PROFILE_A: u128 = 1701;
const PROFILE_B: u128 = 1702;
const PROFILE_C: u128 = 1703;
const PROFILE_D: u128 = 1704;
const AXIS: u128 = 1710;
const AXIS_OTHER: u128 = 1711;

#[derive(Debug, Clone, PartialEq)]
struct RevolveCall {
    profile: Vec<cad_domain::BrepCurve>,
    origin: Point3,
    axis: Point3,
    angle: f64,
}

struct FakeRevolveModeler {
    calls: Arc<Mutex<Vec<RevolveCall>>>,
}

impl SolidModeler for FakeRevolveModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-revolve".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["revolve.profile".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: false,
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
        let SolidOperation::RevolveProfile {
            profile,
            origin,
            axis,
            angle,
        } = request.operation
        else {
            panic!("REVOLVE must send a RevolveProfile operation");
        };
        self.calls.lock().unwrap().push(RevolveCall {
            profile: profile.to_vec(),
            origin,
            axis,
            angle,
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

/// A 2 x 10 rectangle at `x0` on the plane `z`, as four LINE rows.
fn rectangle(x0: f64, z: f64) -> Vec<DbEntity> {
    vec![
        line(PROFILE_A, p(x0, 0.0, z), p(x0 + 2.0, 0.0, z)),
        line(PROFILE_B, p(x0 + 2.0, 0.0, z), p(x0 + 2.0, 10.0, z)),
        line(PROFILE_C, p(x0 + 2.0, 10.0, z), p(x0, 10.0, z)),
        line(PROFILE_D, p(x0, 10.0, z), p(x0, 0.0, z)),
    ]
}

fn profile_refs() -> Vec<SelectionRef> {
    [PROFILE_A, PROFILE_B, PROFILE_C, PROFILE_D]
        .into_iter()
        .map(ref_of)
        .collect()
}

fn with_modeler(app: &mut Application) -> Arc<Mutex<Vec<RevolveCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeRevolveModeler {
        calls: calls.clone(),
    })));
    calls
}

fn set_angle(session: &mut SessionState, degrees: f64) {
    session
        .set_tool_parameter(ToolParameter::RevolveAngle, ToolValue::Number(degrees))
        .expect("the angle is a legal stored value");
}

fn set_axis(session: &mut SessionState, code: f64) {
    session
        .set_tool_parameter(ToolParameter::RevolveAxis, ToolValue::Number(code))
        .expect("the axis code is a legal stored number");
}

/// Store an out-of-range axis code the typed channel itself would refuse.
fn force_axis(session: &mut SessionState, code: f64) {
    session.force_tool_parameter(ToolParameter::RevolveAxis, ToolValue::Number(code));
}

fn revolve(
    app: &mut Application,
    session: &mut SessionState,
    refs: Vec<SelectionRef>,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Revolve),
        CommandPayload::ProfileRefs(refs),
    )
}

fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn assert_point(actual: Point3, expected: Point3) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "expected ({}, {}, {}), got ({}, {}, {})",
        expected.x,
        expected.y,
        expected.z,
        actual.x,
        actual.y,
        actual.z
    );
}

fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}

#[test]
fn a_selected_construction_line_is_the_revolve_axis() {
    let mut entities = rectangle(2.0, 0.0);
    entities.push(line(AXIS, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)));
    let (mut app, mut session) = app_with(entities, &[AXIS]);
    let calls = with_modeler(&mut app);
    set_angle(&mut session, 360.0);
    // The construction axis overrides the tool parameter, even an invalid code.
    force_axis(&mut session, 3.0);
    let before = revision(&app);
    let mut refs = profile_refs();
    refs.push(ref_of(AXIS));

    let outcome =
        revolve(&mut app, &mut session, refs).expect("the construction-line axis revolves");

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1, "one undo step");
    assert_eq!(outcome.objects.len(), 1);
    let created = outcome.objects[0];
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing
            .entity(EntityId(created.0))
            .expect("the body row exists")
            .object
            .type_key,
        "AcDb3dSolid"
    );
    for id in [PROFILE_A, PROFILE_B, PROFILE_C, PROFILE_D, AXIS] {
        assert!(drawing.entity(EntityId(id)).is_some(), "row {id} remains");
    }
    assert!(
        drawing
            .entity_render_attributes(EntityId(AXIS))
            .construction,
        "the construction marker stays"
    );

    assert_eq!(session.feature_history.len(), 1, "one applied feature");
    let history = &session.feature_history[0];
    assert_eq!(history.operation, cad_db::FeatureOperation::Revolve);
    assert_eq!(history.target, EntityId(created.0));
    assert_eq!(history.inputs.len(), 5, "four profile edges plus the axis");
    assert_eq!(history.value, Some(360.0));

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0].profile.len(),
            4,
            "the construction line is not part of the profile"
        );
        assert!(
            calls[0].profile.iter().all(|curve| match curve {
                cad_domain::BrepCurve::Line { start, end } => {
                    start.x >= 2.0 - 1e-9 && end.x >= 2.0 - 1e-9
                }
                _ => false,
            }),
            "only the rectangle edges are in the profile"
        );
        assert_point(calls[0].origin, p(0.0, 0.0, 0.0));
        assert_point(calls[0].axis, p(0.0, 1.0, 0.0));
        assert!(
            (calls[0].angle - std::f64::consts::TAU).abs() < 1e-12,
            "360 degrees is one full turn, got {}",
            calls[0].angle
        );
    }

    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "revolve.applied")
        .expect("the success diagnostic");
    assert!(applied.message.contains("360"), "{}", applied.message);
    assert!(
        applied.message.contains("construction line"),
        "{}",
        applied.message
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(created.0)).is_none(),
        "one undo removes the created body"
    );
    assert!(
        drawing.entity(EntityId(AXIS)).is_some(),
        "the axis row stays"
    );
    for id in [PROFILE_A, PROFILE_B, PROFILE_C, PROFILE_D] {
        assert!(
            drawing.entity(EntityId(id)).is_some(),
            "profile row {id} stays"
        );
    }
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_diagonal_construction_line_sets_the_normalized_axis() {
    let mut entities = rectangle(6.0, 0.0);
    entities.push(line(AXIS, p(0.0, 0.0, 0.0), p(5.0, 5.0, 0.0)));
    let (mut app, mut session) = app_with(entities, &[AXIS]);
    let calls = with_modeler(&mut app);
    set_angle(&mut session, 90.0);
    let mut refs = profile_refs();
    refs.push(ref_of(AXIS));

    revolve(&mut app, &mut session, refs).expect("the diagonal axis revolves");

    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_point(calls[0].origin, p(0.0, 0.0, 0.0));
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    assert_point(calls[0].axis, p(diagonal, diagonal, 0.0));
    assert!(
        (calls[0].angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12,
        "90 degrees is a quarter turn, got {}",
        calls[0].angle
    );
}

#[test]
fn a_translated_construction_line_keeps_its_start_as_the_origin() {
    let mut entities = rectangle(2.0, 0.0);
    entities.push(line(AXIS, p(1.0, 2.0, 0.0), p(1.0, 12.0, 0.0)));
    let (mut app, mut session) = app_with(entities, &[AXIS]);
    let calls = with_modeler(&mut app);
    set_angle(&mut session, 180.0);
    let mut refs = profile_refs();
    refs.push(ref_of(AXIS));

    revolve(&mut app, &mut session, refs).expect("the translated axis revolves");

    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_point(calls[0].origin, p(1.0, 2.0, 0.0));
    assert_point(calls[0].axis, p(0.0, 1.0, 0.0));
}

#[test]
fn without_a_construction_line_the_world_axis_parameter_still_decides() {
    for (code, expected) in [
        (0.0, p(1.0, 0.0, 0.0)),
        (1.0, p(0.0, 1.0, 0.0)),
        (2.0, p(0.0, 0.0, 1.0)),
    ] {
        let (mut app, mut session) = app_with(rectangle(2.0, 0.0), &[]);
        let calls = with_modeler(&mut app);
        set_angle(&mut session, 90.0);
        set_axis(&mut session, code);

        revolve(&mut app, &mut session, profile_refs()).expect("the world axis revolves");

        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_point(calls[0].origin, p(0.0, 0.0, 0.0));
        assert_point(calls[0].axis, expected);
        assert!((calls[0].angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }
}

#[test]
fn without_a_construction_line_an_invalid_axis_code_is_still_refused() {
    let (mut app, mut session) = app_with(rectangle(2.0, 0.0), &[]);
    let calls = with_modeler(&mut app);
    set_angle(&mut session, 90.0);
    force_axis(&mut session, 3.0);
    let before = revision(&app);

    let error =
        revolve(&mut app, &mut session, profile_refs()).expect_err("axis code 3 is invalid");
    let text = refusal_text(error);
    assert!(text.starts_with("revolve.axis_invalid:"), "{text}");

    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty(), "no modeler call");
}

#[test]
fn two_construction_lines_are_refused_as_ambiguous() {
    let mut entities = rectangle(2.0, 0.0);
    entities.push(line(AXIS, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)));
    entities.push(line(AXIS_OTHER, p(5.0, 0.0, 0.0), p(5.0, 10.0, 0.0)));
    let (mut app, mut session) = app_with(entities, &[AXIS, AXIS_OTHER]);
    let calls = with_modeler(&mut app);
    set_angle(&mut session, 360.0);
    let before = revision(&app);
    let rows_before = entity_count(&app);
    let mut refs = profile_refs();
    refs.push(ref_of(AXIS));
    refs.push(ref_of(AXIS_OTHER));

    let error = revolve(&mut app, &mut session, refs).expect_err("two axes are ambiguous");
    let text = refusal_text(error);
    assert_eq!(
        text,
        "revolve.axis_ambiguous: select at most one construction line as the revolve axis"
    );

    assert_eq!(revision(&app), before, "no revision bump");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(entity_count(&app), rows_before, "no row was written");
    assert!(calls.lock().unwrap().is_empty(), "no modeler call");
}

#[test]
fn a_construction_line_off_the_profile_plane_is_refused() {
    for (start, end) in [
        (p(0.0, 0.0, 1.0), p(0.0, 10.0, 1.0)),
        (p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.5)),
    ] {
        let mut entities = rectangle(2.0, 0.0);
        entities.push(line(AXIS, start, end));
        let (mut app, mut session) = app_with(entities, &[AXIS]);
        let calls = with_modeler(&mut app);
        set_angle(&mut session, 360.0);
        let before = revision(&app);
        let mut refs = profile_refs();
        refs.push(ref_of(AXIS));

        let error =
            revolve(&mut app, &mut session, refs).expect_err("an off-plane axis is refused");
        let text = refusal_text(error);
        assert_eq!(
            text,
            "revolve.axis_plane: the revolve axis must lie in the profile plane"
        );

        assert_eq!(revision(&app), before, "no revision bump");
        assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
        assert!(calls.lock().unwrap().is_empty(), "no modeler call");
    }
}

#[test]
fn a_zero_length_construction_line_is_an_invalid_axis() {
    let mut entities = rectangle(2.0, 0.0);
    entities.push(line(AXIS, p(1.0, 1.0, 0.0), p(1.0, 1.0, 0.0)));
    let (mut app, mut session) = app_with(entities, &[AXIS]);
    let calls = with_modeler(&mut app);
    set_angle(&mut session, 360.0);
    let before = revision(&app);
    let mut refs = profile_refs();
    refs.push(ref_of(AXIS));

    let error = revolve(&mut app, &mut session, refs).expect_err("a zero-length axis is invalid");
    let text = refusal_text(error);
    assert!(text.starts_with("revolve.axis_invalid:"), "{text}");

    assert_eq!(revision(&app), before, "no revision bump");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    assert!(calls.lock().unwrap().is_empty(), "no modeler call");
}

#[test]
fn a_non_construction_line_is_profile_geometry_not_an_axis() {
    let mut entities = rectangle(2.0, 0.0);
    // The same vertical segment as the axis test, but NOT marked construction.
    entities.push(line(AXIS, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)));
    let (mut app, mut session) = app_with(entities, &[]);
    let calls = with_modeler(&mut app);
    set_angle(&mut session, 360.0);
    let before = revision(&app);
    let mut refs = profile_refs();
    refs.push(ref_of(AXIS));

    let error =
        revolve(&mut app, &mut session, refs).expect_err("an extra open line is not an axis");
    let text = refusal_text(error);
    assert!(
        text.starts_with("extrude.profile_not_closed:"),
        "the old profile rule still refuses the open line, got {text}"
    );

    assert_eq!(revision(&app), before, "no revision bump");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    assert!(calls.lock().unwrap().is_empty(), "no modeler call");
}

#[test]
fn viewer_mode_refuses_revolve_before_any_write() {
    let mut entities = rectangle(2.0, 0.0);
    entities.push(line(AXIS, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)));
    let (mut app, _work_session) = app_with(entities, &[AXIS]);
    let calls = with_modeler(&mut app);
    let mut session = SessionState::new(DocumentId(1), AppMode::Viewer);
    let before = revision(&app);
    let rows_before = entity_count(&app);
    let mut refs = profile_refs();
    refs.push(ref_of(AXIS));

    let error = revolve(&mut app, &mut session, refs).expect_err("REVOLVE is Work-only");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");

    assert_eq!(revision(&app), before, "no revision bump");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(entity_count(&app), rows_before, "no row was written");
    assert!(calls.lock().unwrap().is_empty(), "no modeler call");
}
