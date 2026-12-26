//! The vertical hole top plane and cut length for the explicit and `HOLE POINT`
//! forms.
//!
//! The explicit-centre form cuts from the body's display-bounding top
//! (`max.z`). The `POINT` form uses the selected sketch point's `z` as the
//! hole top plane only when that `z` lies **strictly** inside the body's
//! display-bounding z span (`min.z + 1e-9 < z < max.z - 1e-9`); a point on
//! either z bound, outside the span, or with a non-finite `z` keeps the body
//! top, which is exactly the pre-existing behaviour. The cut still runs along
//! world `-Z`; the blind depth stays relative to this top plane (no clamp to
//! the body bottom, matching the pre-existing blind-hole semantics), the
//! `THROUGH` length is the drop from this top to `min.z` plus the usual
//! margin, and the `CBORE`/`CSINK` positions and the `THREAD` circle all
//! derive from the same `top_z`.

/// Strict-interior tolerance for the `POINT` z test.
const POINT_Z_EPSILON: f64 = 1e-9;

/// The hole top plane for the explicit (`None`) and `POINT` (`Some(z)`) forms.
pub(super) fn top_z(point_z: Option<f64>, min_z: f64, max_z: f64) -> f64 {
    match point_z {
        Some(z) if z > min_z + POINT_Z_EPSILON && z < max_z - POINT_Z_EPSILON => z,
        _ => max_z,
    }
}

/// The vertical cut length from `top_z` toward `-Z`: the validated blind
/// depth as given, or for `THROUGH` the drop `(top_z - min_z).abs()` plus
/// `max(drop * 0.25, 1.0)`.
pub(super) fn vertical_distance(top_z: f64, min_z: f64, blind_depth: Option<f64>) -> f64 {
    match blind_depth {
        Some(depth) => depth,
        None => {
            let drop = (top_z - min_z).abs();
            let margin = (drop * 0.25).max(1.0);
            drop + margin
        }
    }
}
