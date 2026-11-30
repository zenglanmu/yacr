//! Concept-domain face inference and mesh snap through the real host capture
//! path: a click over a mesh face lands on its plane, the next point stays on
//! that sticky plane, and a click near a mesh vertex snaps to the vertex.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::chamfer_edge::{captured_points, click_logical, install_bodies, p3, screen_of};
use cad_app::{Camera, Projection};
use cad_db::{DbEntity, DbObject};
use cad_domain::{
    EntityId, LayerId, Mesh, ObjectId, Revision, SemanticGeometry, SpaceId, SubElementId,
};

const MESH: u128 = 950;

fn mesh_entity(id: u128, z: f64) -> DbEntity {
    let source = Some(SubElementId {
        source_key: "top".into(),
        topology_revision: Revision(0),
    });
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
            vertices: vec![
                p3(0.0, 0.0, z),
                p3(2.0, 0.0, z),
                p3(2.0, 2.0, z),
                p3(0.0, 2.0, z),
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            normals: Vec::new(),
            face_sources: vec![source.clone(), source],
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        }),
        draw_order: 0,
    }
}

fn top_view_scaled(core: &HostCore, scale: f64) {
    let mut controller = core.controller.borrow_mut();
    let id = controller.viewport_id;
    let viewport = controller
        .application
        .workspace
        .viewports
        .get_mut(&id)
        .expect("the host always has an active viewport");
    viewport.camera = Camera::top_view_2d();
    viewport.camera.projection = Projection::Orthographic { scale };
    viewport.logical_size = [800.0, 600.0];
}

fn top_view(core: &HostCore) {
    top_view_scaled(core, 0.01);
}

fn begin_line(core: &HostCore) {
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .expect("start LINE");
}

#[test]
fn a_concept_click_over_a_mesh_face_lands_on_the_face_plane() {
    let core = core();
    install_bodies(&core, vec![mesh_entity(MESH, 1.0)]);
    top_view(&core);
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .set_application_domain("concept")
            .expect("concept domain");
        controller.set_snap_enabled(true);
    }
    begin_line(&core);
    let logical = screen_of(&core, p3(0.5, 1.5, 1.0));
    click_logical(&core, logical).expect("capture the face point");
    let points = captured_points(&core);
    assert_eq!(points.len(), 1);
    assert!(
        (points[0].z - 1.0).abs() < 1e-9,
        "the captured point is on the face plane, got {:?}",
        points[0]
    );
    assert!(
        core.face_inference.borrow().is_some(),
        "the click must install the sticky face plane"
    );
}

#[test]
fn the_next_point_stays_on_the_sticky_face_plane() {
    let core = core();
    install_bodies(&core, vec![mesh_entity(MESH, 1.0)]);
    top_view(&core);
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .set_application_domain("concept")
            .expect("concept domain");
        controller.set_snap_enabled(true);
    }
    begin_line(&core);
    click_logical(&core, screen_of(&core, p3(0.5, 1.5, 1.0))).expect("first point");
    // (10, 10) is far outside the 2x2 mesh: the pick misses, but the sticky
    // plane still resolves the camera ray to z = 1.
    click_logical(&core, screen_of(&core, p3(3.0, 3.0, 1.0))).expect("second point");
    let points = captured_points(&core);
    assert_eq!(points.len(), 2);
    assert!(
        (points[1].z - 1.0).abs() < 1e-9,
        "the sticky plane keeps z = 1, got {:?}",
        points[1]
    );
    assert!((points[1].x - 3.0).abs() < 1e-6, "{:?}", points[1]);
    assert!((points[1].y - 3.0).abs() < 1e-6, "{:?}", points[1]);
}

#[test]
fn another_domain_keeps_the_work_plane_point() {
    let core = core();
    install_bodies(&core, vec![mesh_entity(MESH, 1.0)]);
    top_view(&core);
    core.controller.borrow_mut().set_snap_enabled(true);
    begin_line(&core);
    click_logical(&core, screen_of(&core, p3(0.5, 1.5, 1.0))).expect("capture");
    let points = captured_points(&core);
    assert_eq!(points.len(), 1);
    assert!(
        points[0].z.abs() < 1e-9,
        "a non-concept capture keeps the work plane, got {:?}",
        points[0]
    );
}

#[test]
fn a_click_near_a_mesh_vertex_snaps_to_the_vertex() {
    let core = core();
    install_bodies(&core, vec![mesh_entity(MESH, 1.0)]);
    top_view_scaled(&core, 0.01);
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .set_application_domain("concept")
            .expect("concept domain");
        controller.set_snap_enabled(true);
    }
    begin_line(&core);
    let mut logical = screen_of(&core, p3(0.0, 0.0, 1.0));
    logical[0] += 3.0;
    // Screen y grows downward; step up (into the square) so the click stays on
    // the face and the vertex is the nearest snap candidate.
    logical[1] -= 3.0;
    click_logical(&core, logical).expect("capture near the vertex");
    let points = captured_points(&core);
    assert_eq!(points.len(), 1);
    assert!((points[0].x).abs() < 1e-9, "{:?}", points[0]);
    assert!((points[0].y).abs() < 1e-9, "{:?}", points[0]);
    assert!((points[0].z - 1.0).abs() < 1e-9, "{:?}", points[0]);
}
