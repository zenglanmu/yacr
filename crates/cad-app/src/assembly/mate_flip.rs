#![allow(unused_imports, unused_macros)]
use super::*;

/// The placement delta for an angle/perpendicular mate over face/edge
/// directions or two linear (axis/edge) references. Unflipped keeps the side
/// the second reference is on; a flipped solve mirrors the requested sweep to
/// the other side of the first reference. A 0° or 180° angle has no other side
/// and returns `None`.
pub(crate) fn angle_side_delta(
    kind: MateKind,
    value: Option<f64>,
    first_direction: Point3,
    second_direction: Point3,
    second_anchor: Point3,
    flipped: bool,
) -> Option<Transform3> {
    let radians = match kind {
        MateKind::Angle => value
            .filter(|v| v.is_finite() && (0.0..=180.0).contains(v))?
            .to_radians(),
        _ => std::f64::consts::FRAC_PI_2,
    };
    let sweep = if flipped {
        if radians.sin().abs() < 1e-12 {
            return None;
        }
        -radians
    } else {
        radians
    };
    let target = direction_at_angle(first_direction, second_direction, sweep)?;
    let rotation = rotation_between(second_direction, target)?;
    Some(rotated_about(second_anchor, &rotation))
}

/// The placement delta that puts the second component on the opposite side of
/// the first at the same separation: the current separation direction is
/// mirrored, so a solved pair moves from `first + d*value` to
/// `first - d*value`. A zero separation has no side (`None`).
pub(crate) fn distance_flip_delta(
    first: &cad_db::DbEntity,
    second: &cad_db::DbEntity,
    value: f64,
) -> Option<Transform3> {
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    let from = component_insertion(first)?;
    let at = component_insertion(second)?;
    let mut dir = Point3 {
        x: at.x - from.x,
        y: at.y - from.y,
        z: at.z - from.z,
    };
    let len = dir.x.hypot(dir.y).hypot(dir.z);
    if !len.is_finite() {
        return None;
    }
    dir = if len > 1e-12 {
        Point3 {
            x: dir.x / len,
            y: dir.y / len,
            z: dir.z / len,
        }
    } else {
        local_x(first)
    };
    let target = Point3 {
        x: from.x - dir.x * value,
        y: from.y - dir.y * value,
        z: from.z - dir.z * value,
    };
    Some(Transform3::translation(Point3 {
        x: target.x - at.x,
        y: target.y - at.y,
        z: target.z - at.z,
    }))
}

/// The one-shot placement delta for the angle, perpendicular or distance mate
/// `MATEFLIP` toggles (a whole-component distance or a distance between two
/// planar B-rep faces, two cylindrical/conical axes, two linear mesh edges, a
/// cylindrical/conical axis and a linear mesh edge, a planar face and a
/// parallel axis or a linear edge, a cylindrical/conical axis or linear mesh
/// edge and a spherical face centre, a planar face and a spherical face
/// centre, or two spherical face centres — the last has no other side and
/// returns `None`).
///
/// The "other side" of an angle/perpendicular mate is a mirror of the current
/// direction, and the other side of a distance mate is a mirror of the current
/// offset. Both mirrors have no fixed point — applying the same rule again
/// moves the component straight back — so they are not steady-state
/// constraints: the command applies this delta once and the solver keeps the
/// side the geometry is on (see `solved_mate_entities`). `None` means the mate
/// has no flipped solution: an unresolvable reference, a 0°/180° angle whose
/// mirror is the same direction, or a zero distance with no side.
///
/// Steady orientation mates are not in this table: a face/face or edge/edge
/// `COINCIDENT`, a linear (axis/axis, axis/edge or edge/axis) `COINCIDENT`, a
/// face/face or linear (axis/axis, axis/edge or edge/axis) `PARALLEL` and an
/// axis/axis `CONCENTRIC` reverse or rotate their second direction as a pure
/// function of the row's `flipped` flag, so the solver applies the toggled flag
/// directly and a settled flipped pair is a no-op.
pub(crate) fn flipped_mate_delta(
    mate: &AssemblyMate,
    first: &cad_db::DbEntity,
    second: &cad_db::DbEntity,
) -> Option<Transform3> {
    let delta = match mate.kind {
        MateKind::Angle | MateKind::Perpendicular => {
            if mate.sub_elements.len() == 2 {
                let first_ref = resolve_mate_ref(first, mate.sub_elements[0].as_deref()?)?;
                let second_ref = resolve_mate_ref(second, mate.sub_elements[1].as_deref()?)?;
                sub_element_delta(mate.kind, mate.value, first_ref, second_ref, true)?
            } else if mate.sub_elements.is_empty() {
                origin_angle_flip_delta(mate.kind, mate.value, first, second)?
            } else {
                return None;
            }
        }
        MateKind::Distance if mate.sub_elements.is_empty() => {
            let value = mate.value.filter(|v| v.is_finite() && *v > 0.0)?;
            distance_flip_delta(first, second, value)?
        }
        MateKind::Distance if mate.sub_elements.len() == 2 => {
            // A face/face, axis/axis, edge/edge, axis/edge, face/parallel-axis
            // or face/parallel-edge, face/centre or line/centre distance has
            // a current side; a zero separation has no other side (`None`),
            // and a solved pair rejects the flipped placement as a no-op
            // below. The flipped delta reverses the side of the plane normal
            // or line direction while keeping the same separation. Two
            // spherical centres are a point-point separation along the centre
            // line and have no other side, so the flipped solve returns `None`
            // above.
            let value = mate.value.filter(|v| v.is_finite() && *v > 0.0)?;
            let first_ref = resolve_mate_ref(first, mate.sub_elements[0].as_deref()?)?;
            let second_ref = resolve_mate_ref(second, mate.sub_elements[1].as_deref()?)?;
            sub_element_delta(MateKind::Distance, Some(value), first_ref, second_ref, true)?
        }
        _ => return None,
    };
    (!transform_is_noop(&delta)).then_some(delta)
}
