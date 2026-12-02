#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const MESH_BODY: u128 = 96;
/// A 10×10×10 mesh row whose top faces carry a source key (P-MESH-2).
pub(crate) fn mesh_body(id: u128) -> DbEntity {
    let corners = [
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        p3(10.0, 10.0, 0.0),
        p3(0.0, 10.0, 0.0),
        p3(0.0, 0.0, 10.0),
        p3(10.0, 0.0, 10.0),
        p3(10.0, 10.0, 10.0),
        p3(0.0, 10.0, 10.0),
    ];
    let indices: [[u32; 3]; 12] = [
        [0, 3, 2],
        [0, 2, 1],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    let mut face_sources = vec![None; indices.len()];
    let top = SubElementId {
        source_key: "top".into(),
        topology_revision: Revision(0),
    };
    face_sources[2] = Some(top.clone());
    face_sources[3] = Some(top);
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbSubDMesh".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(Mesh {
            vertices: corners.to_vec(),
            triangles: indices.to_vec(),
            normals: Vec::new(),
            face_sources,
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        }),
        draw_order: 0,
    }
}
pub(crate) const BODY_A: u128 = 94;
pub(crate) const BODY_B: u128 = 95;
/// A 10×10×10 box display cache with outward-wound triangles and a face source
/// per triangle (a body click therefore resolves a real face sub-element).
pub(crate) fn box_body(id: u128, x0: f64) -> DbEntity {
    let corners = [
        p3(x0, 0.0, 0.0),
        p3(x0 + 10.0, 0.0, 0.0),
        p3(x0 + 10.0, 10.0, 0.0),
        p3(x0, 10.0, 0.0),
        p3(x0, 0.0, 10.0),
        p3(x0 + 10.0, 0.0, 10.0),
        p3(x0 + 10.0, 10.0, 10.0),
        p3(x0, 10.0, 10.0),
    ];
    let indices: [[u32; 3]; 12] = [
        [0, 3, 2],
        [0, 2, 1],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    let face_sources: Vec<Option<SubElementId>> = (0..indices.len())
        .map(|triangle| {
            Some(SubElementId {
                source_key: format!("face-{}", triangle / 2),
                topology_revision: Revision(0),
            })
        })
        .collect();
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
            kind: BodyKind::Solid,
            // The capture path never reads the exact B-rep; the display cache is
            // what the pick ray tests. An empty exact B-rep is enough for the
            // target validation (no kernel call happens in these contracts).
            exact: BodyExact::Exact(Box::default()),
            display: BodyDisplay {
                mesh: Mesh {
                    vertices: corners.to_vec(),
                    triangles: indices.to_vec(),
                    normals: Vec::new(),
                    face_sources,
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: Vec::new(),
                tolerance: Some(0.01),
                precision: Precision::Approximate {
                    error_bound: Some(0.01),
                },
                completeness: Completeness::Partial(vec!["host fixture mesh".into()]),
            },
        })),
        draw_order: id as i64,
    }
}
pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
/// Install a drawing with the given body rows and turn snapping off (these
/// contracts are about the pick, not about snaps).
pub(crate) fn install_bodies(core: &HostCore, bodies: Vec<DbEntity>) {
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
    let drawing = Arc::new(builder.finish().unwrap());
    let mut controller = core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the host always has a document")
        .drawing = drawing;
    controller.set_snap_enabled(false);
}
/// Frame the `x ∈ [x0, x0 + 10]` box in a perspective view from the front-right
/// above, so its top-front edge (`y = 0`, `z = 10`) is a visible silhouette edge.
pub(crate) fn perspective_view(core: &HostCore) {
    let mut controller = core.controller.borrow_mut();
    let id = controller.viewport_id;
    let viewport = controller
        .application
        .workspace
        .viewports
        .get_mut(&id)
        .expect("the host always has an active viewport");
    viewport.camera = Camera {
        eye: p3(16.0, -20.0, 18.0),
        target: p3(5.0, 5.0, 5.0),
        up: p3(0.0, 0.0, 1.0),
        projection: Projection::perspective(0.9).expect("a legal fov"),
    };
    viewport.camera.validate().expect("the perspective camera");
}
pub(crate) fn select_body(core: &HostCore, entity: u128, sub_element: Option<SubElementId>) {
    let document = core.controller.borrow().document_id;
    core.controller
        .borrow_mut()
        .session
        .selection
        .replace([SelectionRef {
            document,
            entity: EntityId(entity),
            instance: InstancePath::default(),
            sub_element,
        }]);
}
pub(crate) fn start_chamfer_edge(core: &HostCore) {
    // The host's `BeginDraw` validation needs an injected modeler (tested below);
    // these capture contracts start the session tool directly so they can pin
    // the pixel path itself.
    core.controller
        .borrow_mut()
        .session
        .begin_draw(DrawToolKind::ChamferEdge)
        .expect("the session starts the one-pick capture");
}
/// A modeler that exists only to satisfy the tool-start capability check. The
/// gate must never reach `execute`, so answering anything real here would be a
/// test bug.
pub(crate) struct FakeModeler;
impl SolidModeler for FakeModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-solid".into(),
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
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Unsupported {
                reason: SolidUnsupportedReason {
                    code: "test.modeler_not_called",
                    operation: request.operation.family(),
                    detail: "the tool-start gate must not reach the modeler".into(),
                },
            },
        })
    }
}
pub(crate) fn inject_fake_modeler(core: &HostCore) {
    core.controller
        .borrow_mut()
        .application
        .set_solid_modeler(Some(Arc::new(FakeModeler)));
}
pub(crate) fn metrics_revision(core: &HostCore) -> u64 {
    core.request_context()
        .metrics_revision
        .expect("the host publishes metrics")
}
pub(crate) fn click_logical(core: &HostCore, logical: [f64; 2]) -> CadResult<()> {
    EngineClient::dispatch(
        core,
        EngineRequest::Interaction(InteractionRequest::CapturePoint(PointInput::CanvasLocal {
            logical_position: logical,
            metrics_revision: metrics_revision(core),
        })),
    )
    .map(|_| ())
    .map_err(|error| match error {
        RequestError::Execution(error) => error,
        other => panic!("unexpected request error: {other:?}"),
    })
}
pub(crate) fn screen_of(core: &HostCore, world: Point3) -> [f64; 2] {
    let c = core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    viewport
        .camera
        .world_to_screen(world, viewport.logical_size)
        .expect("the perspective view projects the point")
}
pub(crate) fn captured_points(core: &HostCore) -> Vec<Point3> {
    core.controller
        .borrow()
        .session
        .draw_preview()
        .expect("the capture is still active")
        .points
}

// ---- the crux -------------------------------------------------------------
#[test]
pub(crate) fn chamfer_edge_captures_the_pixel_hit_point_not_the_work_plane() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    perspective_view(&core);
    select_body(&core, BODY_A, None);
    start_chamfer_edge(&core);

    // The middle of the top-front edge (`y = 0`, `z = 10`).
    let edge = p3(5.0, 0.0, 10.0);
    let pixel = screen_of(&core, edge);
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        Some(DrawToolKind::ChamferEdge)
    );
    click_logical(&core, pixel).expect("the body edge is picked");

    let points = captured_points(&core);
    assert_eq!(points.len(), 1, "one step, one captured seed");
    let seed = points[0];
    let (work_plane_z, expected_z) = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        (viewport.work_plane.origin.z, edge.z)
    };
    assert!(
        (seed.z - expected_z).abs() < 1e-6,
        "the seed must be the real edge point (z = {expected_z}), got {seed:?}"
    );
    assert!(
        (seed.z - work_plane_z).abs() > 1.0,
        "the seed z must differ from the work plane's fabricated z by far more than any \
         tolerance (work plane z = {work_plane_z}, seed z = {})",
        seed.z
    );
    // The old route is what this replaces: in a perspective view the work-plane
    // mapping cannot even produce a point.
    let c = core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    assert!(
        viewport
            .camera
            .screen_to_plan_world(pixel, viewport.logical_size)
            .is_none(),
        "a perspective view has no work-plane point, which is exactly why the old path fails"
    );
}
#[test]
pub(crate) fn hovering_in_a_perspective_view_does_not_error_or_feed_a_z_plane_point() {
    let core = hover_core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    perspective_view(&core);
    select_body(&core, BODY_A, None);
    start_chamfer_edge(&core);

    let pixel = screen_of(&core, p3(5.0, 0.0, 10.0));
    EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::MoveCursor(PointInput::CanvasLocal {
            logical_position: pixel,
            metrics_revision: metrics_revision(&core),
        })),
    )
    .expect("a perspective cursor move is the hover probe, not a work-plane error");

    let preview = core
        .controller
        .borrow()
        .session
        .draw_preview()
        .expect("the capture is still active");
    assert!(
        preview.points.is_empty(),
        "hovering must not capture a point"
    );
    assert_eq!(
        preview.cursor, None,
        "no fabricated work-plane cursor is fed into the tool"
    );
}

// ---- pick matching --------------------------------------------------------
