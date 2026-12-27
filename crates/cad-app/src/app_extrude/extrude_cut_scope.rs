//! Shared cutter-range arithmetic for `EXTRUDECUT` and feature-history replay.
//!
//! Both entry points extrude one XY-parallel profile along the Z normal toward
//! a target body. The blind form uses the requested depth verbatim and follows
//! the target centroid relative to the profile plane; `EXTRUDECUT SYMMETRIC
//! <total>` centres that total about the profile plane; the through-all form
//! reaches past the far side of the target with a margin and may be doubled
//! about the profile plane (mid-plane). Keeping the arithmetic in one pure
//! function makes the command and the rebuild replay agree exactly.
//!
//! Validation stays with the callers: `EXTRUDECUT` reports its own
//! `extrudecut.depth_invalid` / `extrudecut.distance_invalid` refusals, while
//! the rebuild reports `extrudecut.depth_invalid` for an invalid recorded blind
//! depth or symmetric width and `feature.rebuild_cut` for a non-positive
//! computed reach.

/// One resolved cutter placement about the profile plane.
pub(crate) struct CutScope {
    /// The extrusion magnitude along the profile normal.
    pub(crate) distance: f64,
    /// The sign on the Z axis: `1.0` for `+Z`, `-1.0` for `-Z`.
    pub(crate) direction_z: f64,
    /// Whether the cutter is centered about the profile plane (mid-plane).
    pub(crate) centered: bool,
}

/// Resolve the cutter for a profile plane at `profile_z` and a target spanning
/// `min_z..max_z`.
///
/// `requested = Some(distance)` with `symmetric = false` is the blind cut: the
/// cutter starts on the profile plane, extends the finite positive `distance`
/// along the normal, and follows the target centroid (`center_z - profile_z >=
/// -1e-12` picks `+Z`, so a centroid on the plane deterministically picks
/// `+Z`). `requested = Some(total)` with `symmetric = true` is a mid-plane cut
/// of that total width. `requested = None` is through-all: the one-sided
/// cutter reaches the far side plus the margin, while `symmetric` doubles that
/// through length about the profile plane.
pub(crate) fn resolve_cut_scope(
    profile_z: f64,
    min_z: f64,
    max_z: f64,
    requested: Option<f64>,
    symmetric: bool,
) -> CutScope {
    let margin = ((max_z - min_z).abs() * 0.25).max(1.0);
    let center_z = (min_z + max_z) * 0.5;
    if let Some(distance) = requested {
        if symmetric {
            return CutScope {
                distance,
                direction_z: 1.0,
                centered: true,
            };
        }
        let up = center_z - profile_z >= -1e-12;
        return CutScope {
            distance,
            direction_z: if up { 1.0 } else { -1.0 },
            centered: false,
        };
    }
    let up = profile_z <= center_z;
    if symmetric {
        let reach = (max_z - profile_z).abs().max((profile_z - min_z).abs());
        CutScope {
            distance: 2.0 * (reach + margin),
            direction_z: 1.0,
            centered: true,
        }
    } else {
        let reach = if up {
            (max_z - profile_z).abs()
        } else {
            (profile_z - min_z).abs()
        };
        CutScope {
            distance: reach + margin,
            direction_z: if up { 1.0 } else { -1.0 },
            centered: false,
        }
    }
}
