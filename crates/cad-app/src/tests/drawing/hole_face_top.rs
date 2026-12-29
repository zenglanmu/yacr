
pub(crate) const SHIFTED_SHELL: u32 = 7;
pub(crate) const TRANSFORMED_SHELL: u32 = 5;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FaceHoleCall {
    Extrude {
        profile: Vec<BrepCurve>,
        direction: Point3,
        distance: f64,
    },
    Primitive {
        spec: PrimitiveSpec,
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
            SolidOperation::Primitive { spec } => (
                FaceHoleCall::Primitive { spec },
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

pub(crate) fn face_fixture(
    entities: Vec<DbEntity>,
) -> (Application, SessionState, Arc<Mutex<Vec<FaceHoleCall>>>) {
    face_fixture_with(entities, false)
}

pub(crate) fn face_fixture_with(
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

pub(crate) fn face_of(id: u128, shell: u32, face: u32) -> SelectionRef {
    super::chamfer_edge::face_ref(id, &face_key(shell, face))
}

pub(crate) fn face_hole(diameter: f64, depth: Option<f64>) -> HoleInput {
    HoleInput {
        x: 0.0,
        y: 0.0,
        diameter,
        depth,
        counterbore: None,
        countersink: None,
        center_from_point: false,
        center_from_face: true,
        thread_nominal: None,
        thread_standard: None,
    }
}

pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

pub(crate) fn expect_point(actual: Point3, x: f64, y: f64, z: f64) {
    assert!(
        approx(actual.x, x) && approx(actual.y, y) && approx(actual.z, z),
        "expected ({x}, {y}, {z}), got {actual:?}"
    );
}

pub(crate) fn transform_of(call: &FaceHoleCall) -> Transform3 {
    match call {
        FaceHoleCall::Transform { transform, .. } => *transform,
        other => panic!("expected a Transform call, got {other:?}"),
    }
}

/// Replace the exact B-rep of the unit-box fixture while keeping its display
/// mesh; the face form reads the exact face for selection and the display
/// vertices only for a `THROUGH` projection.
pub(crate) fn with_exact<R>(
    mut entity: DbEntity,
    edit: impl FnOnce(&mut BrepData) -> R,
) -> (DbEntity, R) {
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

pub(crate) fn top_face_mut(brep: &mut BrepData) -> &mut cad_domain::BrepFace {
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
            thread_nominal: None,
            thread_standard: None,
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

pub(crate) fn slanted_face_body() -> DbEntity {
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
