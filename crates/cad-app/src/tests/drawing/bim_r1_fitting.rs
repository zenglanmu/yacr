//! R1 fitting contracts: `DUCTFITTING` and `PIPEFITTING`. The exact-solid kernel
//! is replaced by a fake modeler (answering with the shared unit-box B-rep) so
//! validation, profiles, boolean dispatch, the one-revision / one-undo
//! transaction and the declared BIM identity are pinned independently.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue};
use cad_domain::{BrepCurve, Registration};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult, SolidUnsupportedReason,
};
use std::sync::{Arc, Mutex};

use super::solids::unit_box;

/// One recorded modeler request sent by a fitting command.
#[derive(Debug, Clone, PartialEq)]
enum FitCall {
    Extrude {
        direction: Point3,
        distance: f64,
        profile: Vec<BrepCurve>,
    },
    Boolean(BooleanOp),
}

/// What the fake modeler answers a boolean with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoolAnswer {
    Body,
    Unsupported,
    Failed,
}

struct FakeFittingModeler {
    calls: Arc<Mutex<Vec<FitCall>>>,
    answer: BoolAnswer,
}

impl SolidModeler for FakeFittingModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-fitting".into(),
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
            revolve_profile: false,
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
        let outcome = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => {
                self.calls.lock().expect("call log").push(FitCall::Extrude {
                    direction,
                    distance,
                    profile: profile.to_vec(),
                });
                SolidOutcome::Success(SolidProduct::Body {
                    brep: unit_box(),
                    diagnostics: Vec::new(),
                })
            }
            SolidOperation::Boolean { op, .. } => {
                self.calls
                    .lock()
                    .expect("call log")
                    .push(FitCall::Boolean(op));
                match self.answer {
                    BoolAnswer::Body => SolidOutcome::Success(SolidProduct::Body {
                        brep: unit_box(),
                        diagnostics: Vec::new(),
                    }),
                    BoolAnswer::Unsupported => SolidOutcome::Unsupported {
                        reason: SolidUnsupportedReason {
                            code: "solid.unsupported",
                            operation: request.operation.family(),
                            detail: "this fake modeler declines the union".into(),
                        },
                    },
                    BoolAnswer::Failed => SolidOutcome::Failed {
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "solid.empty_result".into(),
                            message: "the fake kernel produced nothing".into(),
                        }],
                    },
                }
            }
            other => panic!("a fitting command must not send {other:?}"),
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn near(value: f64, expected: f64) {
    assert!(
        (value - expected).abs() < 1e-9,
        "expected {expected}, got {value}"
    );
}

fn fitting_app(answer: BoolAnswer) -> (Application, SessionState, Arc<Mutex<Vec<FitCall>>>) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (mut app, session, _) = app_from_builder(builder);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeFittingModeler {
        calls: calls.clone(),
        answer,
    })));
    (app, session, calls)
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map_or(0, |history| history.undo_depth())
}

fn value_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
    let pset = element.psets.iter().find(|s| s.name == set).expect("pset");
    let property = pset
        .properties
        .iter()
        .find(|p| p.name == name)
        .expect("property");
    &property.value
}

fn real_in(element: &BimElement, set: &str, name: &str) -> f64 {
    match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    }
}

fn text_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a str {
    match value_in(element, set, name) {
        BimValue::Text(value) => value.as_str(),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn assert_native_element(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

fn assert_body_row(app: &Application, id: EntityId) {
    let entity = drawing(app).entity(id).expect("solid body row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
}

fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn assert_nothing_written(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let before = revision(app);
    let undo = undo_depth(app);
    let entities = drawing(app).entities().count();
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = refusal_text(error);
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(revision(app), before, "refusal writes nothing");
    assert_eq!(undo_depth(app), undo);
    assert_eq!(drawing(app).entities().count(), entities);
}

fn duct_payload(width: f64, arm: f64, height: f64, corner: Point3) -> CommandPayload {
    let input = DuctFittingInput {
        corner,
        width,
        arm,
        height,
        name: None,
    };
    CommandPayload::Architecture(ArchCommand::DuctFitting(input))
}

fn pipe_payload(diameter: f64, arm: f64, corner: Point3) -> CommandPayload {
    let input = PipeFittingInput {
        corner,
        diameter,
        arm,
        name: None,
    };
    CommandPayload::Architecture(ArchCommand::PipeFitting(input))
}

#[test]
fn duct_fitting_extrudes_an_l_shaped_elbow_once_with_its_identity() {
    let (mut app, mut session, calls) = fitting_app(BoolAnswer::Body);
    let before = revision(&app);
    let payload = duct_payload(0.5, 2.0, 0.4, p(1.0, 2.0, 3.0));
    let outcome =
        execute(&mut app, &mut session, CommandId::DuctFitting, payload).expect("DUCTFITTING");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body_row(&app, id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one extrusion");
        let FitCall::Extrude {
            direction,
            distance,
            profile,
        } = &calls[0]
        else {
            panic!("DUCTFITTING must send one ExtrudeProfile");
        };
        assert_eq!(*direction, p(0.0, 0.0, 1.0));
        near(*distance, 0.4);
        assert_eq!(profile.len(), 6);
        let expected = [
            p(1.0, 2.0, 3.0),
            p(3.0, 2.0, 3.0),
            p(3.0, 2.5, 3.0),
            p(1.5, 2.5, 3.0),
            p(1.5, 4.0, 3.0),
            p(1.0, 4.0, 3.0),
        ];
        for (index, curve) in profile.iter().enumerate() {
            let BrepCurve::Line { start, end } = curve else {
                panic!("the L footprint must be six lines");
            };
            assert_eq!(*start, expected[index]);
            assert_eq!(*end, expected[(index + 1) % expected.len()]);
        }
    }
    let element = drawing(&app)
        .bim_element(id)
        .expect("duct fitting identity");
    assert_native_element(element, "duct_fitting", "DuctFitting 1");
    near(real_in(element, "Dimensions", "Width"), 0.5);
    near(real_in(element, "Dimensions", "Arm"), 2.0);
    near(real_in(element, "Dimensions", "Height"), 0.4);
    near(real_in(element, "Dimensions", "Area"), 1.75);
    near(real_in(element, "Dimensions", "Volume"), 0.7);
    assert_eq!(
        text_in(element, "Identity Data", "Category"),
        "duct_fitting"
    );
    assert_eq!(text_in(element, "Identity Data", "Name"), "DuctFitting 1");
    near(real_in(element, "Identity Data", "CornerX"), 1.0);
    near(real_in(element, "Identity Data", "CornerY"), 2.0);
    near(real_in(element, "Identity Data", "CornerZ"), 3.0);
    let diagnostic = outcome.diagnostics.first().expect("created diagnostic");
    assert_eq!(diagnostic.code, "ductfitting.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn duct_fitting_validates_its_dimensions_name_and_carrier() {
    let (mut app, mut session, _calls) = fitting_app(BoolAnswer::Body);
    let named = execute(
        &mut app,
        &mut session,
        CommandId::DuctFitting,
        CommandPayload::Architecture(ArchCommand::DuctFitting(DuctFittingInput {
            corner: p(0.0, 0.0, 0.0),
            width: 0.5,
            arm: 2.0,
            height: 0.4,
            name: Some("Elbow A".into()),
        })),
    )
    .expect("explicit name");
    let named_id = EntityId(named.objects[0].0);
    assert_eq!(
        drawing(&app)
            .bim_element(named_id)
            .and_then(|element| element.name.as_deref()),
        Some("Elbow A")
    );
    let o = p(0.0, 0.0, 0.0);
    for (payload, marker) in [
        (duct_payload(0.5, 0.5, 0.4, o), "ductfitting.arm"),
        (duct_payload(0.5, 0.25, 0.4, o), "ductfitting.arm"),
        (duct_payload(0.0, 2.0, 0.4, o), "ductfitting.width"),
        (duct_payload(0.5, 2.0, 0.0, o), "ductfitting.height"),
        (
            duct_payload(0.5, 2.0, 0.4, p(f64::NAN, 0.0, 0.0)),
            "ductfitting.point",
        ),
        (CommandPayload::None, "ductfitting.payload"),
    ] {
        assert_nothing_written(
            &mut app,
            &mut session,
            CommandId::DuctFitting,
            payload,
            marker,
        );
    }
    app.set_solid_modeler(None);
    assert_nothing_written(
        &mut app,
        &mut session,
        CommandId::DuctFitting,
        duct_payload(0.5, 2.0, 0.4, o),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn pipe_fitting_unions_two_legs_with_its_identity_and_undo() {
    let (mut app, mut session, calls) = fitting_app(BoolAnswer::Body);
    let before = revision(&app);
    let payload = pipe_payload(0.6, 1.5, p(1.0, 2.0, 3.0));
    let outcome =
        execute(&mut app, &mut session, CommandId::PipeFitting, payload).expect("PIPEFITTING");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body_row(&app, id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 3, "two legs plus one union");
        let legs = [
            (p(1.0, 0.0, 0.0), p(0.0, -1.0, 0.0)),
            (p(0.0, 1.0, 0.0), p(1.0, 0.0, 0.0)),
        ];
        for (index, (direction, u_dir)) in legs.iter().enumerate() {
            let FitCall::Extrude {
                direction: actual,
                distance,
                profile,
            } = &calls[index]
            else {
                panic!("leg {index} must be an ExtrudeProfile");
            };
            assert_eq!(*actual, *direction);
            near(*distance, 1.5);
            assert_eq!(profile.len(), 1);
            let BrepCurve::Circle {
                center,
                normal,
                u_dir: actual_u,
                radius,
            } = &profile[0]
            else {
                panic!("a pipe leg profile is one circle");
            };
            assert_eq!(*center, p(1.0, 2.0, 3.0));
            assert_eq!(*normal, *direction);
            assert_eq!(*actual_u, *u_dir);
            near(*radius, 0.3);
        }
        assert_eq!(calls[2], FitCall::Boolean(BooleanOp::Union));
    }
    let element = drawing(&app)
        .bim_element(id)
        .expect("pipe fitting identity");
    assert_native_element(element, "pipe_fitting", "PipeFitting 1");
    near(real_in(element, "Dimensions", "Diameter"), 0.6);
    near(real_in(element, "Dimensions", "Radius"), 0.3);
    near(real_in(element, "Dimensions", "Arm"), 1.5);
    let expected_legs = 2.0 * std::f64::consts::PI * 0.3 * 0.3 * 1.5;
    near(real_in(element, "Dimensions", "LegVolume"), expected_legs);
    let dimensions = element
        .psets
        .iter()
        .find(|set| set.name == "Dimensions")
        .expect("dimensions pset");
    assert!(
        !dimensions
            .properties
            .iter()
            .any(|property| property.name == "Volume"),
        "LegVolume is the sum of the legs, never the net union volume"
    );
    assert_eq!(
        text_in(element, "Identity Data", "Category"),
        "pipe_fitting"
    );
    assert_eq!(text_in(element, "Identity Data", "Name"), "PipeFitting 1");
    near(real_in(element, "Identity Data", "CornerX"), 1.0);
    near(real_in(element, "Identity Data", "CornerY"), 2.0);
    near(real_in(element, "Identity Data", "CornerZ"), 3.0);
    let diagnostic = outcome.diagnostics.first().expect("created diagnostic");
    assert_eq!(diagnostic.code, "pipefitting.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn pipe_fitting_validates_its_dimensions_name_and_carrier() {
    let (mut app, mut session, _calls) = fitting_app(BoolAnswer::Body);
    let named = execute(
        &mut app,
        &mut session,
        CommandId::PipeFitting,
        CommandPayload::Architecture(ArchCommand::PipeFitting(PipeFittingInput {
            corner: p(0.0, 0.0, 0.0),
            diameter: 1.0,
            arm: 1.0,
            name: Some("Pipe Elbow A".into()),
        })),
    )
    .expect("explicit name");
    let named_id = EntityId(named.objects[0].0);
    assert_eq!(
        drawing(&app)
            .bim_element(named_id)
            .and_then(|element| element.name.as_deref()),
        Some("Pipe Elbow A")
    );
    let o = p(0.0, 0.0, 0.0);
    for (payload, marker) in [
        (pipe_payload(1.0, 0.5, o), "pipefitting.arm"),
        (pipe_payload(1.0, 0.4, o), "pipefitting.arm"),
        (pipe_payload(0.0, 1.0, o), "pipefitting.diameter"),
        (pipe_payload(-1.0, 1.0, o), "pipefitting.diameter"),
        (
            pipe_payload(1.0, 1.0, p(f64::NAN, 0.0, 0.0)),
            "pipefitting.point",
        ),
        (CommandPayload::None, "pipefitting.payload"),
    ] {
        assert_nothing_written(
            &mut app,
            &mut session,
            CommandId::PipeFitting,
            payload,
            marker,
        );
    }
    app.set_solid_modeler(None);
    assert_nothing_written(
        &mut app,
        &mut session,
        CommandId::PipeFitting,
        pipe_payload(1.0, 1.0, o),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn pipe_fitting_propagates_a_refused_union_and_writes_nothing() {
    for (answer, marker, detail) in [
        (
            BoolAnswer::Unsupported,
            "solid.unsupported",
            "this fake modeler declines the union",
        ),
        (
            BoolAnswer::Failed,
            "solid.kernel_failed",
            "the fake kernel produced nothing",
        ),
    ] {
        let (mut app, mut session, calls) = fitting_app(answer);
        let before = revision(&app);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::PipeFitting,
            pipe_payload(0.6, 1.5, p(0.0, 0.0, 0.0)),
        )
        .expect_err("the union is refused");
        let text = refusal_text(error);
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert!(text.contains(detail), "expected `{detail}` in {text}");
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
        assert_eq!(drawing(&app).entities().count(), 0);
        assert!(drawing(&app).bim_elements().is_empty());
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[2], FitCall::Boolean(BooleanOp::Union));
    }
}
