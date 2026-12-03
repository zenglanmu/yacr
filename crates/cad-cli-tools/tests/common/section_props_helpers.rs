//! Shared fixtures for the `SECTIONPROPS` integration tests.
//!
//! This module lives under `tests/common/` so Cargo does not compile it as a
//! test binary; each test file opts in with `mod common;`.
#![allow(dead_code)]

use cad_db::{DbEntity, DbObject};
use cad_domain::{
    BoundaryEdge, EntityId, HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType,
    HatchPlane, HatchStyle, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

pub(crate) fn rectangle(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 4.0), p(0.0, 4.0)],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        draw_order: 1,
    }
}

pub(crate) fn square_loop(min: f64, max: f64, external: bool) -> HatchLoop {
    let mut flags = HatchLoopFlags::POLYLINE;
    if external {
        flags |= HatchLoopFlags::EXTERNAL;
    }
    HatchLoop::new(
        vec![[min, min], [max, min], [max, max], [min, max]],
        vec![0.0; 4],
        HatchLoopFlags(flags),
    )
}

pub(crate) fn circle(id: u128, radius: f64) -> DbEntity {
    circle_at(id, 0.0, radius)
}

pub(crate) fn circle_at(id: u128, x: f64, radius: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: p(x, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: 1,
    }
}

pub(crate) fn bulged_circle(cx: f64, cy: f64, radius: f64) -> HatchLoop {
    let k = radius / 2.0f64.sqrt();
    HatchLoop::new(
        vec![
            [cx - k, cy - k],
            [cx + k, cy - k],
            [cx + k, cy + k],
            [cx - k, cy + k],
        ],
        vec![std::f64::consts::FRAC_PI_8.tan(); 4],
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    )
}

pub(crate) fn bulged_polyline_circle(id: u128, cx: f64, cy: f64, radius: f64) -> DbEntity {
    let k = radius / 2.0f64.sqrt();
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points: vec![
                p(cx - k, cy - k),
                p(cx + k, cy - k),
                p(cx + k, cy + k),
                p(cx - k, cy + k),
            ],
            bulges: vec![std::f64::consts::FRAC_PI_8.tan(); 4],
            closed: true,
            width: 0.0,
        },
        draw_order: 3,
    }
}

pub(crate) fn full_ellipse_hatch(center: [f64; 2], major: [f64; 2], ratio: f64) -> HatchGeometry {
    let major_len = major[0].hypot(major[1]);
    let u = [major[0] / major_len, major[1] / major_len];
    let minor = [-u[1] * major_len * ratio, u[0] * major_len * ratio];
    let points: Vec<[f64; 2]> = (0..64)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / 64.0;
            [
                center[0] + u[0] * major_len * angle.cos() + minor[0] * angle.sin(),
                center[1] + u[1] * major_len * angle.cos() + minor[1] * angle.sin(),
            ]
        })
        .collect();
    let bulges = vec![0.0; points.len()];
    let mut loop_ = HatchLoop::new(
        points,
        bulges,
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![BoundaryEdge::EllipticArc {
        center,
        major_axis: major,
        ratio,
        start_angle: 0.0,
        end_angle: std::f64::consts::TAU,
        ccw: true,
    }]);
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}

pub(crate) fn half_ellipse_hatch() -> HatchGeometry {
    let points: Vec<[f64; 2]> = (0..=32)
        .map(|index| {
            let angle = std::f64::consts::PI * index as f64 / 32.0;
            [5.0 * angle.cos(), 2.0 * angle.sin()]
        })
        .collect();
    let bulges = vec![0.0; points.len()];
    let mut loop_ = HatchLoop::new(
        points,
        bulges,
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![
        BoundaryEdge::EllipticArc {
            center: [0.0, 0.0],
            major_axis: [5.0, 0.0],
            ratio: 0.4,
            start_angle: 0.0,
            end_angle: std::f64::consts::PI,
            ccw: true,
        },
        BoundaryEdge::Line {
            start: [-5.0, 0.0],
            end: [5.0, 0.0],
        },
    ]);
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}

pub(crate) fn mixed_arc_hatch() -> HatchGeometry {
    let mut points: Vec<[f64; 2]> = (0..=32)
        .map(|index| {
            let angle = std::f64::consts::PI * index as f64 / 32.0;
            [5.0 * angle.cos(), 2.0 * angle.sin()]
        })
        .collect();
    for index in 1..32 {
        let angle = std::f64::consts::PI + std::f64::consts::PI * index as f64 / 32.0;
        points.push([5.0 * angle.cos(), 5.0 * angle.sin()]);
    }
    let bulges = vec![0.0; points.len()];
    let mut loop_ = HatchLoop::new(
        points,
        bulges,
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![
        BoundaryEdge::EllipticArc {
            center: [0.0, 0.0],
            major_axis: [5.0, 0.0],
            ratio: 0.4,
            start_angle: 0.0,
            end_angle: std::f64::consts::PI,
            ccw: true,
        },
        BoundaryEdge::CircularArc {
            center: [0.0, 0.0],
            radius: 5.0,
            start_angle: std::f64::consts::PI,
            end_angle: std::f64::consts::TAU,
            ccw: true,
        },
    ]);
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}
