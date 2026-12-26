//! `HOLE FACE <diameter> <depth|THROUGH>` selected-planar-face contracts.
//!
//! A fake modeler records the `ExtrudeProfile`, `Transform` and `Boolean
//! Subtract` requests so the face form is pinned independently of the kernel:
//! the cutter is built in a local frame (circle at the origin, normal +Z,
//! extruded along -Z), mapped through `translation(centroid) * rotation_between
//! ((0, 0, -1), inward)` and subtracted from the target. The real kernel is
//! not linked here.

use super::*;
use cad_domain::{
    BodyExact, BrepCurve, BrepData, BrepPlacement, BrepSurface, Point3, SemanticGeometry,
    Transform3,
};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{app_with, exact_target, line, refusal_text};
use super::hole::{hole_fixture, run_hole, select, stored_shell_id, HoleCall, BODY};
use super::solids::{p, plane_face, unit_box};

const SHIFTED_SHELL: u32 = 7;
const TRANSFORMED_SHELL: u32 = 5;

#[derive(Debug, Clone, PartialEq)]
enum FaceHoleCall {
    Extrude {
        profile: Vec<BrepCurve>,
        direction: Point3,
        distance: f64,
    },
    Transform {
        brep: BrepData,
        transform: Transform3,
    },
    Subtract {
        left: BrepData,
        right: BrepData,
    },
}

struct FakeFaceHoleModeler {
    calls: Arc<Mutex<Vec<FaceHoleCall>>>,
    fail_on_transform: bool,
}

impl SolidModeler for FakeFaceHoleModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-hole-face".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec![
                "extrude.profile".into(),
                "transform".into(),
                "booleans".into(),
            ],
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
        let (call, outcome) = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => (
                FaceHoleCall::Extrude {
                    profile: profile.to_vec(),
                    direction,
                    distance,
                },
                SolidOutcome::Success(SolidProduct::Body {
                    brep: unit_box(),
                    diagnostics: Vec::new(),
                }),
            ),
            SolidOperation::Transform { brep, transform } => {
                let call = FaceHoleCall::Transform {
                    brep: brep.clone(),
                    transform: *transform,
                };
                if self.fail_on_transform {
                    self.calls.lock().unwrap().push(call);
                    return Ok(SolidResult {
                        stamp: request.stamp.clone(),
                        outcome: SolidOutcome::Failed {
                            diagnostics: vec![Diagnostic {
                                object: None,
                                code: "test.transform_failed".into(),
                                message: "the fake transform failed".into(),
                            }],
                        },
                    });
                }
                let mut brep = unit_box();
                brep.shells[0].id = TRANSFORMED_SHELL;
                (
                    call,
                    SolidOutcome::Success(SolidProduct::Body {
                        brep,
                        diagnostics: Vec::new(),
                    }),
                )
            }
            SolidOperation::Boolean { op, left, right } => {
                assert_eq!(op, BooleanOp::Subtract, "HOLE FACE must subtract");
                let mut brep = unit_box();
                brep.shells[0].id = SHIFTED_SHELL;
                (
                    FaceHoleCall::Subtract {
                        left: left.clone(),
                        right: right.clone(),
                    },
                    SolidOutcome::Success(SolidProduct::Body {
                        brep,
                        diagnostics: Vec::new(),
                    }),
                )
            }
            ref other => panic!("HOLE FACE sent an unexpected operation: {other:?}"),
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}

fn face_fixture(
    entities: Vec<DbEntity>,
) -> (Application, SessionState, Arc<Mutex<Vec<FaceHoleCall>>>) {
    face_fixture_with(entities, false)
}

fn face_fixture_with(
    entities: Vec<DbEntity>,
    fail_on_transform: bool,
) -> (Application, SessionState, Arc<Mutex<Vec<FaceHoleCall>>>) {
    let (mut app, session) = app_with(entities);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeFaceHoleModeler {
        calls: calls.clone(),
        fail_on_transform,
    })));
    (app, session, calls)
}

fn face_key(shell: u32, face: u32) -> String {
    format!("brep:face:{shell}/{face}")
}

fn face_of(id: u128, shell: u32, face: u32) -> SelectionRef {
    super::chamfer_edge::face_ref(id, &face_key(shell, face))
}

fn face_hole(diameter: f64, depth: Option<f64>) -> HoleInput {
    HoleInput {
        x: 0.0,
        y: 0.0,
        diameter,
        depth,
        counterbore: None,
        countersink: None,
        center_from_point: false,
        center_from_face: true,
    }
}

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn expect_point(actual: Point3, x: f64, y: f64, z: f64) {
    assert!(
        approx(actual.x, x) && approx(actual.y, y) && approx(actual.z, z),
        "expected ({x}, {y}, {z}), got {actual:?}"
    );
}

fn transform_of(call: &FaceHoleCall) -> Transform3 {
    match call {
        FaceHoleCall::Transform { transform, .. } => *transform,
        other => panic!("expected a Transform call, got {other:?}"),
    }
}

/// Replace the exact B-rep of the unit-box fixture while keeping its display
/// mesh; the face form reads the exact face for selection and the display
/// vertices only for a `THROUGH` projection.
fn with_exact<R>(mut entity: DbEntity, edit: impl FnOnce(&mut BrepData) -> R) -> (DbEntity, R) {
    let result = {
        let SemanticGeometry::Body3d(body) = &mut entity.geometry else {
            panic!("the fixture body is a Body3d");
        };
        let BodyExact::Exact(brep) = &mut body.exact else {
            panic!("the fixture body is exact");
        };
        edit(brep)
    };
    (entity, result)
}

fn top_face_mut(brep: &mut BrepData) -> &mut cad_domain::BrepFace {
    brep.shells[0]
        .faces
        .iter_mut()
        .find(|face| face.id == 1)
        .expect("the unit box has a top face")
}

#[test]
fn hole_face_on_the_top_face_matches_the_explicit_centre_cut() {
    // The explicit-centre form at the top-face centroid (0.5, 0.5).
    let (mut app_old, mut session_old, calls_old) = hole_fixture();
    select(&mut session_old, vec![ref_of(BODY)]);
    run_hole(
        &mut app_old,
        &mut session_old,
        HoleInput {
            x: 0.5,
            y: 0.5,
            diameter: 0.4,
            depth: Some(0.5),
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: false,
        },
    )
    .expect("explicit HOLE");
    let explicit_calls = calls_old.lock().unwrap().clone();
    let HoleCall::Extrude {
        profile: explicit_profile,
        direction: explicit_direction,
        distance: explicit_distance,
    } = &explicit_calls[0]
    else {
        panic!("the explicit first call is the extrusion");
    };
    let BrepCurve::Circle {
        center: explicit_center,
        ..
    } = &explicit_profile[0]
    else {
        panic!("the explicit profile is a circle");
    };

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome =
        run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect("HOLE FACE blind");
    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place, not duplicated"
    );
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "hole.applied"
                && diagnostic.message.contains("face-normal")
                && diagnostic.message.contains("face centroid")
        }),
        "the face success is reported with its centre"
    );

    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "extrude, transform, subtract");
    let FaceHoleCall::Extrude {
        profile,
        direction,
        distance,
    } = &recorded[0]
    else {
        panic!("the first call must be the local extrusion");
    };
    assert_eq!(profile.len(), 1, "one circle profile");
    let BrepCurve::Circle {
        center,
        normal,
        u_dir,
        radius,
    } = &profile[0]
    else {
        panic!("the local profile must be a circle");
    };
    expect_point(*center, 0.0, 0.0, 0.0);
    expect_point(*normal, 0.0, 0.0, 1.0);
    expect_point(*u_dir, 1.0, 0.0, 0.0);
    assert!(approx(*radius, 0.2), "radius is diameter / 2");
    expect_point(*direction, 0.0, 0.0, -1.0);
    assert!(
        approx(*distance, *explicit_distance),
        "the blind depth is the given depth"
    );
    assert!(approx(*explicit_distance, 0.5));
    let FaceHoleCall::Transform { brep, transform } = &recorded[1] else {
        panic!("the second call must be the transform");
    };
    assert_eq!(
        brep,
        &unit_box(),
        "the transform maps the extruded local cutter"
    );
    expect_point(
        transform.apply_point(*center),
        explicit_center.x,
        explicit_center.y,
        explicit_center.z,
    );
    expect_point(
        transform.apply_vector(*direction),
        explicit_direction.x,
        explicit_direction.y,
        explicit_direction.z,
    );
    let FaceHoleCall::Subtract { left, right } = &recorded[2] else {
        panic!("the third call must be the subtract");
    };
    assert_eq!(
        left,
        &unit_box(),
        "the subtract starts from the target body"
    );
    assert_eq!(
        right.shells[0].id, TRANSFORMED_SHELL,
        "the subtract uses the transformed cutter"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
}

#[test]
fn hole_face_ignores_the_xy_placeholders_and_uses_a_vertical_side_face_along_minus_x() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 3)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: f64::NAN,
            y: f64::INFINITY,
            ..face_hole(0.4, Some(0.75))
        },
    )
    .expect("HOLE FACE on the +X side");
    assert!(outcome.diagnostics.iter().any(|d| d.code == "hole.applied"));
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3);
    let FaceHoleCall::Extrude { distance, .. } = &recorded[0] else {
        panic!("the first call must be the extrusion");
    };
    assert!(approx(*distance, 0.75), "the blind depth is used verbatim");
    let transform = transform_of(&recorded[1]);
    expect_point(transform.apply_point(p(0.0, 0.0, 0.0)), 1.0, 0.5, 0.5);
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), -1.0, 0.0, 0.0);
}

fn slanted_face_body() -> DbEntity {
    let b = p(1.0, 0.0, 0.0);
    let e = p(1.0, 1.0, 0.0);
    let f = p(0.0, 1.0, 1.0);
    let c = p(0.0, 0.0, 1.0);
    let slanted = plane_face(4, &[b, e, f, c]);
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.surface = slanted.surface;
        face.loops = slanted.loops;
        face.reversed = false;
    });
    entity
}

#[test]
fn hole_face_on_a_45_degree_face_rotates_the_cutter_and_measures_the_through_depth() {
    let (mut app, mut session, calls) = face_fixture(vec![slanted_face_body()]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    run_hole(&mut app, &mut session, face_hole(0.4, None)).expect("HOLE FACE THROUGH");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    // max projection of the unit-box display vertices is 1/sqrt(2), so
    // distance = max + max(max * 0.25, 1.0) = 1 + 1/sqrt(2).
    let expected_distance = 1.0 + half;
    let FaceHoleCall::Extrude { distance, .. } = &recorded[0] else {
        panic!("the first call must be the extrusion");
    };
    assert!(
        approx(*distance, expected_distance),
        "expected {expected_distance}, got {distance}"
    );
    let transform = transform_of(&recorded[1]);
    expect_point(transform.apply_point(p(0.0, 0.0, 0.0)), 0.5, 0.5, 0.5);
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), -half, 0.0, -half);
}

#[test]
fn hole_face_applies_the_brep_placement_and_the_reversed_face_sense() {
    let (entity, _) = with_exact(exact_target(BODY), |brep| {
        brep.placement = Some(BrepPlacement {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: p(10.0, 2.0, 0.0),
            scale: 1.0,
        });
    });
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect("placed top face");
    let recorded = calls.lock().unwrap().clone();
    let transform = transform_of(&recorded[1]);
    expect_point(transform.apply_point(p(0.0, 0.0, 0.0)), 10.5, 2.5, 1.0);
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), 0.0, 0.0, -1.0);

    let (entity, _) = with_exact(exact_target(BODY), |brep| {
        top_face_mut(brep).reversed = true;
    });
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect("reversed top face");
    let recorded = calls.lock().unwrap().clone();
    let transform = transform_of(&recorded[1]);
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), 0.0, 0.0, 1.0);
}

#[test]
fn hole_face_refuses_bad_selections_before_the_kernel_or_any_write() {
    let line_entity = line(1502, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
    let mut cases: Vec<(&str, Vec<DbEntity>, Vec<SelectionRef>, &str)> = vec![
        (
            "no selection",
            vec![exact_target(BODY)],
            vec![],
            "hole.face_selection",
        ),
        (
            "only a whole body",
            vec![exact_target(BODY)],
            vec![ref_of(BODY)],
            "hole.face_selection",
        ),
        (
            "an edge key",
            vec![exact_target(BODY)],
            vec![super::chamfer_edge::face_ref(
                BODY,
                "mesh:edge-vertices:0:1",
            )],
            "hole.face_selection",
        ),
        (
            "two face refs",
            vec![exact_target(BODY)],
            vec![face_of(BODY, 0, 1), face_of(BODY, 0, 3)],
            "hole.face_selection",
        ),
        (
            "a block-instance path",
            vec![exact_target(BODY)],
            vec![SelectionRef {
                instance: InstancePath(vec![EntityId(9)]),
                ..face_of(BODY, 0, 1)
            }],
            "hole.face_selection",
        ),
        (
            "a foreign-document ref",
            vec![exact_target(BODY)],
            vec![SelectionRef {
                document: DocumentId(2),
                ..face_of(BODY, 0, 1)
            }],
            "hole.face_selection",
        ),
        (
            "a missing face id",
            vec![exact_target(BODY)],
            vec![face_of(BODY, 0, 99)],
            "hole.face_selection",
        ),
        (
            "a missing shell id",
            vec![exact_target(BODY)],
            vec![face_of(BODY, 9, 0)],
            "hole.face_selection",
        ),
        (
            "a malformed key",
            vec![exact_target(BODY)],
            vec![super::chamfer_edge::face_ref(BODY, "brep:face:0")],
            "hole.face_selection",
        ),
        (
            "a non-body entity",
            vec![exact_target(BODY), line_entity],
            vec![super::chamfer_edge::face_ref(1502, "brep:face:0/0")],
            "hole.face_selection",
        ),
        (
            "a cylinder face",
            vec![cylinder_face_body()],
            vec![face_of(BODY, 0, 1)],
            "hole.face_plane",
        ),
        (
            "a face with no loops",
            vec![empty_face_body()],
            vec![face_of(BODY, 0, 1)],
            "hole.face_empty",
        ),
    ];
    for (label, entities, refs, code) in cases.drain(..) {
        let (mut app, mut session, calls) = face_fixture(entities);
        select(&mut session, refs);
        let before = revision(&app);
        let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err(label);
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{label}: {text}");
        assert_eq!(revision(&app), before, "{label}: no revision");
        assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
        assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
    }

    // A paper-space body cannot supply a model-space face.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(0),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let mut paper = exact_target(BODY);
    paper.space = SpaceId::Paper(cad_domain::LayoutId(0));
    builder.insert_entity(paper).unwrap();
    let (mut app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5)))
        .expect_err("a paper-space body");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_selection"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

fn cylinder_face_body() -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), |brep| {
        top_face_mut(brep).surface = BrepSurface::Cylinder {
            origin: p(0.5, 0.5, 0.0),
            axis: p(0.0, 0.0, 1.0),
            ref_dir: p(1.0, 0.0, 0.0),
            radius: 0.5,
        };
    });
    entity
}

fn empty_face_body() -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), |brep| {
        top_face_mut(brep).loops.clear();
    });
    entity
}

fn with_display_mesh(mut entity: DbEntity, edit: impl FnOnce(&mut cad_domain::Mesh)) -> DbEntity {
    let SemanticGeometry::Body3d(body) = &mut entity.geometry else {
        panic!("the fixture body is a Body3d");
    };
    edit(&mut body.display.mesh);
    entity
}

#[test]
fn hole_face_refuses_bad_payload_combinations_and_features_before_the_kernel() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let cases = [
        (
            HoleInput {
                center_from_point: true,
                ..face_hole(0.4, Some(0.5))
            },
            "hole.invalid_payload",
        ),
        (
            HoleInput {
                counterbore: Some(HoleCounterbore {
                    diameter: 0.8,
                    depth: 0.2,
                }),
                ..face_hole(0.4, Some(0.5))
            },
            "hole.face_feature",
        ),
        (
            HoleInput {
                countersink: Some(HoleCountersink {
                    diameter: 0.8,
                    angle: 90.0,
                }),
                ..face_hole(0.4, Some(0.5))
            },
            "hole.face_feature",
        ),
        (face_hole(0.0, Some(0.5)), "hole.diameter"),
        (face_hole(f64::NAN, Some(0.5)), "hole.diameter"),
        (face_hole(0.4, Some(0.0)), "hole.depth"),
        (
            face_hole(0.4, Some(cad_kernel_adapter::MAX_EXTRUDE_DISTANCE + 1.0)),
            "hole.depth",
        ),
        (face_hole(0.4, Some(f64::NAN)), "hole.depth"),
    ];
    for (input, code) in cases {
        let error = run_hole(&mut app, &mut session, input).expect_err(code);
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{text}");
        if code == "hole.face_feature" {
            assert_eq!(
                text,
                "hole.face_feature: the face form of HOLE does not take CBORE or CSINK"
            );
        }
    }
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_through_refuses_non_positive_or_too_large_a_projection_before_the_kernel() {
    // The display vertices are world coordinates: a vertex far below the top
    // face makes the through distance exceed MAX_EXTRUDE_DISTANCE.
    let far = with_display_mesh(exact_target(BODY), |mesh| {
        mesh.vertices[0].z = -900_000.0;
    });
    let (mut app_far, mut session_far, calls_far) = face_fixture(vec![far]);
    select(&mut session_far, vec![face_of(BODY, 0, 1)]);
    let before_far = revision(&app_far);
    let error = run_hole(&mut app_far, &mut session_far, face_hole(0.4, None))
        .expect_err("too-large through distance");
    assert!(refusal_text(error).starts_with("hole.distance_invalid"));
    assert_eq!(revision(&app_far), before_far, "no revision");
    assert!(!app_far.can_undo(&DocumentId(1)));
    assert!(calls_far.lock().unwrap().is_empty(), "no kernel call");

    // All vertices above the top face project negatively onto the inward normal.
    let above = with_display_mesh(exact_target(BODY), |mesh| {
        for vertex in &mut mesh.vertices {
            vertex.z = 5.0;
        }
    });
    let (mut app_above, mut session_above, calls_above) = face_fixture(vec![above]);
    select(&mut session_above, vec![face_of(BODY, 0, 1)]);
    let before_above = revision(&app_above);
    let error = run_hole(&mut app_above, &mut session_above, face_hole(0.4, None))
        .expect_err("negative projection");
    assert!(refusal_text(error).starts_with("hole.distance_invalid"));
    assert_eq!(revision(&app_above), before_above, "no revision");
    assert!(!app_above.can_undo(&DocumentId(1)));
    assert!(calls_above.lock().unwrap().is_empty(), "no kernel call");

    // No display vertices at all is also a distance refusal.
    let empty = with_display_mesh(exact_target(BODY), |mesh| *mesh = Default::default());
    let (mut app_empty, mut session_empty, calls_empty) = face_fixture(vec![empty]);
    select(&mut session_empty, vec![face_of(BODY, 0, 1)]);
    let before_empty = revision(&app_empty);
    let error = run_hole(&mut app_empty, &mut session_empty, face_hole(0.4, None))
        .expect_err("no display vertices");
    assert!(refusal_text(error).starts_with("hole.distance_invalid"));
    assert_eq!(revision(&app_empty), before_empty, "no revision");
    assert!(!app_empty.can_undo(&DocumentId(1)));
    assert!(calls_empty.lock().unwrap().is_empty(), "no kernel call");
}

#[test]
fn hole_face_is_refused_without_a_modeler_busy_or_in_viewer_mode() {
    let (mut app, mut session) = app_with(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error =
        run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err("no modeler");
    assert!(refusal_text(error).starts_with("unsupported-runtime: solid-modeler"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let release = Arc::new(AtomicBool::new(false));
    let operands: Vec<crate::tasks::SolidBooleanOperand> = {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let entity = drawing.entity(EntityId(BODY)).expect("body").clone();
        vec![crate::tasks::SolidBooleanOperand {
            id: entity.id,
            revision: entity.object.revision,
            brep: unit_box(),
            snapshot: entity,
        }]
    };
    let plan = crate::tasks::SolidBooleanPlan {
        document: DocumentId(1),
        op: BooleanOp::Union,
        layer: LayerId(0),
        space: SpaceId::Model,
        draw_order: 0,
        operands,
    };
    app.start_solid_boolean(
        plan,
        Arc::new(super::chamfer_edge::BlockingBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("start a blocking boolean");
    let before = revision(&app);
    let error =
        run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err("kernel busy");
    assert!(refusal_text(error).starts_with("hole.kernel_busy:"));
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(revision(&app), before);
    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err("Viewer");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_kernel_failure_maps_to_the_stable_refusal_and_writes_nothing() {
    let (mut app, mut session, calls) = face_fixture_with(vec![exact_target(BODY)], true);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5)))
        .expect_err("the transform fails");
    assert!(
        refusal_text(error).starts_with("solid.kernel_failed"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(stored_shell_id(&app), 0, "no result was committed");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded.len(),
        2,
        "extrude then the failed transform; no subtract"
    );
    assert!(matches!(recorded[0], FaceHoleCall::Extrude { .. }));
    assert!(matches!(recorded[1], FaceHoleCall::Transform { .. }));
}
