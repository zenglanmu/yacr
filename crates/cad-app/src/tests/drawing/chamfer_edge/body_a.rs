#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const BODY_A: u128 = 910;
pub(crate) const BODY_B: u128 = 911;
pub(crate) const LINE_A: u128 = 912;

// ---- fixtures -------------------------------------------------------------
pub(crate) fn body_entity(id: u128, kind: BodyKind, exact: BodyExact) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind,
            exact,
            display: BodyDisplay {
                mesh: display_mesh(),
                edges: Vec::new(),
                tolerance: Some(0.01),
                precision: Precision::Approximate {
                    error_bound: Some(0.01),
                },
                completeness: Completeness::Partial(vec!["test display cache".into()]),
            },
        })),
        draw_order: id as i64,
    }
}
/// A minimal closed display cache (the command never reads it; the row must be
/// a valid body for the database).
pub(crate) fn display_mesh() -> Mesh {
    Mesh {
        vertices: vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}
pub(crate) fn exact_box(id: u128) -> DbEntity {
    body_entity(id, BodyKind::Solid, BodyExact::Exact(Box::new(unit_box())))
}
pub(crate) fn line_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        draw_order: id as i64,
    }
}
pub(crate) fn face(key: &str) -> SubElementId {
    SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    }
}
pub(crate) fn body_ref(id: u128) -> SelectionRef {
    ref_of(id)
}
pub(crate) fn face_ref(id: u128, key: &str) -> SelectionRef {
    SelectionRef {
        sub_element: Some(face(key)),
        ..ref_of(id)
    }
}
/// The chamfered product: a planar box with its top-front edge cut by a 0.2
/// set-back, i.e. the same six faces re-wound around the cut plus one new
/// chamfer face (seven closed, consistently wound faces). Built by re-winding
/// the unit-box fixture so the real tessellator still produces a closed mesh.
pub(crate) fn chamfered_box() -> BrepData {
    let point = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    let a = point(0.0, 0.2, 1.0);
    let b = point(1.0, 0.2, 1.0);
    let c = point(0.0, 0.0, 0.8);
    let d = point(1.0, 0.0, 0.8);
    let mut brep = unit_box();
    let faces = &mut brep.shells[0].faces;
    // Top (+Z), front (-Y), right (+X) and left (-X) are cut back; bottom and
    // back keep their original loops.
    faces[1].loops = vec![line_loop(&[
        a,
        b,
        point(1.0, 1.0, 1.0),
        point(0.0, 1.0, 1.0),
    ])];
    faces[2].loops = vec![line_loop(&[
        point(0.0, 0.0, 0.0),
        point(1.0, 0.0, 0.0),
        d,
        c,
    ])];
    faces[3].loops = vec![line_loop(&[
        point(1.0, 0.0, 0.0),
        point(1.0, 1.0, 0.0),
        point(1.0, 1.0, 1.0),
        b,
        d,
    ])];
    faces[5].loops = vec![line_loop(&[
        point(0.0, 1.0, 0.0),
        point(0.0, 0.0, 0.0),
        c,
        a,
        point(0.0, 1.0, 1.0),
    ])];
    let mut chamfer = faces[5].clone();
    chamfer.id = 6;
    chamfer.surface = BrepSurface::Plane {
        origin: a,
        normal: point(
            0.0,
            -std::f64::consts::FRAC_1_SQRT_2,
            std::f64::consts::FRAC_1_SQRT_2,
        ),
        u_dir: point(1.0, 0.0, 0.0),
    };
    // Opposite traversal of the top (A→B), front (D→C), left (C→A) and right
    // (B→D) neighbours, which is what keeps every shared edge manifold.
    chamfer.loops = vec![line_loop(&[b, a, c, d])];
    faces.push(chamfer);
    brep
}
/// One closed polyline loop over the given cycle (the cycle is stored once; the
/// closing edge is implicit).
pub(crate) fn line_loop(points: &[Point3]) -> BrepLoop {
    let edges = (0..points.len())
        .map(|index| BrepCurve::Line {
            start: points[index],
            end: points[(index + 1) % points.len()],
        })
        .collect();
    BrepLoop { edges }
}
pub(crate) fn unit_box_faces() -> usize {
    unit_box().shells[0].faces.len()
}
pub(crate) fn stored_brep(app: &Application, id: u128) -> BrepData {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the body exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {id} is not a body");
    };
    body.exact_brep().expect("the body is exact").clone()
}
pub(crate) fn app_with_bodies(bodies: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for body in bodies {
        builder.insert_entity(body).unwrap();
    }
    // A paper layout exists so the paper-space refusal fixture is a valid row.
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

// ---- the fake modeler -----------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChamferCall {
    selector: Point3,
    pub(crate) distance: f64,
    pub(crate) second: Option<f64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    Chamfered,
    /// The kernel's own capability answer, passed through unchanged.
    Unsupported(&'static str),
    Failed,
}
pub(crate) struct FakeChamferModeler {
    answer: Answer,
    calls: Arc<Mutex<Vec<ChamferCall>>>,
}
impl SolidModeler for FakeChamferModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-chamfer".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["chamfer".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
            mass_properties: false,
            chamfer: true,
            offset_face: false,
            extrude_profile: false,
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
        let SolidOperation::Chamfer {
            selector,
            distance,
            second,
            ..
        } = request.operation
        else {
            panic!("CHAMFEREDGE must send a Chamfer operation");
        };
        self.calls.lock().expect("call log").push(ChamferCall {
            selector: selector.point(),
            distance,
            second,
        });
        let outcome = match self.answer {
            Answer::Chamfered => SolidOutcome::Success(SolidProduct::Body {
                brep: chamfered_box(),
                diagnostics: Vec::new(),
            }),
            Answer::Unsupported(code) => SolidOutcome::Unsupported {
                reason: SolidUnsupportedReason {
                    code,
                    operation: request.operation.family(),
                    detail: "the fake kernel declines".into(),
                },
            },
            Answer::Failed => SolidOutcome::Failed {
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "solid.kernel_failed".into(),
                    message: "the fake kernel produced nothing".into(),
                }],
            },
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}
pub(crate) fn with_modeler(app: &mut Application, answer: Answer) -> Arc<Mutex<Vec<ChamferCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeChamferModeler {
        answer,
        calls: calls.clone(),
    })));
    calls
}
pub(crate) fn set_distances(session: &mut SessionState, a: f64, b: f64) {
    session
        .set_tool_parameter(ToolParameter::ChamferDistanceA, ToolValue::Number(a))
        .expect("A is a legal parameter value");
    session
        .set_tool_parameter(ToolParameter::ChamferDistanceB, ToolValue::Number(b))
        .expect("B is a legal parameter value");
}
pub(crate) fn chamfer_command(body: SelectionRef, seed: Point3) -> (CommandId, CommandPayload) {
    (
        CommandId::Extended(ExtendedCommandId::ChamferEdge),
        CommandPayload::SolidEdgeSeed { body, seed },
    )
}
pub(crate) fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}
pub(crate) fn assert_wrote_nothing(app: &Application, before: Revision) {
    assert_eq!(revision(app), before, "a refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)), "a refusal records no undo");
}

// ---- apply ----------------------------------------------------------------
#[test]
pub(crate) fn chamfer_edge_applies_in_place_with_one_transaction_and_one_undo() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let calls = with_modeler(&mut app, Answer::Chamfered);
    set_distances(&mut session, 0.5, 0.5);
    let before_revision = revision(&app);
    let before_brep = stored_brep(&app, BODY_A);
    let seed = p(0.5, 0.0, 1.0);

    let (id, payload) = chamfer_command(body_ref(BODY_A), seed);
    let outcome = execute(&mut app, &mut session, id, payload).expect("the edge is chamfered");

    assert_eq!(outcome.objects, vec![ObjectId(BODY_A)]);
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "exactly one revision bump"
    );
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        1,
        "exactly one undo entry"
    );

    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].selector, seed,
        "the kernel gets the pick hit point"
    );
    assert_eq!(calls[0].distance, 0.5);
    assert_eq!(
        calls[0].second, None,
        "equal distances are the symmetric form"
    );
    drop(calls);

    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(BODY_A))
        .expect("the row is still there");
    assert_eq!(
        entity.object.type_key, "AcDb3dSolid",
        "the type key is kept"
    );
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("the row is still a body");
    };
    assert_eq!(
        body.exact_brep().unwrap().shells[0].faces.len(),
        unit_box_faces() + 1,
        "one extra face"
    );

    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "chamferedge.applied")
        .expect("the success names the two distances and the seed");
    assert!(
        applied.message.contains("A=0.5, B=0.5"),
        "{}",
        applied.message
    );
    assert!(
        applied.message.contains("(0.5, 0, 1)"),
        "{}",
        applied.message
    );
    assert!(
        !applied.message.contains("edge 3") && !applied.message.contains("face"),
        "the seam returns only the product body, so no edge identity may be claimed: {}",
        applied.message
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        stored_brep(&app, BODY_A),
        before_brep,
        "one undo restores the exact original B-rep"
    );
}
