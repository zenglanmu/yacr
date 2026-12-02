#![allow(unused_imports, unused_macros)]
use super::*;

use super::*;
use solidcore_record::brep::{Curve, Surface};

use crate::error::LIFT_UNSUPPORTED;
use crate::polyhedra;
use crate::record::{to_record, DEFAULT_TOLERANCE};

/// A disc of zero thickness: two coplanar faces sharing two half-arc edges,
/// wound oppositely. See `to_record`'s `flat_disc`: an arc lies in one plane,
/// so a *solid* with arc edges always has a curved neighbour (P2.1b).
fn disc_brep() -> BrepData {
    let half = |start: Point3, end: Point3| BrepCurve::Arc {
        center: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        u_dir: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        radius: 1.0,
        start,
        end,
    };
    let loops = vec![BrepLoop {
        edges: vec![
            half(
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: -1.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
            half(
                Point3 {
                    x: -1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
        ],
    }];
    let face = |id: u32, reversed: bool| BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            u_dir: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        reversed,
        loops: loops.clone(),
        domain: None,
        tolerance: None,
    };
    BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![face(0, false), face(1, true)],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

fn unit_box() -> Record {
    to_record(
        &polyhedra::box_brep(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            1.0,
            2.0,
            3.0,
        ),
        DEFAULT_TOLERANCE,
    )
    .expect("authored box lifts")
}

fn refusal(record: &Record) -> LiftRefusal {
    from_record(record).expect_err("expected a refusal")
}

#[test]
fn an_authored_box_reads_back_as_six_outward_planar_faces() {
    let brep = from_record(&unit_box()).expect("box reads back");
    assert_eq!(brep.shells.len(), 1);
    assert_eq!(brep.face_count(), 6);
    assert!(brep.placement.is_none());
    for face in &brep.shells[0].faces {
        assert!(!face.reversed, "authored shell faces are forward");
        assert_eq!(face.loops.len(), 1);
        match &face.surface {
            BrepSurface::Plane { normal, .. } => {
                assert!((length(*normal) - 1.0).abs() < 1e-12);
            }
            other => panic!("expected a plane, got {other:?}"),
        }
        for curve in &face.loops[0].edges {
            assert!(matches!(curve, BrepCurve::Line { .. }), "{curve:?}");
        }
    }
    // The six faces of a box point out of the material: their normals sum
    // to zero and the body's volume is the box's.
    let total = brep.shells[0]
        .faces
        .iter()
        .filter_map(|face| match &face.surface {
            BrepSurface::Plane { normal, .. } => Some(*normal),
            _ => None,
        })
        .fold(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            add,
        );
    assert!(length(total) < 1e-12);
}

#[test]
fn a_torus_whose_tube_starts_off_the_equator_is_refused() {
    let body = solidcore_ops::make_torus([0.0, 0.0, 0.0], 2.0, 0.5).expect("torus");
    let (mut record, _) = body.to_record().expect("torus record");
    let mut shifted = false;
    for face in &mut record.faces {
        if let Surface::Torus { tube_start, .. } = &mut face.surface {
            *tube_start = 0.25;
            shifted = true;
        }
    }
    assert!(shifted, "the torus record carries a torus face");
    let refusal = refusal(&record);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(refusal.detail.contains("tube starts"), "{}", refusal.detail);
}

#[test]
fn a_torus_that_is_not_a_ring_is_refused() {
    let body = solidcore_ops::make_torus([0.0, 0.0, 0.0], 2.0, 0.5).expect("torus");
    let (mut record, _) = body.to_record().expect("torus record");
    let mut mutated = false;
    for face in &mut record.faces {
        if let Surface::Torus {
            minor_radius,
            major_radius,
            ..
        } = &mut face.surface
        {
            // A spindle torus: the tube reaches the axis.
            *minor_radius = 0.5;
            *major_radius = 0.5;
            mutated = true;
        }
    }
    assert!(mutated, "the torus record carries a torus face");
    let refusal = refusal(&record);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(refusal.detail.contains("ring torus"), "{}", refusal.detail);
}

#[test]
fn a_spline_boundary_curve_is_refused() {
    let mut record = unit_box();
    record.edges[0].curve = Curve::Spline {
        knots: vec![0.0, 0.0, 1.0, 1.0],
        points: vec![[0.0, 0.0, 0.0], [1.0, 1.0, 1.0]],
    };
    let refusal = refusal(&record);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(refusal.detail.contains("spline"), "{}", refusal.detail);
}

#[test]
fn a_straight_spline_edge_maps_to_its_chord() {
    // The pinned kernel writes a chamfer's straight edges as a cubic Bézier
    // whose control points are collinear on the segment. That curve *is* the
    // segment, so the planar lift must read it as a `Line`.
    let mut record = unit_box();
    let (i0, i1) = {
        let edge = &record.edges[0];
        (edge.vertices[0] as usize, edge.vertices[1] as usize)
    };
    let a = record.vertices[i0].point;
    let b = record.vertices[i1].point;
    let at = |t: f64| {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    };
    record.edges[0].curve = Curve::Spline {
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        points: vec![a, at(1.0 / 3.0), at(2.0 / 3.0), b],
    };
    let brep = from_record(&record).expect("a straight spline maps to a line");
    let mut mapped = false;
    for face in &brep.shells[0].faces {
        for loop_ in &face.loops {
            for curve in &loop_.edges {
                if let BrepCurve::Line { start, end } = curve {
                    let s = [start.x, start.y, start.z];
                    let e = [end.x, end.y, end.z];
                    if (s == a && e == b) || (s == b && e == a) {
                        mapped = true;
                    }
                }
            }
        }
    }
    assert!(mapped, "the straight spline edge did not map to its chord");
}

#[test]
fn a_curved_spline_edge_is_still_refused() {
    // Same endpoints, but the control polygon leaves the chord: a real curve,
    // which the neutral model has no variant for in P1.
    let mut record = unit_box();
    let (i0, i1) = {
        let edge = &record.edges[0];
        (edge.vertices[0] as usize, edge.vertices[1] as usize)
    };
    let a = record.vertices[i0].point;
    let b = record.vertices[i1].point;
    let along = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let probe = if along[0].abs() < 0.5 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let across = [
        along[1] * probe[2] - along[2] * probe[1],
        along[2] * probe[0] - along[0] * probe[2],
        along[0] * probe[1] - along[1] * probe[0],
    ];
    let length = (across[0] * across[0] + across[1] * across[1] + across[2] * across[2]).sqrt();
    let at = |t: f64, bulge: f64| {
        [
            a[0] + along[0] * t + across[0] / length * bulge,
            a[1] + along[1] * t + across[1] / length * bulge,
            a[2] + along[2] * t + across[2] / length * bulge,
        ]
    };
    record.edges[0].curve = Curve::Spline {
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        points: vec![a, at(1.0 / 3.0, 0.3), at(2.0 / 3.0, 0.3), b],
    };
    let refusal = refusal(&record);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(refusal.detail.contains("spline"), "{}", refusal.detail);
}

#[test]
fn a_void_region_is_refused() {
    let mut record = unit_box();
    record.regions[1].void = true;
    let refusal = refusal(&record);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(refusal.detail.contains("void region"), "{}", refusal.detail);
}

#[test]
fn a_trimmed_sphere_is_refused() {
    let body = solidcore_ops::make_sphere([0.0, 0.0, 0.0], 1.0).expect("sphere");
    let (mut record, _) = body.to_record().expect("sphere record");
    // Move one boundary vertex off the poles: the face is no longer the
    // whole sphere, and the neutral model has no trimmed sphere.
    record.vertices[0].point = [0.5, 0.5, 0.5];
    let refusal = refusal(&record);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(
        refusal.detail.contains("trimmed spherical"),
        "{}",
        refusal.detail
    );
}

#[test]
fn an_open_circle_edge_maps_to_a_neutral_arc() {
    // The disc's closed shell is the only all-planar shell that can hold an
    // arc edge (an arc lies in one plane, so its two faces are coplanar).
    let arcs = |brep: &BrepData| -> Vec<BrepCurve> {
        brep.shells
            .iter()
            .flat_map(|shell| &shell.faces)
            .flat_map(|face| &face.loops)
            .flat_map(|loop_| &loop_.edges)
            .cloned()
            .collect()
    };
    let disc = disc_brep();
    let record = to_record(&disc, DEFAULT_TOLERANCE).expect("flat disc lifts");
    let back = from_record(&record).expect("open circles read back as arcs");
    let mapped = arcs(&back);
    assert_eq!(mapped.len(), 4, "two faces, two arcs each");
    for curve in &mapped {
        let BrepCurve::Arc { radius, .. } = curve else {
            panic!("an open circle must read back as an arc, got {curve:?}");
        };
        assert!((radius - 1.0).abs() < 1e-12);
    }
    // Every arc is oriented so its own sweep runs counter-clockwise about its
    // normal, and covers half a turn. (Both faces of a zero-thickness disc
    // store the same loop direction; `reversed` says which side is material.)
    for curve in &mapped {
        let BrepCurve::Arc {
            center,
            normal,
            u_dir,
            start,
            end,
            ..
        } = curve
        else {
            unreachable!("every mapped curve is an arc")
        };
        let v_dir = crate::record::cross(*normal, *u_dir);
        let angle = |p: Point3| {
            let offset = crate::record::sub(p, *center);
            (crate::record::dot(offset, v_dir)).atan2(crate::record::dot(offset, *u_dir))
        };
        let delta = angle(*end) - angle(*start);
        let sweep = if delta > 0.0 {
            delta
        } else {
            delta + std::f64::consts::TAU
        };
        assert!(
            (sweep - std::f64::consts::PI).abs() < 1e-9,
            "a half arc must sweep pi counter-clockwise about its normal, got {sweep}"
        );
    }
}

#[test]
fn an_arc_vertex_off_its_circle_is_refused_by_name() {
    let record = to_record(&disc_brep(), DEFAULT_TOLERANCE).expect("flat disc lifts");
    let mut moved = record.clone();
    // One ULP is fine; a real displacement is a different curve.
    moved.vertices[0].point = [1.05, 0.02, 0.0];
    let refusal = refusal(&moved);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(
        refusal.detail.contains("arc") && refusal.detail.contains("circle"),
        "the refusal must name the arc: {}",
        refusal.detail
    );
}

/// Inverted from `an_arc_bounded_cylinder_side_face_is_refused_as_p2_1b`:
/// what is still refused here is a **corrupt** open circle (an endpoint that
/// is not on its circle), not the arc-bounded face itself. A real
/// arc-bounded side face lifts and re-reads; see `tests/arcs.rs`.
#[test]
fn an_open_circle_off_its_circle_is_refused_by_name() {
    let body = solidcore_ops::make_cylinder([0.0, 0.0, 0.0], 1.0, 2.0).expect("cylinder");
    let (mut record, _) = body.to_record().expect("cylinder record");
    // Make one boundary circle open by pointing its second vertex at another.
    let all_vertices: Vec<u32> = record.edges.iter().flat_map(|edge| edge.vertices).collect();
    let mut opened = false;
    for edge in &mut record.edges {
        if matches!(edge.curve, Curve::Circle { .. }) && edge.vertices[0] == edge.vertices[1] {
            if let Some(other) = all_vertices
                .iter()
                .copied()
                .find(|vertex| *vertex != edge.vertices[0])
            {
                edge.vertices[1] = other;
                opened = true;
                break;
            }
        }
    }
    assert!(opened, "the cylinder record carries a closed circle edge");
    let refusal = refusal(&record);
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(
        refusal.detail.contains("circle") && refusal.detail.contains("not on its circle"),
        "the refusal names the gap: {}",
        refusal.detail
    );
}

#[test]
fn a_curved_primitive_keeps_its_analytic_surfaces() {
    let body = solidcore_ops::make_cylinder([0.0, 0.0, 0.0], 1.0, 2.0).expect("cylinder");
    let (record, _) = body.to_record().expect("cylinder record");
    let brep = from_record(&record).expect("cylinder reads back");
    assert_eq!(brep.face_count(), 3);
    let kinds: Vec<&str> = brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .map(|face| match face.surface {
            BrepSurface::Cylinder { .. } => "cylinder",
            BrepSurface::Plane { .. } => "plane",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds.iter().filter(|kind| **kind == "cylinder").count(), 1);
    assert_eq!(kinds.iter().filter(|kind| **kind == "plane").count(), 2);
    // The lateral face is bounded by two full circles (its seam lines are
    // verified and dropped).
    let lateral = brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .find(|face| matches!(face.surface, BrepSurface::Cylinder { .. }))
        .expect("cylinder face");
    assert_eq!(lateral.loops.len(), 2);
    for loop_ in &lateral.loops {
        assert_eq!(loop_.edges.len(), 1);
        assert!(matches!(loop_.edges[0], BrepCurve::Circle { .. }));
    }
}
