//! Hard-edged cast shadows from the document sun (native wgpu backend).
//!
//! This module is deliberately **pure**: the light-space orthographic frustum,
//! the per-object light matrix and the 80-byte shadow uniform are computed here
//! (no wgpu types), so the planner and the shader layout can be fenced without a
//! GPU. The renderer owns the texture, sampler and pipelines (see
//! `renderer_impl::shadow`).
//!
//! # Scope
//!
//! A single directional light (the document's sun) and a single 2048×2048
//! `Depth32Float` map. Hard edges only, 3×3 PCF at sample time, no ground-plane
//! catcher, no soft shadows, no per-face flags. The pass is only planned when
//! the host reports `cast_shadows` **and** the frame is a 3D projection; an empty
//! or 2D scene plans no pass.
//!
//! # Why a per-object matrix
//!
//! Batch/chunk vertices are stored in a bounded local space (`world - origin`)
//! so large drawing coordinates keep f32 precision (see the fixed-point stream
//! builders). The shadow vertex stage therefore transforms a local position with
//! `light_view_proj * T(origin)`, exactly like the visible camera uniform uses
//! `camera_vp * T(origin)`. The light view-projection itself is shared; only
//! the last column differs per batch/chunk.

use super::*;

/// Side length of the single shadow map, in texels. 2048² `Depth32Float` is
/// 16 MiB, allocated only when the document asks for cast shadows.
pub(crate) const SHADOW_MAP_SIZE: u32 = 2048;

/// One texel in shadow-map UV space (`1 / SHADOW_MAP_SIZE`).
pub(crate) const SHADOW_TEXEL: f32 = 1.0 / SHADOW_MAP_SIZE as f32;

/// Bytes of one shadow uniform: `mat4x4<f32>` (64) + one `vec4<f32>` (16).
/// Deliberately separate from the 192-byte `Camera` uniform; the shared camera
/// layout is pinned by `tests/wgsl_validation.rs`.
pub(crate) const SHADOW_UNIFORM_BYTES: u32 = 80;

/// Whether this frame plans a cast-shadow pass.
///
/// `cast_shadows` is the host-resolved display flag (already 3D-gated at the
/// host), `is_3d` is the renderer's own projection gate, `sun` is the document
/// sun direction, and `has_mesh` says the accepted page contains mesh geometry.
/// Every condition is required: a 2D view, an empty page or no sun plans no
/// pass (the main shaders then bind the disabled shadow group and return a
/// factor of exactly `1.0`).
pub(crate) fn shadow_pass_enabled(
    cast_shadows: bool,
    is_3d: bool,
    sun: Option<[f32; 3]>,
    has_mesh: bool,
) -> bool {
    cast_shadows && is_3d && sun.is_some() && has_mesh
}

/// Resolve the final accelerated-tier decision.
///
/// Cast shadows force the universal per-run organisation: the pulled pipelines
/// do not sample the shadow map, so letting an accelerated frame through would
/// silently draw an unshadowed image. This is a named rule rather than an
/// inline `&&` so the planner contract can be tested without a GPU.
pub(crate) fn resolve_use_pulled(
    pulled_ready: bool,
    all_accepted_converted: bool,
    cast_shadows: bool,
) -> bool {
    pulled_ready && all_accepted_converted && !cast_shadows
}

/// The light-space orthographic view-projection for `aabb`, as a column-major
/// WGSL `mat4x4<f32>` mapping **world** space to light clip space.
///
/// `sun` is the unit vector *toward* the sun; the virtual light camera sits
/// `2·radius` along that vector from the AABB centre and looks back at it. The
/// orthographic box is the containing sphere (`radius`) padded by 2%, and the
/// depth range is `[0, 4·radius]` so every corner of the AABB is inside it.
///
/// `None` for a non-finite/inverted/empty AABB or a degenerate sun vector: the
/// caller then skips the pass instead of drawing garbage.
pub(crate) fn shadow_light_matrix(aabb: WorldAabb, sun: [f32; 3]) -> Option<[f32; 16]> {
    if !aabb.is_finite_for_shadow() || aabb.is_inverted_for_shadow() {
        return None;
    }
    let light = [f64::from(sun[0]), f64::from(sun[1]), f64::from(sun[2])];
    let length = (light[0] * light[0] + light[1] * light[1] + light[2] * light[2]).sqrt();
    if !length.is_finite() || length <= 1e-9 {
        return None;
    }
    let light = [light[0] / length, light[1] / length, light[2] / length];
    let center = [
        (aabb.min[0] + aabb.max[0]) * 0.5,
        (aabb.min[1] + aabb.max[1]) * 0.5,
        (aabb.min[2] + aabb.max[2]) * 0.5,
    ];
    let dx = aabb.max[0] - aabb.min[0];
    let dy = aabb.max[1] - aabb.min[1];
    let dz = aabb.max[2] - aabb.min[2];
    let radius = 0.5 * (dx * dx + dy * dy + dz * dz).sqrt();
    if !radius.is_finite() || radius <= 1e-9 {
        return None;
    }
    let distance = 2.0 * radius;
    let far = 4.0 * radius;
    if !far.is_finite() || far <= 0.0 {
        return None;
    }
    let eye = [
        center[0] + light[0] * distance,
        center[1] + light[1] * distance,
        center[2] + light[2] * distance,
    ];
    // `z` is the direction from the scene toward the light (the virtual camera
    // looks along `-z`, matching the right-handed look-at convention the visible
    // camera uses). Pick the up hint that is least parallel to it.
    let up_hint = if light[2].abs() > 0.99 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let x = cross(up_hint, light);
    let x_len = dot(x, x).sqrt();
    if !x_len.is_finite() || x_len <= 1e-9 {
        return None;
    }
    let x = [x[0] / x_len, x[1] / x_len, x[2] / x_len];
    let y = cross(light, x);
    let half_extent = radius * 1.02;
    let sx = 1.0 / half_extent;
    let sy = 1.0 / half_extent;
    // Standard wgpu orthographic depth map: distance 0 → z 0, distance far → 1.
    let sz = -1.0 / far;
    // View-space translation is `-R·eye`; the projection scales x/y and z.
    let tx = sx * -dot(x, eye);
    let ty = sy * -dot(y, eye);
    let tz = sz * -dot(light, eye);
    let values = [
        sx * x[0],
        sy * y[0],
        sz * light[0],
        0.0,
        sx * x[1],
        sy * y[1],
        sz * light[1],
        0.0,
        sx * x[2],
        sy * y[2],
        sz * light[2],
        0.0,
        tx,
        ty,
        tz,
        1.0,
    ];
    values
        .iter()
        .all(|v| v.is_finite())
        .then(|| values.map(|v| v as f32))
}

/// Fold a batch/chunk origin into the shared light matrix: `L * T(origin)`.
///
/// The result transforms a stored local position directly to light clip space.
pub(crate) fn shadow_object_matrix(light: &[f32; 16], origin: [f64; 3]) -> [f32; 16] {
    let column = |index: usize| f64::from(light[index]);
    let tx = column(0) * origin[0] + column(4) * origin[1] + column(8) * origin[2] + column(12);
    let ty = column(1) * origin[0] + column(5) * origin[1] + column(9) * origin[2] + column(13);
    let tz = column(2) * origin[0] + column(6) * origin[1] + column(10) * origin[2] + column(14);
    let tw = column(3) * origin[0] + column(7) * origin[1] + column(11) * origin[2] + column(15);
    let mut matrix = *light;
    matrix[12] = tx as f32;
    matrix[13] = ty as f32;
    matrix[14] = tz as f32;
    matrix[15] = tw as f32;
    matrix
}

/// Pack one shadow uniform: the per-object light matrix and
/// `[texel_x, texel_y, enabled, 0]`.
pub(crate) fn shadow_uniform_bytes(
    matrix: &[f32; 16],
    texel: f32,
    enabled: bool,
) -> [u8; SHADOW_UNIFORM_BYTES as usize] {
    let mut bytes = [0u8; SHADOW_UNIFORM_BYTES as usize];
    for (index, value) in matrix.iter().enumerate() {
        bytes[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    let params = [texel, texel, if enabled { 1.0 } else { 0.0 }, 0.0];
    for (index, value) in params.iter().enumerate() {
        let at = 64 + index * 4;
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// Union two world AABBs, ignoring a non-finite/empty side.
pub(crate) fn union_aabb(a: Option<WorldAabb>, b: WorldAabb) -> Option<WorldAabb> {
    let b_ok = b.is_finite_for_shadow() && !b.is_inverted_for_shadow();
    let Some(a) = a else {
        return b_ok.then_some(b);
    };
    if !b_ok {
        return Some(a);
    }
    Some(WorldAabb {
        min: [
            a.min[0].min(b.min[0]),
            a.min[1].min(b.min[1]),
            a.min[2].min(b.min[2]),
        ],
        max: [
            a.max[0].max(b.max[0]),
            a.max[1].max(b.max[1]),
            a.max[2].max(b.max[2]),
        ],
    })
}

/// Private shadow-local predicates.
///
/// `WorldAabb`'s own helpers are private to `cull`, and its `NEVER_CULLED`
/// value is test-only, so shadow planning has its own explicit finite/inverted
/// rule rather than reaching through the cull module.
impl WorldAabb {
    fn is_finite_for_shadow(self) -> bool {
        self.min.iter().all(|c| c.is_finite()) && self.max.iter().all(|c| c.is_finite())
    }

    fn is_inverted_for_shadow(self) -> bool {
        (0..3).any(|axis| self.min[axis] > self.max[axis])
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aabb(min: [f64; 3], max: [f64; 3]) -> WorldAabb {
        WorldAabb { min, max }
    }

    fn project(matrix: &[f32; 16], point: [f64; 3]) -> [f64; 3] {
        let m = matrix.map(f64::from);
        let x = m[0] * point[0] + m[4] * point[1] + m[8] * point[2] + m[12];
        let y = m[1] * point[0] + m[5] * point[1] + m[9] * point[2] + m[13];
        let z = m[2] * point[0] + m[6] * point[1] + m[10] * point[2] + m[14];
        let w = m[3] * point[0] + m[7] * point[1] + m[11] * point[2] + m[15];
        [x / w, y / w, z / w]
    }

    #[test]
    fn pass_is_planned_only_for_cast_on_3d_with_a_sun_and_mesh() {
        let sun = Some([0.0, 0.0, 1.0]);
        assert!(shadow_pass_enabled(true, true, sun, true));
        assert!(!shadow_pass_enabled(false, true, sun, true));
        assert!(!shadow_pass_enabled(true, false, sun, true));
        assert!(!shadow_pass_enabled(true, true, None, true));
        assert!(!shadow_pass_enabled(true, true, sun, false));
    }

    #[test]
    fn cast_shadows_force_the_universal_tier() {
        assert!(resolve_use_pulled(true, true, false));
        assert!(!resolve_use_pulled(true, true, true));
        assert!(!resolve_use_pulled(false, true, false));
        assert!(!resolve_use_pulled(true, false, false));
    }

    #[test]
    fn light_matrix_maps_the_union_box_inside_the_unit_cube() {
        let box_ = aabb([-2.0, -1.0, -3.0], [4.0, 5.0, 2.0]);
        let matrix = shadow_light_matrix(box_, [0.4, -0.5, 0.75]).expect("usable box");
        // Every corner of the box must land inside the clip cube; this is the
        // whole point of the containing sphere + padded ortho box.
        for x in [box_.min[0], box_.max[0]] {
            for y in [box_.min[1], box_.max[1]] {
                for z in [box_.min[2], box_.max[2]] {
                    let clip = project(&matrix, [x, y, z]);
                    assert!(
                        (-1.0001..=1.0001).contains(&clip[0])
                            && (-1.0001..=1.0001).contains(&clip[1])
                            && (0.0..=1.0).contains(&clip[2]),
                        "corner {x},{y},{z} projected to {clip:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn degenerate_inputs_plan_no_pass() {
        assert!(
            shadow_light_matrix(aabb([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), [0.0, 0.0, 1.0]).is_none()
        );
        assert!(
            shadow_light_matrix(aabb([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]), [0.0, 0.0, 0.0]).is_none()
        );
        assert!(
            shadow_light_matrix(aabb([f64::NAN, 0.0, 0.0], [1.0, 1.0, 1.0]), [0.0, 0.0, 1.0])
                .is_none()
        );
    }

    #[test]
    fn object_matrix_folds_the_local_origin_into_the_light_transform() {
        let light = shadow_light_matrix(
            aabb([-10.0, -10.0, -10.0], [10.0, 10.0, 10.0]),
            [0.0, 0.0, 1.0],
        )
        .expect("usable");
        let origin = [3.5, -2.25, 1.0];
        let object = shadow_object_matrix(&light, origin);
        // local p → L*(p + origin), exactly as the shared matrix plus the origin.
        for point in [[0.0, 0.0, 0.0], [1.0, -2.0, 0.5]] {
            let direct = project(
                &light,
                [
                    point[0] + origin[0],
                    point[1] + origin[1],
                    point[2] + origin[2],
                ],
            );
            let folded = project(&object, [point[0], point[1], point[2]]);
            for axis in 0..3 {
                assert!(
                    (direct[axis] - folded[axis]).abs() < 1e-5,
                    "axis {axis}: direct {direct:?} vs folded {folded:?}"
                );
            }
        }
    }

    #[test]
    fn shadow_uniform_is_exactly_eighty_bytes_with_the_matrix_little_endian() {
        let mut matrix = [0.0f32; 16];
        matrix[12] = 7.5;
        let bytes = shadow_uniform_bytes(&matrix, SHADOW_TEXEL, true);
        assert_eq!(bytes.len(), SHADOW_UNIFORM_BYTES as usize);
        assert_eq!(&bytes[48..52], &7.5f32.to_le_bytes());
        assert_eq!(&bytes[64..68], &SHADOW_TEXEL.to_le_bytes());
        assert_eq!(&bytes[68..72], &SHADOW_TEXEL.to_le_bytes());
        assert_eq!(&bytes[72..76], &1.0f32.to_le_bytes());
        let off = shadow_uniform_bytes(&matrix, SHADOW_TEXEL, false);
        assert_eq!(&off[72..76], &0.0f32.to_le_bytes());
    }

    #[test]
    fn union_ignores_empty_boxes_and_accumulates_real_ones() {
        assert_eq!(
            union_aabb(None, aabb([1.0, 2.0, 3.0], [4.0, 5.0, 6.0])),
            Some(aabb([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))
        );
        let first = aabb([-1.0, -1.0, -1.0], [0.0, 0.0, 0.0]);
        let second = aabb([-2.0, -3.0, -4.0], [5.0, 1.0, 2.0]);
        assert_eq!(
            union_aabb(Some(first), second),
            Some(aabb([-2.0, -3.0, -4.0], [5.0, 1.0, 2.0]))
        );
        let invalid = aabb([1.0, 1.0, 1.0], [0.0, 0.0, 0.0]);
        assert_eq!(union_aabb(Some(first), invalid), Some(first));
    }
}
