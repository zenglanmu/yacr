#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    Body,
    Unsupported,
    Failed,
    /// A body whose exact B-rep the tessellator cannot evaluate: it answers
    /// `TessellationOutcome::Unsupported` (a structured reason, **no**
    /// diagnostics), which the handler must report as `code: detail`.
    Untessellatable,
}
pub(crate) struct FakeModeler {
    answer: Answer,
    specs: Arc<Mutex<Vec<PrimitiveSpec>>>,
}
impl SolidModeler for FakeModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.fake-solid".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["primitives.box".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
            booleans: false,
            mass_properties: false,
            chamfer: false,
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
        let SolidOperation::Primitive { spec } = request.operation else {
            panic!("a primitive command must send a Primitive operation");
        };
        self.specs.lock().expect("spec log").push(spec);
        let outcome = match self.answer {
            Answer::Body => SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
            Answer::Unsupported => SolidOutcome::Unsupported {
                reason: SolidUnsupportedReason {
                    code: "solid.unsupported",
                    operation: request.operation.family(),
                    detail: "this fake modeler declines".into(),
                },
            },
            Answer::Untessellatable => SolidOutcome::Success(SolidProduct::Body {
                brep: unsupported_surface_body(),
                diagnostics: Vec::new(),
            }),
            Answer::Failed => SolidOutcome::Failed {
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "solid.empty_result".into(),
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
pub(crate) fn app_with_modeler(
    answer: Answer,
) -> (Application, SessionState, Arc<Mutex<Vec<PrimitiveSpec>>>) {
    let (mut app, session) = application_with_document();
    let specs = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeModeler {
        answer,
        specs: specs.clone(),
    })));
    (app, session, specs)
}
pub(crate) fn solid_command(ext: ExtendedCommandId, points: Vec<Point3>) -> Command {
    command(CommandId::Extended(ext), CommandPayload::Points(points))
}
pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
/// The stable `InvalidInput` text, or a panic naming the wrong variant.
pub(crate) fn invalid_input(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count()
}

// ---- the fixture B-rep ----------------------------------------------------
pub(crate) fn vsub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}
pub(crate) fn vcross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
pub(crate) fn vlen(v: Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}
pub(crate) fn unit(v: Point3) -> Point3 {
    let length = vlen(v);
    if length > 1e-12 {
        p(v.x / length, v.y / length, v.z / length)
    } else {
        p(0.0, 0.0, 0.0)
    }
}
/// One planar face from an outward-wound vertex cycle.
pub(crate) fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let u_dir = cycle
        .iter()
        .map(|corner| unit(vsub(*corner, origin)))
        .find(|direction| vlen(*direction) > 0.0)
        .unwrap_or(p(1.0, 0.0, 0.0));
    let normal = unit(vcross(vsub(cycle[1], origin), vsub(cycle[2], origin)));
    let edges = (0..cycle.len())
        .map(|i| BrepCurve::Line {
            start: cycle[i],
            end: cycle[(i + 1) % cycle.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    }
}
/// A closed planar unit box `[0,1]³`: the minimal body the real tessellator
/// turns into a complete facet set (no missing faces, no open edges).
pub(crate) fn unit_box() -> BrepData {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(0.0, 0.0, 1.0),
        p(1.0, 0.0, 1.0),
        p(1.0, 1.0, 1.0),
        p(0.0, 1.0, 1.0),
    ];
    // Outward-wound cycles: -Z, +Z, -Y, +X, +Y, -X.
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}
/// A one-face body whose supporting surface this build cannot evaluate.
pub(crate) fn unsupported_surface_body() -> BrepData {
    BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![BrepFace {
                id: 0,
                surface: BrepSurface::Unsupported {
                    type_key: "test.unsupported-surface".into(),
                },
                reversed: false,
                loops: vec![BrepLoop {
                    edges: vec![BrepCurve::Line {
                        start: p(0.0, 0.0, 0.0),
                        end: p(1.0, 0.0, 0.0),
                    }],
                }],
                tolerance: None,
                domain: None,
            }],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}
#[test]
pub(crate) fn an_untessellatable_body_reports_the_structured_tessellation_reason() {
    // `TessellationOutcome::Unsupported` carries a `reason`, not diagnostics;
    // the refusal must name `code: detail` rather than "kernel failed".
    let (mut app, mut session, _) = app_with_modeler(Answer::Untessellatable);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Box,
                vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)],
            ),
        )
        .expect_err("the tessellator cannot evaluate that face");
    let CadError::Unsupported(reason) = error else {
        panic!("a failed tessellation is Unsupported, got {error:?}");
    };
    assert!(
        reason.starts_with("solid.tessellation_failed: kernel.unsupported_surface:"),
        "{reason}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}

// ---- contracts ------------------------------------------------------------
#[test]
pub(crate) fn mirror_entities_copies_a_solid_body_across_a_vertical_plane() {
    let (mut app, mut session, _) = app_with_modeler(Answer::Body);
    let created = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)]),
    )
    .expect("BOX");
    let source = created.objects[0].0;
    let before = entity_count(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MirrorEntities,
        CommandPayload::Mirror {
            refs: vec![ref_of(source)],
            axis_start: p(0.0, 0.0, 0.0),
            axis_end: p(0.0, 1.0, 0.0),
        },
    )
    .expect("MIRROR of a solid body");
    assert_eq!(
        entity_count(&app),
        before + 1,
        "one reflected copy is added"
    );
    let copy = EntityId(outcome.objects[0].0);
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(copy)
        .expect("the copy exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("expected a Body3d copy, got {:?}", entity.geometry);
    };
    assert!(
        matches!(body.exact, cad_domain::BodyExact::Exact(_)),
        "the reflected body keeps its exact B-rep"
    );
    assert!(
        body.display.mesh.vertices.iter().all(|v| v.x <= 1e-9),
        "the reflected copy lies on the -X side of the YZ plane"
    );
}
#[test]
pub(crate) fn box_creates_one_exact_solid_body_with_display_and_one_undo_step() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Box,
                vec![p(0.0, 0.0, 0.0), p(1.0, 2.0, 3.0)],
            ),
        )
        .expect("BOX creates a body");
    assert_eq!(specs.lock().unwrap().len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(outcome.objects.len(), 1);

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let entity = drawing
        .entities()
        .find(|entity| entity.object.id == outcome.objects[0])
        .expect("the committed row exists");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("BOX must commit a Body3d");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    assert!(matches!(body.exact, BodyExact::Exact(_)));
    assert!(
        !body.display.mesh.triangles.is_empty(),
        "display mesh is built"
    );
    assert!(!body.display.edges.is_empty(), "display edges are built");
    assert_eq!(body.display.completeness, Completeness::Complete);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), 0, "one undo removes the created body");
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn a_carrier_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Box,
                vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)],
            ),
        )
        .expect_err("no modeler, no body");
    assert_eq!(
        error,
        CadError::Unsupported("unsupported-runtime: solid-modeler".into())
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}
#[test]
pub(crate) fn a_wrong_point_count_or_zero_extent_is_invalid_input_and_writes_nothing() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);

    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Box,
                vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0), p(2.0, 2.0, 2.0)],
            ),
        )
        .expect_err("three corners are not a box");
    let text = invalid_input(error);
    assert!(text.starts_with("box.requires_two_points:"), "{text}");

    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Box,
                vec![p(1.0, 1.0, 1.0), p(1.0, 1.0, 1.0)],
            ),
        )
        .expect_err("a zero extent is not a body");
    let text = invalid_input(error);
    assert!(text.starts_with("box.degenerate_extent:"), "{text}");

    assert!(specs.lock().unwrap().is_empty(), "no modeler call happened");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}
