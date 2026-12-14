#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Point3>,
    pub triangles: Vec<[u32; 3]>,
    pub normals: Vec<Point3>,
    pub face_sources: Vec<Option<SubElementId>>,
    /// Optional per-vertex sRGB colours, one byte per channel.
    ///
    /// Empty (the default) means "no vertex colour": the renderer falls back to
    /// the batch's uniform colour. When non-empty it must be exactly
    /// `vertices.len()` long; this is the channel a gradient HATCH uses to bake
    /// its per-stop colours into geometry so no texture path is needed. Bytes
    /// are used rather than floats so the domain stays independent of the
    /// renderer's colour conventions.
    pub colors: Vec<[u8; 3]>,
    /// Per-vertex UV0, one pair per entry of [`Self::vertices`]; empty = no UV.
    ///
    /// The uniform invariant is `uvs.is_empty() || uvs.len() == vertices.len()`
    /// (enforced by `cad-db`'s geometry validation). `f64` only to match
    /// [`Point3`] and the ymodel `VecF64x2` field kind; the GPU side converts to
    /// `f32`. Only UV0 exists: no per-corner UV, no second set, no UV transform
    /// (ADR-0038 D1).
    pub uvs: Vec<[f64; 2]>,
    /// The document-owned base-colour texture key, or `None` for an untextured
    /// mesh (ADR-0038 D2).
    ///
    /// The string is a **logical key**, never a platform path: the bytes live in
    /// `cad-db` and in a `.ymodel` `textures/<key>` entry, so saving/reopening
    /// or switching carriers does not depend on the source file still existing.
    /// The only accepted form is `<32 lowercase hex>.png|.jpg`, see
    /// [`is_valid_texture_key`]. A texture is meaningless without UVs, so
    /// `texture.is_some()` requires a non-empty [`Self::uvs`]; validation refuses
    /// the combination instead of ignoring the texture.
    pub texture: Option<String>,
    /// The PBR channels the source declared, or `None` for "the source declared
    /// no PBR" (ADR-0039 D1).
    ///
    /// `None` is **not** "the default material": a glTF material that only has a
    /// base colour stays `None` and keeps the existing shading path, because
    /// applying glTF's spec defaults would fabricate a look the source never
    /// asked for. All PBR texture slots are document texture keys sampled through
    /// UV0, so `pbr` with any texture requires a non-empty [`Self::uvs`].
    pub pbr: Option<MeshPbr>,
}
/// A stable, geometry-derived identity for one mesh edge (P-MESH-2).
///
/// The key is the two endpoint positions, canonicalised (`-0.0` == `0.0`) and
/// sorted, written as exact IEEE-754 bits. It is persistent for as long as the
/// edge's endpoints do not move: a picked edge can be stored in a
/// `SelectionRef.sub_element` and resolved again by recomputing the keys of the
/// mesh's welded edges. It is deliberately derivable without a schema field, so
/// `.ymodel` does not change; a moved endpoint produces a new key.
pub fn mesh_edge_key(a: Point3, b: Point3) -> String {
    let key = |point: Point3| {
        (
            canonical_edge_bits(point.x),
            canonical_edge_bits(point.y),
            canonical_edge_bits(point.z),
        )
    };
    let (ka, kb) = (key(a), key(b));
    let (lo, hi) = if ka <= kb { (ka, kb) } else { (kb, ka) };
    format!(
        "mesh:edge:{:016x}{:016x}{:016x}:{:016x}{:016x}{:016x}",
        lo.0, lo.1, lo.2, hi.0, hi.1, hi.2
    )
}
pub(crate) fn canonical_edge_bits(value: f64) -> u64 {
    if value == 0.0 {
        0.0f64.to_bits()
    } else {
        value.to_bits()
    }
}

// ---------------------------------------------------------------------------
// Defaults and helpers.
//
// The contract types above are intentionally plain data; these impls provide
// the neutral defaults the rest of the system builds on. They deliberately do
// not encode policy (e.g. no unit is assumed to be millimetres).
// ---------------------------------------------------------------------------
impl Default for TolerancePolicy {
    fn default() -> Self {
        TolerancePolicy {
            // world-space predicate tolerance; scales with coordinate magnitude
            computation_world: 1e-9,
            // topology join tolerance (larger than the predicate tolerance)
            topology_world: 1e-6,
            // display discretisation budget in logical pixels
            display_pixels: 0.6,
            // object-snap/candidate radius in logical pixels (APERTURE analogue;
            // AutoCAD's initial APERTURE is 10, ours is 12)
            interaction_logical_pixels: 12.0,
            // pick + selection-preview (hover) radius in logical pixels (the
            // AutoCAD PICKBOX default of 3)
            pickbox_logical_pixels: 3.0,
            // decimal places for user-facing numbers
            formatting_decimals: 3,
        }
    }
}
impl Default for UnitContext {
    fn default() -> Self {
        UnitContext {
            source: Unit::DrawingUnits,
            display: Unit::DrawingUnits,
            display_per_source: None,
            decimal_places: 3,
        }
    }
}
impl UnitContext {
    /// Unknown units: values are drawing units, never assumed millimetres.
    pub fn drawing_units() -> Self {
        Self::default()
    }

    /// A known unit context where one source unit equals one metre.
    pub fn from_meter() -> Self {
        UnitContext {
            source: Unit::Meter,
            display: Unit::Meter,
            display_per_source: Some(1.0),
            decimal_places: 3,
        }
    }

    /// Human-facing unit label.
    pub fn label(&self) -> &'static str {
        match self.display {
            Unit::DrawingUnits => "drawing units",
            Unit::Millimeter => "mm",
            Unit::Centimeter => "cm",
            Unit::Meter => "m",
            Unit::Inch => "in",
            Unit::Foot => "ft",
        }
    }

    /// Convert a finite source length using a known, finite, positive ratio.
    /// Unknown or invalid ratios and non-finite results return `None`.
    pub fn to_display(&self, source_value: f64) -> Option<f64> {
        let ratio = self.display_per_source?;
        if !source_value.is_finite() || !ratio.is_finite() || ratio <= 0.0 {
            return None;
        }
        let value = source_value * ratio;
        value.is_finite().then_some(value)
    }
}
impl Transform3 {
    pub fn identity() -> Self {
        let mut m = [[0.0f64; 4]; 4];
        m[0][0] = 1.0;
        m[1][1] = 1.0;
        m[2][2] = 1.0;
        m[3][3] = 1.0;
        Transform3 { matrix: m }
    }

    pub fn translation(t: Point3) -> Self {
        let mut m = Self::identity().matrix;
        m[0][3] = t.x;
        m[1][3] = t.y;
        m[2][3] = t.z;
        Transform3 { matrix: m }
    }

    /// Uniform scale about the origin.
    pub fn scale(s: f64) -> Self {
        let mut m = Self::identity().matrix;
        m[0][0] = s;
        m[1][1] = s;
        m[2][2] = s;
        Transform3 { matrix: m }
    }

    /// Reflection across the world plane `x = 0`, `y = 0` or `z = 0`.
    ///
    /// The linear part negates exactly one component and leaves the other two
    /// untouched, so the map is affine, finite and orientation-reversing
    /// (`det = -1`). A reflection is a similarity, so circles, arcs, ellipses
    /// and exact bodies keep an honest image when the caller uses a mirror-aware
    /// path.
    pub fn reflection_axis(axis: WorldAxis) -> Self {
        let mut m = Self::identity().matrix;
        let component = axis.component();
        m[component][component] = -1.0;
        Transform3 { matrix: m }
    }

    /// Right-handed rotation by `radians` about the world axis through `base`.
    ///
    /// Built as `T(base) ∘ R(axis, radians) ∘ T(−base)`: the rotation matrix is
    /// the standard Rodrigues form, and the translation column is
    /// `base − R·base` so `base` is a fixed point. A rotation is a proper
    /// similarity (`det = +1`), so the generic transform surface keeps arcs,
    /// ellipses, circles and exact bodies exact.
    pub fn rotation_axis(axis: WorldAxis, radians: f64, base: Point3) -> Self {
        let (sin, cos) = radians.sin_cos();
        let mut linear = [[0.0f64; 3]; 3];
        match axis {
            WorldAxis::X => {
                linear[0][0] = 1.0;
                linear[1][1] = cos;
                linear[1][2] = -sin;
                linear[2][1] = sin;
                linear[2][2] = cos;
            }
            WorldAxis::Y => {
                linear[0][0] = cos;
                linear[0][2] = sin;
                linear[1][1] = 1.0;
                linear[2][0] = -sin;
                linear[2][2] = cos;
            }
            WorldAxis::Z => {
                linear[0][0] = cos;
                linear[0][1] = -sin;
                linear[1][0] = sin;
                linear[1][1] = cos;
                linear[2][2] = 1.0;
            }
        }
        let mut m = [[0.0f64; 4]; 4];
        for (row, values) in linear.iter().enumerate() {
            for (column, value) in values.iter().enumerate() {
                m[row][column] = *value;
            }
        }
        m[3][3] = 1.0;
        // Column-major translation: `base - R·base`.
        let rotated_base = [
            linear[0][0] * base.x + linear[0][1] * base.y + linear[0][2] * base.z,
            linear[1][0] * base.x + linear[1][1] * base.y + linear[1][2] * base.z,
            linear[2][0] * base.x + linear[2][1] * base.y + linear[2][2] * base.z,
        ];
        m[0][3] = base.x - rotated_base[0];
        m[1][3] = base.y - rotated_base[1];
        m[2][3] = base.z - rotated_base[2];
        Transform3 { matrix: m }
    }

    /// Build a transform from two linear basis vectors and an origin.
    ///
    /// Column 0 is `x`, column 1 is `y`, the translation is `origin`, and column
    /// 2 is `normalize(cross(x, y))` so the frame is right-handed with a unit
    /// plane normal. The unit square `(s, t)` with `s, t` in `[0, 1]` therefore
    /// maps to `origin + x*s + y*t`.
    ///
    /// A degenerate pair (zero-length or non-finite cross product) leaves the Z
    /// column at zero rather than inventing an axis; callers that need a defined
    /// plane normal must reject that case before using the result.
    pub fn from_basis(x: Point3, y: Point3, origin: Point3) -> Self {
        let normal = {
            let c = Point3 {
                x: x.y * y.z - x.z * y.y,
                y: x.z * y.x - x.x * y.z,
                z: x.x * y.y - x.y * y.x,
            };
            let len = c.x.hypot(c.y).hypot(c.z);
            if len.is_finite() && len > 1e-24 {
                Point3 {
                    x: c.x / len,
                    y: c.y / len,
                    z: c.z / len,
                }
            } else {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                }
            }
        };
        let mut m = [[0.0f64; 4]; 4];
        m[0][0] = x.x;
        m[1][0] = x.y;
        m[2][0] = x.z;
        m[0][1] = y.x;
        m[1][1] = y.y;
        m[2][1] = y.z;
        m[0][2] = normal.x;
        m[1][2] = normal.y;
        m[2][2] = normal.z;
        m[0][3] = origin.x;
        m[1][3] = origin.y;
        m[2][3] = origin.z;
        m[3][3] = 1.0;
        Transform3 { matrix: m }
    }

    /// Compose: apply `rhs` first, then `self`.
    pub fn matrix_mul(&self, rhs: &Transform3) -> Transform3 {
        let mut out = [[0.0f64; 4]; 4];
        for (r, row) in out.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                let mut acc = 0.0;
                for k in 0..4 {
                    acc += self.matrix[r][k] * rhs.matrix[k][c];
                }
                *cell = acc;
            }
        }
        Transform3 { matrix: out }
    }

    pub fn apply_point(&self, p: Point3) -> Point3 {
        let m = &self.matrix;
        Point3 {
            x: m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + m[0][3],
            y: m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + m[1][3],
            z: m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + m[2][3],
        }
    }

    /// Apply only the 3x3 linear part of the transform to a direction/vector:
    /// no translation is added.
    ///
    /// For a point `p`, `apply_point(p) == apply_vector(p) + translation`, and a
    /// vector is invariant under the translation column. This is what an affine
    /// map does to a direction (for example a conic's semi-diameter axes): `M·v`.
    pub fn apply_vector(&self, v: Point3) -> Point3 {
        let m = &self.matrix;
        Point3 {
            x: m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
            y: m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
            z: m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
        }
    }

    /// Determinant of the 3x3 linear part (translation excluded).
    ///
    /// Used to reject singular mappings that cannot be inverted (audit B10).
    pub fn determinant(&self) -> f64 {
        let m = &self.matrix;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }

    /// The affine inverse, or `None` when it does not exist.
    ///
    /// Only affine transforms are invertible here: the last matrix row must be
    /// exactly `[0, 0, 0, 1]`, the 3x3 linear part must be non-singular, and
    /// every result entry must be finite. A singular, non-affine or non-finite
    /// transform returns `None` instead of an invented matrix, so callers that
    /// need a defined inverse (mapping a world point back into a block's own
    /// space, for example) must handle the refusal explicitly.
    pub fn inverse(&self) -> Option<Transform3> {
        let m = &self.matrix;
        if m[3] != [0.0, 0.0, 0.0, 1.0] {
            return None;
        }
        let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
        let (d, e, f) = (m[1][0], m[1][1], m[1][2]);
        let (g, h, i) = (m[2][0], m[2][1], m[2][2]);
        let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
        if !det.is_finite() || det.abs() <= 1e-300 {
            return None;
        }
        let inv_det = 1.0 / det;
        let linear = [
            [
                (e * i - f * h) * inv_det,
                (c * h - b * i) * inv_det,
                (b * f - c * e) * inv_det,
            ],
            [
                (f * g - d * i) * inv_det,
                (a * i - c * g) * inv_det,
                (c * d - a * f) * inv_det,
            ],
            [
                (d * h - e * g) * inv_det,
                (b * g - a * h) * inv_det,
                (a * e - b * d) * inv_det,
            ],
        ];
        let translation = [m[0][3], m[1][3], m[2][3]];
        let mut out = [[0.0f64; 4]; 4];
        for (row, values) in linear.iter().enumerate() {
            out[row][..3].copy_from_slice(values);
            out[row][3] = -(values[0] * translation[0]
                + values[1] * translation[1]
                + values[2] * translation[2]);
        }
        out[3][3] = 1.0;
        let inverse = Transform3 { matrix: out };
        inverse
            .matrix
            .iter()
            .flatten()
            .all(|value| value.is_finite())
            .then_some(inverse)
    }

    /// Whether the 3x3 linear part is a similarity (uniform scale + rotation +
    /// optional mirror), i.e. it maps every circle to a circle.
    ///
    /// Judgment is ratio-based so it is independent of the transform's scale:
    /// the three column lengths must agree with each other and the columns must
    /// be mutually orthogonal. A non-uniform scale, shear or singular matrix is
    /// not uniform. This is the predicate a caller must use before assuming a
    /// `Circle`/`Arc` stays a circle (audit B23).
    /// Invalid (negative or non-finite) relative tolerances are rejected.
    pub fn is_uniform_scale(&self, tolerance: f64) -> bool {
        let scale = self.max_scale();
        if !scale.is_finite() || scale <= 0.0 || !tolerance.is_finite() || tolerance < 0.0 {
            return false;
        }
        let m = &self.matrix;
        // Normalise before squaring to avoid overflow and underflow at extreme
        // finite scales. Every normalised component has magnitude at most one.
        let col = |i: usize| Point3 {
            x: m[0][i] / scale,
            y: m[1][i] / scale,
            z: m[2][i] / scale,
        };
        let c0 = col(0);
        let c1 = col(1);
        let c2 = col(2);
        let dot3 = |a: Point3, b: Point3| a.x * b.x + a.y * b.y + a.z * b.z;
        let l0 = dot3(c0, c0).sqrt();
        let l1 = dot3(c1, c1).sqrt();
        let l2 = dot3(c2, c2).sqrt();
        if l0 == 0.0 || l1 == 0.0 || l2 == 0.0 {
            return false;
        }
        let det = c0.x * (c1.y * c2.z - c1.z * c2.y) - c1.x * (c0.y * c2.z - c0.z * c2.y)
            + c2.x * (c0.y * c1.z - c0.z * c1.y);
        if det == 0.0 {
            return false;
        }
        let rel = |a: f64, b: f64| (a - b).abs();
        if rel(l0, l1) > tolerance || rel(l1, l2) > tolerance {
            return false;
        }
        // The columns are already relative to the overall scale.
        let ortho = |a: Point3, b: Point3| dot3(a, b).abs() <= tolerance;
        ortho(c0, c1) && ortho(c1, c2) && ortho(c0, c2)
    }

    /// Largest absolute coefficient of the 3x3 linear part.
    /// This normalises scale comparisons; it is not an operator-norm bound for
    /// arbitrary rotations or shears. Non-finite coefficients are propagated.
    pub fn max_scale(&self) -> f64 {
        let m = &self.matrix;
        let mut max = 0.0f64;
        for (i, j) in [
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 0),
            (1, 1),
            (1, 2),
            (2, 0),
            (2, 1),
            (2, 2),
        ] {
            if m[i][j].is_nan() {
                return f64::NAN;
            }
            max = max.max(m[i][j].abs());
        }
        max
    }
}
