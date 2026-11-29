#![allow(unused_imports, unused_macros)]
use super::*;

/// One welded geometric edge, as point indices in the welder.
pub(crate) struct EdgeRecord {
    pub(crate) start: usize,
    pub(crate) end: usize,
}
/// A baked plane surface frame.
pub(crate) struct SurfaceRecord {
    pub(crate) origin: Point3,
    pub(crate) normal: Point3,
    pub(crate) u_dir: Point3,
}
pub(crate) struct BuiltLoop {
    /// Record index of this loop (assigned when the record layout is known).
    pub(crate) record: SatPointer,
    /// Next loop of the same face, or [`SatPointer::NULL`] for the last one.
    pub(crate) next: SatPointer,
    /// Ordinal of this loop's first coedge use.
    pub(crate) first_use: usize,
    /// `(coedge ordinal, forward relative to the canonical edge direction)`.
    pub(crate) coedges: Vec<(usize, bool)>,
}
pub(crate) struct BuiltFace {
    pub(crate) surface: SurfaceRecord,
    pub(crate) reversed: bool,
    /// Record index of the face's first loop (assigned with the layout).
    pub(crate) first_loop: SatPointer,
    pub(crate) loops: Vec<BuiltLoop>,
}
pub(crate) fn invalid(detail: String) -> AcisWriteRefusal {
    AcisWriteRefusal::Invalid(detail)
}
pub(crate) fn check_placement(placement: &BrepPlacement) -> Result<(), AcisWriteRefusal> {
    if !placement.scale.is_finite() || placement.scale <= 0.0 {
        return Err(AcisWriteRefusal::Placement);
    }
    if !finite(placement.translation) {
        return Err(AcisWriteRefusal::Placement);
    }
    // `M·Mᵀ = I` is the test for a rotation or reflection (no shear, uniform
    // scale). A non-similarity cannot be baked into points and unit directions.
    for (row, values) in placement.matrix.iter().enumerate() {
        for (column, other) in placement.matrix.iter().enumerate() {
            let dot: f64 = (0..3).map(|k| values[k] * other[k]).sum();
            let expected = if row == column { 1.0 } else { 0.0 };
            if (dot - expected).abs() > 1e-9 {
                return Err(AcisWriteRefusal::Placement);
            }
        }
    }
    // A reflection (`det < 0`) is a similarity by that test, but baking it would
    // turn the shell inside out: the same face loop would then wind clockwise
    // about its outward normal. Refuse it rather than pick a second normal
    // convention the reader would have to agree with.
    let m = &placement.matrix;
    let determinant = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if determinant.is_nan() || determinant <= 0.0 {
        return Err(AcisWriteRefusal::Placement);
    }
    Ok(())
}
/// Signed double area of one loop about the face plane normal.
///
/// The loop's Newell vector must lie in the face plane (a loop that does not is
/// not a boundary of this face) and must enclose area. The **sign** is checked
/// per face in [`check_face_orientation`], because an inner (hole) loop winds
/// the opposite way to its face's outer loop by construction.
pub(crate) fn loop_signed_area(
    face: &BrepFace,
    ring: &[Point3],
    normal: Point3,
) -> Result<f64, AcisWriteRefusal> {
    let area = newell(ring);
    let area_length = length(area);
    if !area_length.is_finite() || area_length <= 0.0 {
        return Err(invalid(format!(
            "face {} has a boundary loop that encloses no area; a degenerate loop is not a \
             writable boundary",
            face.id
        )));
    }
    let cosine = dot(area, normal) / area_length;
    if 1.0 - cosine.abs() > 1e-9 {
        return Err(invalid(format!(
            "face {} has a boundary loop that does not lie in its plane (Newell direction is \
             {cosine:.6} off the plane normal)",
            face.id
        )));
    }
    Ok(dot(area, normal))
}
/// The face's loops must enclose material on the side its sense claims.
///
/// The **outer** loop (the largest by absolute area) winds counter-clockwise
/// about the plane normal for a `forward` face and clockwise for a `reversed`
/// one. Inner loops wind the other way (a hole), and a face's net signed area is
/// therefore positive in its outward sense. Checking the outer loop is what
/// catches a single face written inside-out; a plain "every loop has the same
/// sign" rule would refuse every face with a hole.
pub(crate) fn check_face_orientation(
    face: &BrepFace,
    signed_areas: &[f64],
) -> Result<(), AcisWriteRefusal> {
    if signed_areas.is_empty() {
        return Err(invalid(format!("face {} has no loop", face.id)));
    }
    let required = if face.reversed { -1.0 } else { 1.0 };
    let outer = signed_areas
        .iter()
        .enumerate()
        .max_by(|left, right| {
            left.1
                .abs()
                .partial_cmp(&right.1.abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(index, _)| index)
        .unwrap_or(0);
    if signed_areas[outer] * required <= 0.0 {
        return Err(invalid(format!(
            "face {} has its outer boundary loop wound against the face's outward normal; the \
             face is inverted relative to the shell",
            face.id
        )));
    }
    let net: f64 = signed_areas.iter().sum();
    if net * required <= 0.0 {
        return Err(invalid(format!(
            "face {} has loops that enclose no net area in the face's outward sense; the hole \
             loops do not oppose the outer loop",
            face.id
        )));
    }
    Ok(())
}
/// Newell's area vector of a closed polygon ring; its direction is the ring's
/// normal and its length is twice the ring's area.
pub(crate) fn newell(ring: &[Point3]) -> Point3 {
    let mut normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[(index + 1) % ring.len()];
        normal.x += (a.y - b.y) * (a.z + b.z);
        normal.y += (a.z - b.z) * (a.x + b.x);
        normal.z += (a.x - b.x) * (a.y + b.y);
    }
    normal
}
/// Weld coincident points so one geometric point becomes one `point`/`vertex`.
///
/// A grid of cells one tolerance wide is searched in the 3×3×3 neighbourhood, so
/// a point that lands on the far side of a cell boundary still meets its
/// neighbour; the search stays O(1) per point instead of O(points²).
pub(crate) struct PointWelder {
    tolerance: f64,
    cell: f64,
    pub(crate) points: Vec<Point3>,
    grid: HashMap<(i64, i64, i64), Vec<usize>>,
}
impl PointWelder {
    pub(crate) fn new(tolerance: f64) -> Self {
        PointWelder {
            tolerance,
            cell: tolerance.max(f64::MIN_POSITIVE),
            points: Vec::new(),
            grid: HashMap::new(),
        }
    }

    pub(crate) fn weld(&mut self, point: Point3) -> Option<usize> {
        if !finite(point) {
            return None;
        }
        let cell = self.cell;
        let key = (
            (point.x / cell).floor(),
            (point.y / cell).floor(),
            (point.z / cell).floor(),
        );
        if !key.0.is_finite() || !key.1.is_finite() || !key.2.is_finite() {
            return None;
        }
        let key = (key.0 as i64, key.1 as i64, key.2 as i64);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let neighbor = (key.0 + dx, key.1 + dy, key.2 + dz);
                    if let Some(indices) = self.grid.get(&neighbor) {
                        for &index in indices {
                            if length(sub(self.points[index], point)) <= self.tolerance {
                                return Some(index);
                            }
                        }
                    }
                }
            }
        }
        let index = self.points.len();
        self.points.push(point);
        self.grid.entry(key).or_default().push(index);
        Some(index)
    }
}
pub(crate) fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn length(vector: Point3) -> f64 {
    (vector.x * vector.x + vector.y * vector.y + vector.z * vector.z).sqrt()
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
/// Unit vector; a vanished vector stays zero (callers check the length first).
pub(crate) fn unit(vector: Point3) -> Point3 {
    normalized(vector)
}
pub(crate) fn normalized(vector: Point3) -> Point3 {
    let length = length(vector);
    if length > 1e-12 {
        Point3 {
            x: vector.x / length,
            y: vector.y / length,
            z: vector.z / length,
        }
    } else {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}
