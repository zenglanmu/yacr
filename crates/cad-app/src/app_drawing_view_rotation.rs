//! Model→paper rotation matrices for the `DRAWVIEW` directions.
//!
//! Every returned linear part is a proper rotation (orthonormal rows and
//! determinant +1), so the projection preserves true lengths and the sweep
//! direction of arcs. The five face-on views keep their authored axis maps;
//! the three axonometric views share one construction: given the unit
//! line-of-sight vector `v` (the depth row, model→paper) and `up = (0, 0, 1)`,
//! `paper_y = normalize(up - (up·v) v)`, `paper_x = paper_y × v`, and the
//! matrix rows are `[paper_x; paper_y; v]`. Model +Z therefore projects to a
//! positive paper y (the drawing's up). The sight vectors are:
//!
//! * `ISO`: `(1, 1, 1)/√3` — X, Y and Z all project to length `√(2/3)`.
//! * `DIMETRIC`: `(1, 1, 0.5)` normalised to `(2/3, 2/3, 1/3)` — X and Y
//!   project to `√5/3`, Z to `2√2/3` (two equal axes).
//! * `TRIMETRIC`: `(1, 0.75, 0.5)` normalised to `(4, 3, 2)/√29` — X, Y and Z
//!   project to `√(13/29)`, `√(20/29)` and `5/√29` (all different).
use cad_domain::{Point3, Transform3};

/// The proper rotation whose rows are `[paper_x; paper_y; v]`, where `v` is
/// the unit line of sight (the discarded depth row) and `up = (0, 0, 1)`.
fn axis_view_rotation(sight: Point3) -> Transform3 {
    let up = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let along = up.x * sight.x + up.y * sight.y + up.z * sight.z;
    let paper_y = normalized(Point3 {
        x: up.x - along * sight.x,
        y: up.y - along * sight.y,
        z: up.z - along * sight.z,
    });
    let paper_x = cross(paper_y, sight);
    let mut m = Transform3::identity().matrix;
    m[0][0] = paper_x.x;
    m[0][1] = paper_x.y;
    m[0][2] = paper_x.z;
    m[1][0] = paper_y.x;
    m[1][1] = paper_y.y;
    m[1][2] = paper_y.z;
    m[2][0] = sight.x;
    m[2][1] = sight.y;
    m[2][2] = sight.z;
    Transform3 { matrix: m }
}

fn unit(x: f64, y: f64, z: f64) -> Point3 {
    normalized(Point3 { x, y, z })
}

fn normalized(v: Point3) -> Point3 {
    let length = v.x.hypot(v.y).hypot(v.z);
    Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

/// Rotate model space so the requested view becomes paper XY.
pub(crate) fn projection_rotation(direction: &str) -> Option<Transform3> {
    let mut m = Transform3::identity().matrix;
    match direction {
        // Front: paper x = model x, paper y = model z.
        "FRONT" => {
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][1] = -1.0;
            m[2][2] = 0.0;
        }
        // Right: paper x = model y, paper y = model z.
        "RIGHT" => {
            m[0][0] = 0.0;
            m[0][1] = 1.0;
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][0] = -1.0;
            m[2][2] = 0.0;
        }
        // Left: paper x = -model y, paper y = model z.
        "LEFT" => {
            m[0][0] = 0.0;
            m[0][1] = -1.0;
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][0] = -1.0;
            m[2][2] = 0.0;
        }
        // Back: paper x = -model x, paper y = model z.
        "BACK" => {
            m[0][0] = -1.0;
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][1] = 1.0;
            m[2][2] = 0.0;
        }
        // Bottom: paper x = model x, paper y = -model y (seen from -Z).
        "BOTTOM" => {
            m[1][1] = -1.0;
            m[2][2] = -1.0;
        }
        // Isometric: sight (1, 1, 1)/√3, giving
        // paper x = (-x + y)/√2, paper y = (-x - y + 2z)/√6,
        // depth = (x + y + z)/√3. Model +Z points up on the paper.
        "ISO" => return Some(axis_view_rotation(unit(1.0, 1.0, 1.0))),
        // Dimetric: sight (1, 1, 0.5) normalised to (2/3, 2/3, 1/3),
        // paper x = (-x + y)/√2, paper y = (-x - y + 4z)/(3√2);
        // X/Y axes both project to √5/3, Z to 2√2/3.
        "DIMETRIC" => return Some(axis_view_rotation(unit(1.0, 1.0, 0.5))),
        // Trimetric: sight (1, 0.75, 0.5) normalised to (4, 3, 2)/√29,
        // paper x = (-3x + 4y)/5,
        // paper y = (-8x - 6y + 25z)/(5√29);
        // X/Y/Z project to √(13/29), √(20/29) and 5/√29.
        "TRIMETRIC" => return Some(axis_view_rotation(unit(1.0, 0.75, 0.5))),
        _ => return None,
    }
    Some(Transform3 { matrix: m })
}
