//! Shared fixtures for the `VIEWBASE`/`VIEWPROJ`/`VIEWUPDATE` contract tests.
//!
//! The exact cube carries both a neutral B-rep (12 deduplicated `Line` edges,
//! used by the non-hidden exact projection) and the `box_mesh` display mesh
//! (12 triangles, the HLR occlusion surface `MAKE2D`/`DRAWVIEW ... HIDDEN`
//! classify). The dense body keeps the exact cube B-rep but replaces the
//! display mesh with a 46x46 grid whose 4232 triangles exceed the HLR
//! triangle budget. The huge-edge body carries 5001 exact line edges, one row
//! over the derived-row budget.

#![allow(unused_imports, unused_macros)]
pub(crate) use super::hidden_view_selection_helpers::box_mesh;
use super::view_curves_helpers::*;
use super::*;

// `p3` is the test-local Point3 constructor used by the drawing tests.
fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

pub(crate) fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let edge = |a: Point3, b: Point3| Point3 {
        x: b.x - a.x,
        y: b.y - a.y,
        z: b.z - a.z,
    };
    let cross = |a: Point3, b: Point3| Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    };
    let unit = |v: Point3| {
        let length = v.x.hypot(v.y).hypot(v.z);
        Point3 {
            x: v.x / length,
            y: v.y / length,
            z: v.z / length,
        }
    };
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal: unit(cross(edge(origin, cycle[1]), edge(origin, cycle[2]))),
            u_dir: unit(edge(origin, cycle[1])),
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    }
}

/// A closed 10x10x10 cube as six planar faces (12 deduplicated line edges).
pub(crate) fn cube_brep() -> BrepData {
    let faces = vec![
        plane_face(
            0,
            &[
                p3(0.0, 0.0, 0.0),
                p3(10.0, 0.0, 0.0),
                p3(10.0, 10.0, 0.0),
                p3(0.0, 10.0, 0.0),
            ],
        ),
        plane_face(
            1,
            &[
                p3(0.0, 0.0, 10.0),
                p3(10.0, 0.0, 10.0),
                p3(10.0, 10.0, 10.0),
                p3(0.0, 10.0, 10.0),
            ],
        ),
        plane_face(
            2,
            &[
                p3(0.0, 0.0, 0.0),
                p3(10.0, 0.0, 0.0),
                p3(10.0, 0.0, 10.0),
                p3(0.0, 0.0, 10.0),
            ],
        ),
        plane_face(
            3,
            &[
                p3(10.0, 0.0, 0.0),
                p3(10.0, 10.0, 0.0),
                p3(10.0, 10.0, 10.0),
                p3(10.0, 0.0, 10.0),
            ],
        ),
        plane_face(
            4,
            &[
                p3(10.0, 10.0, 0.0),
                p3(0.0, 10.0, 0.0),
                p3(0.0, 10.0, 0.0 + 10.0),
                p3(10.0, 10.0, 10.0),
            ],
        ),
        plane_face(
            5,
            &[
                p3(0.0, 10.0, 0.0),
                p3(0.0, 0.0, 0.0),
                p3(0.0, 0.0, 10.0),
                p3(0.0, 10.0, 10.0),
            ],
        ),
    ];
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

fn body_display(mesh: Mesh) -> BodyDisplay {
    BodyDisplay {
        mesh,
        edges: Vec::new(),
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    }
}

fn exact_body(id: u128, brep: BrepData, mesh: Mesh, order: i64) -> DbEntity {
    entity(
        id,
        "AcDb3dSolid",
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(brep)),
            display: body_display(mesh),
        })),
        order,
    )
}

/// The exact cube with the `box_mesh` display mesh: 12 exact edges and 12
/// display triangles (4 visible + 4 hidden FRONT HLR runs).
pub(crate) fn cube_body(id: u128) -> DbEntity {
    exact_body(id, cube_brep(), box_mesh(), 1)
}

/// A 46x46 grid display mesh (4232 triangles, over the 4000-triangle HLR
/// budget) behind the exact cube B-rep: the HIDDEN pass refuses it by
/// `drawing.view_hlr_budget`.
pub(crate) fn dense_body(id: u128) -> DbEntity {
    let cols = 46usize;
    let rows = 46usize;
    let mut mesh = Mesh::default();
    for j in 0..=rows {
        for i in 0..=cols {
            mesh.vertices.push(p3(i as f64, j as f64, 0.0));
        }
    }
    let index = |i: usize, j: usize| (j * (cols + 1) + i) as u32;
    for j in 0..rows {
        for i in 0..cols {
            let a = index(i, j);
            let b = index(i + 1, j);
            let c = index(i + 1, j + 1);
            let d = index(i, j + 1);
            mesh.triangles.push([a, b, c]);
            mesh.triangles.push([a, c, d]);
        }
    }
    exact_body(id, cube_brep(), mesh, 2)
}

/// 5001 disjoint exact line edges (each non-degenerate in the FRONT view):
/// one derived row over `MAX_VIEW_ROWS`, refused by `viewbase.budget`.
pub(crate) fn huge_edges_body(id: u128) -> DbEntity {
    let edges: Vec<BrepCurve> = (0..5001usize)
        .map(|index| {
            let x = index as f64 * 2.0;
            BrepCurve::Line {
                start: p3(x, 0.0, 0.0),
                end: p3(x + 0.5, 0.0, 1.0),
            }
        })
        .collect();
    let face = BrepFace {
        id: 0,
        surface: BrepSurface::Plane {
            origin: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, -1.0, 0.0),
            u_dir: p3(1.0, 0.0, 0.0),
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    };
    let brep = BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![face],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    };
    exact_body(id, brep, box_mesh(), 3)
}

/// An exact body with `count` disjoint model-X-parallel line edges at x = 1
/// (`(1, 2i, 0)-(1, 2i+1, 0)`): a TOP view keeps every edge as one row, so
/// `count = 4999` plus one CIRCLE source fills the 5000-row budget exactly and
/// a VIEWDETAIL border circle / a crossing sample pushes a derived view over it.
pub(crate) fn line_edges_body(id: u128, count: usize) -> DbEntity {
    let edges: Vec<BrepCurve> = (0..count)
        .map(|index| BrepCurve::Line {
            start: p3(1.0, index as f64 * 2.0, 0.0),
            end: p3(1.0, index as f64 * 2.0 + 1.0, 0.0),
        })
        .collect();
    let face = BrepFace {
        id: 0,
        surface: BrepSurface::Plane {
            origin: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            u_dir: p3(1.0, 0.0, 0.0),
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    };
    let brep = BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![face],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    };
    exact_body(id, brep, box_mesh(), 1)
}

pub(crate) fn viewbase_input(direction: &str, scale: f64, hidden: bool) -> CommandPayload {
    CommandPayload::ViewBase(crate::ViewBaseInput {
        direction: direction.into(),
        scale,
        hidden,
    })
}

pub(crate) fn viewproj_input(direction: &str, scale: f64, hidden: bool) -> CommandPayload {
    CommandPayload::ViewProjection(crate::ViewProjInput {
        direction: direction.into(),
        scale,
        hidden,
    })
}

pub(crate) fn run_viewbase(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    scale: f64,
    hidden: bool,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::ViewBase,
        viewbase_input(direction, scale, hidden),
    )
}

pub(crate) fn run_viewproj(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    scale: f64,
    hidden: bool,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::ViewProjection,
        viewproj_input(direction, scale, hidden),
    )
}

pub(crate) fn run_viewupdate(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    run(app, session, CommandId::ViewUpdate, CommandPayload::None)
}

pub(crate) fn clear_selection(session: &mut SessionState) {
    session.selection.replace(Vec::new());
}
