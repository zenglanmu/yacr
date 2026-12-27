#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn transform_is_noop(transform: &Transform3) -> bool {
    let identity = Transform3::identity().matrix;
    (0..3).all(|row| {
        (0..4).all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
    })
}
/// The rotation about the second component's insertion point that puts its
/// local X axis at `radians` from the first component's local X axis. The sign
/// follows the current cross product so the shortest turn is taken; `None` means
/// the axis is already there (or the second component has no placement).
fn local_x_angle_delta(
    first: &cad_db::DbEntity,
    second: &cad_db::DbEntity,
    radians: f64,
) -> Option<Transform3> {
    let first_x = local_x(first);
    let second_x = local_x(second);
    let current = (first_x.x * second_x.y - first_x.y * second_x.x)
        .atan2(first_x.x * second_x.x + first_x.y * second_x.y);
    let target = if current < 0.0 { -radians } else { radians };
    let delta = target - current;
    if delta.abs() < 1e-9 {
        return None;
    }
    rotation_about(second, delta)
}
/// The one-shot delta an origin angle/perpendicular `MATEFLIP` applies: the
/// same angle on the other side of the first component's local X axis around
/// world Z. `None` when the value is out of range, the second component has no
/// placement, the angle is 0° or 180° (no other side), or the axis already is
/// at the flipped target.
pub(crate) fn origin_angle_flip_delta(
    kind: MateKind,
    value: Option<f64>,
    first: &cad_db::DbEntity,
    second: &cad_db::DbEntity,
) -> Option<Transform3> {
    let radians = match kind {
        MateKind::Angle => value
            .filter(|v| v.is_finite() && (0.0..=180.0).contains(v))?
            .to_radians(),
        MateKind::Perpendicular => std::f64::consts::FRAC_PI_2,
        _ => return None,
    };
    if radians.sin().abs() < 1e-12 {
        return None;
    }
    let delta = local_x_angle_delta(first, second, -radians)?;
    (!transform_is_noop(&delta)).then_some(delta)
}
/// The signed angle from the first component's local X axis to the second's,
/// around world Z, wrapped to `(-180, 180]` degrees.
fn local_x_relative_angle(first: &cad_db::DbEntity, second: &cad_db::DbEntity) -> f64 {
    let first_x = local_x(first);
    let second_x = local_x(second);
    (first_x.x * second_x.y - first_x.y * second_x.x)
        .atan2(first_x.x * second_x.x + first_x.y * second_x.y)
}
/// The signed relative angle (degrees, `(-180, 180]`) a `LOCKROTATION` mate
/// stores when it is created.
pub(crate) fn lock_rotation_angle(
    first: &cad_db::DbEntity,
    second: &cad_db::DbEntity,
) -> Option<f64> {
    let degrees = local_x_relative_angle(first, second).to_degrees();
    if !degrees.is_finite() {
        return None;
    }
    // Wrap the one open end of `(-180, 180]` (and the rounding next to it) to
    // the closed 180 endpoint so a stored row always passes the table check.
    if degrees <= -180.0 + 1e-9 || degrees >= 180.0 - 1e-9 {
        return Some(180.0);
    }
    Some(degrees)
}
/// The rotation about the second component's insertion point that puts its
/// local X axis at the **absolute** signed angle `target` (radians) from the
/// first component's local X axis around world Z. Unlike the shortest-turn
/// angle mate, the stored target is absolute, so a 180° ambiguity resolves to
/// the stored sign. `None` means the axis is already there.
fn local_x_target_rotation(
    first: &cad_db::DbEntity,
    second: &cad_db::DbEntity,
    target: f64,
) -> Option<Transform3> {
    let current = local_x_relative_angle(first, second);
    let delta = target - current;
    if delta.abs() < 1e-9 {
        return None;
    }
    rotation_about(second, delta)
}
/// Solve every mate over the current placements.
///
/// Each mate moves its **second** component onto its **first**. A chain such as
/// A-B then B-C needs more than one pass because the first pass can move B after
/// a later mate already read it; the bounded fixed-point pass repeats until no
/// component moves (or eight passes). Translation and orientation mates are
/// idempotent within 1e-9, so a consistent document writes nothing.
pub(crate) fn solved_mate_entities(
    drawing: &DrawingDatabase,
    mates: &[AssemblyMate],
) -> cad_domain::CadResult<Vec<cad_db::DbEntity>> {
    let mut placed: std::collections::HashMap<EntityId, cad_db::DbEntity> =
        std::collections::HashMap::new();
    for mate in mates {
        for id in &mate.components {
            if let Some(entity) = drawing.entity(*id) {
                placed.entry(*id).or_insert_with(|| entity.clone());
            }
        }
    }
    for _pass in 0..8 {
        let mut moved = false;
        for mate in mates {
            let Some(first) = placed.get(&mate.components[0]) else {
                continue;
            };
            let Some(second) = placed.get(&mate.components[1]).cloned() else {
                continue;
            };
            let delta = if mate.kind == MateKind::Symmetric && mate.sub_elements.len() == 3 {
                let Some(plane_id) = mate.components.get(2) else {
                    continue;
                };
                let Some(plane) = placed.get(plane_id) else {
                    continue;
                };
                let (Some(first_key), Some(second_key), Some(plane_key)) = (
                    mate.sub_elements[0].as_deref(),
                    mate.sub_elements[1].as_deref(),
                    mate.sub_elements[2].as_deref(),
                ) else {
                    continue;
                };
                let (Some(first_ref), Some(second_ref), Some(plane_ref)) = (
                    resolve_mate_ref(first, first_key),
                    resolve_mate_ref(&second, second_key),
                    resolve_mate_ref(plane, plane_key),
                ) else {
                    continue;
                };
                let Some(delta) = super::mate_symmetric::symmetric_delta(
                    first_ref,
                    second_ref,
                    plane_ref,
                    mate.flipped,
                ) else {
                    continue;
                };
                delta
            } else if mate.sub_elements.len() == 2 {
                let (Some(first_key), Some(second_key)) = (
                    mate.sub_elements[0].as_deref(),
                    mate.sub_elements[1].as_deref(),
                ) else {
                    continue;
                };
                let (Some(first_ref), Some(second_ref)) = (
                    resolve_mate_ref(first, first_key),
                    resolve_mate_ref(&second, second_key),
                ) else {
                    continue;
                };
                // The plane/cylinder and plane/sphere tangent pairs, the
                // face/face, axis/axis, edge/edge, axis/edge,
                // face/parallel-axis or face/parallel-edge,
                // axis-or-edge/sphere-centre,
                // face/sphere-centre and sphere-centre/sphere-centre distance
                // mates and every
                // angle/perpendicular mate
                // (face/edge, whole component or two
                // linear axis/edge references) are one-shot: their flipped
                // spelling means "the other side of the plane (or of the first
                // face normal, the common perpendicular or the negated axis
                // direction)", which is
                // derived from the current geometry and
                // has no fixed point, so the steady-state solver keeps the
                // current side and the `MATEFLIP` command performs the one-shot
                // move. For a linear pair, `angle_side_delta` derives the
                // perpendicular side from the current second direction, so an
                // unflipped steady solve keeps whichever side the flipped move
                // left the second axis on and is idempotent there. A sphere
                // centre and a cylinder axis are steady on the
                // current radial side with no flipped solution (a fabricated
                // flipped row does nothing), so passing `mate.flipped` through
                // is idempotent there too. The external/internal choice of two
                // cylinders and of two spheres, the axis reversal of a
                // concentric mate, the direction reversal of a face/face,
                // edge/edge or linear (axis/axis, axis/edge, edge/axis)
                // coincident mate, and the rotated-to-parallel/anti-parallel
                // target of a parallel linear pair (axis/axis, axis/edge,
                // edge/axis) stay pure functions of the flag. A linear
                // coincident mate moves the second anchor onto
                // the first supporting line and keeps the axial slide, so a
                // settled pair (flipped or not) writes nothing. Two spherical
                // centres have no other side; the
                // unflipped delta uses the current centre line (coincident
                // centres use +X), so a settled pair writes nothing.
                let one_shot = matches!(mate.kind, MateKind::Angle | MateKind::Perpendicular)
                    || mate.kind == MateKind::Distance
                    || (mate.kind == MateKind::Tangent
                        && tangent_is_plane_cylinder(first_ref, second_ref));
                let flipped = if one_shot { false } else { mate.flipped };
                let Some(delta) =
                    sub_element_delta(mate.kind, mate.value, first_ref, second_ref, flipped)
                else {
                    continue;
                };
                delta
            } else {
                match mate.kind {
                    MateKind::Coincident => {
                        let Some(target) = component_insertion(first) else {
                            continue;
                        };
                        let Some(translation) = coincident_translation(&second, target) else {
                            continue;
                        };
                        translation
                    }
                    MateKind::Distance => {
                        let Some(value) = mate
                            .value
                            .filter(|value| value.is_finite() && *value >= 0.0)
                        else {
                            continue;
                        };
                        let Some(translation) = distance_translation(first, &second, value) else {
                            continue;
                        };
                        translation
                    }
                    MateKind::Parallel => {
                        // Whole components copy the first local X axis about
                        // world Z; a sub-element parallel linear pair is
                        // handled above and reaches the same `mate.flipped`
                        // sign there.
                        let mut target = local_x(first);
                        if mate.flipped {
                            target = Point3 {
                                x: -target.x,
                                y: -target.y,
                                z: -target.z,
                            };
                        }
                        let current = local_x(&second);
                        let angle = (target.y.atan2(target.x) - current.y.atan2(current.x))
                            .rem_euclid(std::f64::consts::TAU);
                        if angle < 1e-9 || (std::f64::consts::TAU - angle) < 1e-9 {
                            continue;
                        }
                        let Some(rotation) = rotation_about(&second, angle) else {
                            continue;
                        };
                        rotation
                    }
                    MateKind::Angle => {
                        let Some(degrees) = mate
                            .value
                            .filter(|value| value.is_finite() && (0.0..=180.0).contains(value))
                        else {
                            continue;
                        };
                        let Some(rotation) =
                            local_x_angle_delta(first, &second, degrees.to_radians())
                        else {
                            continue;
                        };
                        rotation
                    }
                    MateKind::Perpendicular => {
                        let Some(rotation) =
                            local_x_angle_delta(first, &second, std::f64::consts::FRAC_PI_2)
                        else {
                            continue;
                        };
                        rotation
                    }
                    MateKind::LockRotation => {
                        let Some(degrees) = mate.value.filter(|value| {
                            value.is_finite() && *value > -180.0 && *value <= 180.0
                        }) else {
                            continue;
                        };
                        let Some(rotation) =
                            local_x_target_rotation(first, &second, degrees.to_radians())
                        else {
                            continue;
                        };
                        rotation
                    }
                    // A lock records the relation; it never moves a component.
                    MateKind::Lock => continue,
                    // A concentric mate needs two axis (cylindrical or conical)
                    // or spherical-centre face references; `apply_mate`
                    // refuses an origin selection, so the origin branch does
                    // not guess a placement for it.
                    // A tangent or symmetric mate needs body face references;
                    // `apply_mate` refuses every origin selection, so this
                    // branch does not guess a placement either.
                    MateKind::Concentric | MateKind::Tangent | MateKind::Symmetric => continue,
                }
            };
            if transform_is_noop(&delta) {
                continue;
            }
            let mut after = second.clone();
            after.geometry = cad_db::transform_geometry(&second.geometry, &delta)?;
            placed.insert(after.id, after);
            moved = true;
        }
        if !moved {
            break;
        }
    }
    // `LOCKROTATION` is a lock: after every other mate has run, re-apply the
    // stored absolute relative angles so a later angle/parallel mate cannot
    // leave the component away from its locked orientation. The bounded pass
    // also settles a chain of lock-rotation mates.
    for _pass in 0..8 {
        let mut moved = false;
        for mate in mates {
            if mate.kind != MateKind::LockRotation || mate.sub_elements.len() == 2 {
                continue;
            }
            let Some(first) = placed.get(&mate.components[0]) else {
                continue;
            };
            let Some(second) = placed.get(&mate.components[1]).cloned() else {
                continue;
            };
            let Some(degrees) = mate
                .value
                .filter(|value| value.is_finite() && *value > -180.0 && *value <= 180.0)
            else {
                continue;
            };
            let Some(delta) = local_x_target_rotation(first, &second, degrees.to_radians()) else {
                continue;
            };
            if transform_is_noop(&delta) {
                continue;
            }
            let mut after = second.clone();
            after.geometry = cad_db::transform_geometry(&second.geometry, &delta)?;
            placed.insert(after.id, after);
            moved = true;
        }
        if !moved {
            break;
        }
    }
    let mut updates = Vec::new();
    for (id, entity) in placed {
        let Some(before) = drawing.entity(id) else {
            continue;
        };
        if insert_placement_differs(before, &entity) {
            updates.push(entity);
        }
    }
    Ok(updates)
}
/// Whether two INSERTs differ in placement beyond the solver tolerance.
pub(crate) fn insert_placement_differs(
    before: &cad_db::DbEntity,
    after: &cad_db::DbEntity,
) -> bool {
    let (
        SemanticGeometry::Insert {
            transform: a,
            block: block_a,
            ..
        },
        SemanticGeometry::Insert {
            transform: b,
            block: block_b,
            ..
        },
    ) = (&before.geometry, &after.geometry)
    else {
        return before != after;
    };
    if block_a != block_b {
        return true;
    }
    (0..3).any(|row| (0..4).any(|col| (a.matrix[row][col] - b.matrix[row][col]).abs() > 1e-9))
}
/// Re-apply every mate to the loaded drawing in one transaction.
pub(crate) fn apply_mates_to_database(
    drawing: &mut DrawingDatabase,
    mates: &[AssemblyMate],
) -> cad_domain::CadResult<()> {
    let updates = solved_mate_entities(drawing, mates)?;
    if updates.is_empty() {
        return Ok(());
    }
    let transaction = crate::app_drawing::next_transaction_id();
    let mut staged = drawing.begin_drawing_transaction("assembly mates", transaction)?;
    for update in updates {
        staged.update_entity(update)?;
    }
    staged.commit()?;
    Ok(())
}
/// Whether a selected group already carries this mate (order-insensitive).
pub(crate) fn has_mate(
    session: &SessionState,
    kind: MateKind,
    value: Option<f64>,
    components: &[EntityId],
    sub_elements: &[Option<String>],
) -> bool {
    let sorted = |ids: &[EntityId]| {
        let mut ids = ids.to_vec();
        ids.sort_by_key(|id| id.0);
        ids
    };
    session.assembly_mates.iter().any(|mate| {
        mate.kind == kind
            && mate.value.map_or(value.is_none(), |existing| {
                value.is_some_and(|wanted| (existing - wanted).abs() < 1e-12)
            })
            && sorted(&mate.components) == sorted(components)
            && mate.sub_elements == sub_elements
    })
}
