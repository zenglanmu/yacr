//! Shared fixtures for the Round 63 `FLATSHOT` option/exact-curve contracts.
//!
//! The exact bodies carry a real `BrepData` (`Circle`/`Arc` edges) and a display
//! tessellation for the shared HLR pass (a cylinder mesh with occlusion
//! triangles, or a display edge polyline for a flat circle/arc). The display
//! geometry is only the occlusion source; the exact B-rep edges are what the
//! exact-curve path projects and replaces.

use super::hidden_view_selection_helpers::box_mesh;
use super::view_body_edges_helpers::single_face_brep;
use super::view_curves_helpers::{point3, run};
use super::*;
use cad_db::{DbEntity, DbObject};
use cad_domain::{BrepCurve, Point3};

/// Select the given entity ids (top-level, document 1).
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection.replace(
        ids.iter()
            .map(|id| SelectionRef {
                document: DocumentId(1),
                entity: EntityId(*id),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<SelectionRef>>(),
    );
}

/// Run one typed `FLATSHOT` option through the single command funnel.
pub(crate) fn flatshot_option(
    app: &mut Application,
    session: &mut SessionState,
    mode: FlatShotMode,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::FlatShot,
        CommandPayload::FlatShot(FlatShotInput { mode }),
    )
}

/// The legacy R62 sheet body: a box display mesh, no exact B-rep.
pub(crate) fn box_sheet_body() -> SemanticGeometry {
    SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Sheet,
        exact: BodyExact::Unavailable {
            reason: "synthetic FLATSHOT options fixture".into(),
        },
        display: BodyDisplay {
            mesh: box_mesh(),
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    }))
}

/// A body with the given exact B-rep and display geometry.
fn fixture_body(id: u128, exact: BodyExact, mesh: Mesh, edges: Vec<Vec<Point3>>) -> DbEntity {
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
            exact,
            display: BodyDisplay {
                mesh,
                edges,
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: id as i64,
    }
}

/// A closed cylinder mesh with `segments` side quads and top/bottom cap fans:
/// the occlusion triangles and the display crease edges of the HLR pass.
pub(crate) fn cylinder_mesh(cx: f64, cy: f64, radius: f64, height: f64, segments: usize) -> Mesh {
    let mut mesh = Mesh::default();
    for ring in 0..2 {
        let z = if ring == 0 { 0.0 } else { height };
        for index in 0..segments {
            let angle = std::f64::consts::TAU * index as f64 / segments as f64;
            mesh.vertices.push(point3(
                cx + radius * angle.cos(),
                cy + radius * angle.sin(),
                z,
            ));
        }
    }
    let bottom_center = mesh.vertices.len() as u32;
    mesh.vertices.push(point3(cx, cy, 0.0));
    let top_center = mesh.vertices.len() as u32;
    mesh.vertices.push(point3(cx, cy, height));
    for index in 0..segments {
        let next = (index + 1) % segments;
        let b0 = index as u32;
        let b1 = next as u32;
        let t0 = (segments + index) as u32;
        let t1 = (segments + next) as u32;
        mesh.triangles.push([b0, b1, t1]);
        mesh.triangles.push([b0, t1, t0]);
        mesh.triangles.push([top_center, t0, t1]);
        mesh.triangles.push([bottom_center, b1, b0]);
    }
    mesh
}

/// Sample a full circle in the world XY plane at `z` as a display edge polyline.
pub(crate) fn circle_polyline(
    cx: f64,
    cy: f64,
    z: f64,
    radius: f64,
    segments: usize,
) -> Vec<Point3> {
    (0..=segments)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / segments as f64;
            point3(cx + radius * angle.cos(), cy + radius * angle.sin(), z)
        })
        .collect()
}

/// An exact solid cylinder: top circle (normal +Z) and bottom circle (normal
/// -Z), with the cylinder display mesh for occlusion and crease edges.
pub(crate) fn cylinder_body(
    id: u128,
    cx: f64,
    cy: f64,
    radius: f64,
    height: f64,
    segments: usize,
) -> DbEntity {
    let brep = single_face_brep(
        vec![
            BrepCurve::Circle {
                center: point3(cx, cy, height),
                normal: point3(0.0, 0.0, 1.0),
                u_dir: point3(1.0, 0.0, 0.0),
                radius,
            },
            BrepCurve::Circle {
                center: point3(cx, cy, 0.0),
                normal: point3(0.0, 0.0, -1.0),
                u_dir: point3(1.0, 0.0, 0.0),
                radius,
            },
        ],
        None,
    );
    fixture_body(
        id,
        BodyExact::Exact(Box::new(brep)),
        cylinder_mesh(cx, cy, radius, height, segments),
        Vec::new(),
    )
}

/// A flat exact circle in the world XY plane at `center.z`, with its display
/// edge polyline and no occlusion triangles (every exact edge is visible).
pub(crate) fn flat_circle_body(id: u128, center: Point3, radius: f64, segments: usize) -> DbEntity {
    let brep = single_face_brep(
        vec![BrepCurve::Circle {
            center,
            normal: point3(0.0, 0.0, 1.0),
            u_dir: point3(1.0, 0.0, 0.0),
            radius,
        }],
        None,
    );
    fixture_body(
        id,
        BodyExact::Exact(Box::new(brep)),
        Mesh::default(),
        vec![circle_polyline(
            center.x, center.y, center.z, radius, segments,
        )],
    )
}

/// A flat exact upper half-arc (angle 0 → π) in the world XY plane, with its
/// display edge polyline and no occlusion triangles.
pub(crate) fn flat_half_arc_body(
    id: u128,
    center: Point3,
    radius: f64,
    segments: usize,
) -> DbEntity {
    let brep = single_face_brep(
        vec![BrepCurve::Arc {
            center,
            normal: point3(0.0, 0.0, 1.0),
            u_dir: point3(1.0, 0.0, 0.0),
            radius,
            start: point3(center.x + radius, center.y, center.z),
            end: point3(center.x - radius, center.y, center.z),
        }],
        None,
    );
    let edge: Vec<Point3> = (0..=segments)
        .map(|index| {
            let angle = std::f64::consts::PI * index as f64 / segments as f64;
            point3(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
                center.z,
            )
        })
        .collect();
    fixture_body(
        id,
        BodyExact::Exact(Box::new(brep)),
        Mesh::default(),
        vec![edge],
    )
}

/// A flat exact circle at `center.z` plus one occluder quad at `center.z + 1`
/// covering the half `x >= center.x`: the circle is half visible, half hidden.
pub(crate) fn half_occluded_circle_body(
    id: u128,
    center: Point3,
    radius: f64,
    segments: usize,
) -> DbEntity {
    let brep = single_face_brep(
        vec![BrepCurve::Circle {
            center,
            normal: point3(0.0, 0.0, 1.0),
            u_dir: point3(1.0, 0.0, 0.0),
            radius,
        }],
        None,
    );
    let z = center.z + 1.0;
    let x0 = center.x;
    let x1 = center.x + radius + 1.0;
    let y0 = center.y - radius - 1.0;
    let y1 = center.y + radius + 1.0;
    let mesh = Mesh {
        vertices: vec![
            point3(x0, y0, z),
            point3(x1, y0, z),
            point3(x1, y1, z),
            point3(x0, y1, z),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..Mesh::default()
    };
    fixture_body(
        id,
        BodyExact::Exact(Box::new(brep)),
        mesh,
        vec![circle_polyline(
            center.x, center.y, center.z, radius, segments,
        )],
    )
}

/// Switch viewport 1 to the isometric camera the R62 ISO test uses
/// (`eye (10,10,10)`, `target (0,0,0)`, `up (0,0,1)`).
pub(crate) fn set_isometric_camera(app: &mut Application) {
    let projection = app
        .workspace
        .viewports
        .get(&ViewportId(1))
        .expect("default viewport")
        .camera
        .projection;
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .camera = Camera {
        eye: point3(10.0, 10.0, 10.0),
        target: point3(0.0, 0.0, 0.0),
        up: point3(0.0, 0.0, 1.0),
        projection,
    };
}
