/// The placement delta for one face/edge/axis mate or one face/face,
/// linear (axis/edge) or plane/sphere pair (`concentric` aligns lines;
/// `parallel`/`perpendicular`/`angle` rotate the second direction, mirrored
/// when flipped; `distance` only translates along the separation direction,
/// on the current side).
pub(crate) fn sub_element_delta(
    kind: MateKind,
    value: Option<f64>,
    first: MateRef,
    second: MateRef,
    flipped: bool,
) -> Option<Transform3> {
    if kind == MateKind::Tangent {
        return super::mate_tangent::tangent_delta(first, second, flipped);
    }
    if kind == MateKind::Concentric {
        // A spherical face contributes only its centre: a point, not a
        // direction. Sphere–sphere puts the second centre on the first;
        // sphere–axis puts the centre on the axis (or moves the axis through
        // it). Pure translation, no rotation; `flipped` is ignored here.
        match (first, second) {
            (
                MateRef::Center {
                    anchor: first_anchor,
                    ..
                },
                MateRef::Center {
                    anchor: second_anchor,
                    ..
                },
            ) => {
                return Some(Transform3::translation(Point3 {
                    x: first_anchor.x - second_anchor.x,
                    y: first_anchor.y - second_anchor.y,
                    z: first_anchor.z - second_anchor.z,
                }));
            }
            (
                MateRef::Center { anchor: sphere, .. },
                MateRef::Axis {
                    anchor: axis_anchor,
                    direction,
                    ..
                },
            ) => {
                // The second reference (the axis) moves so the fixed sphere
                // centre comes to lie on it.
                let direction = normalized(direction)?;
                return Some(Transform3::translation(point_to_line(
                    sphere,
                    axis_anchor,
                    direction,
                )));
            }
            (
                MateRef::Axis {
                    anchor: axis_anchor,
                    direction,
                    ..
                },
                MateRef::Center { anchor: sphere, .. },
            ) => {
                // The second reference (the sphere) moves to the closest point
                // on the fixed axis; its axial position relative to the axis
                // anchor is unchanged (the move is perpendicular to the axis).
                let direction = normalized(direction)?;
                let offset = point_to_line(sphere, axis_anchor, direction);
                return Some(Transform3::translation(Point3 {
                    x: -offset.x,
                    y: -offset.y,
                    z: -offset.z,
                }));
            }
            _ => {}
        }
    }
    if matches!(first, MateRef::Axis { .. }) || matches!(second, MateRef::Axis { .. }) {
        if kind == MateKind::Distance {
            // A planar face with a parallel axis, a spherical centre with this
            // axis, or an axis/edge line pair (either order): only the second
            // component translates; a non-parallel or other pair falls through.
            let deltas = [
                super::mate_distance::face_axis_distance_delta(first, second, value, flipped),
                super::mate_distance::line_center_pair_distance_delta(
                    first, second, value, flipped,
                ),
                super::mate_distance::axis_edge_distance_delta(first, second, value, flipped),
            ];
            if let Some(delta) = deltas.into_iter().flatten().next() {
                return Some(delta);
            }
        }
        if kind == MateKind::Coincident {
            // A cylindrical/conical axis against another axis or linear mesh
            // edge (either order): make the second supporting line collinear
            // with the first (direction aligned or reversed when flipped).
            let (first_anchor, first_direction) = linear_reference(first)?;
            let (second_anchor, second_direction) = linear_reference(second)?;
            return super::mate_line::line_coincident_delta(
                first_anchor,
                first_direction,
                second_anchor,
                second_direction,
                flipped,
            );
        }
        if kind == MateKind::Parallel {
            // Axis/axis, axis/edge or edge/axis: rotate the second about its
            // anchor onto the first direction (negated when flipped); no
            // translation, so offset lines stay offset.
            let (_, first_direction) = linear_reference(first)?;
            let (second_anchor, second_direction) = linear_reference(second)?;
            return super::mate_line::line_parallel_delta(
                first_direction,
                second_anchor,
                second_direction,
                flipped,
            );
        }
        if kind == MateKind::Perpendicular || kind == MateKind::Angle {
            // Axis/axis, axis/edge or edge/axis: rotate the second about its
            // anchor to 90 degrees (negated when flipped) or to the requested
            // angle on the current side; no translation, so offsets stay.
            let (_, first_direction) = linear_reference(first)?;
            let (second_anchor, second_direction) = linear_reference(second)?;
            return if kind == MateKind::Perpendicular {
                super::mate_line::line_perpendicular_delta(
                    first_direction,
                    second_anchor,
                    second_direction,
                    flipped,
                )
            } else {
                super::mate_line::line_angle_delta(
                    first_direction,
                    second_anchor,
                    second_direction,
                    value,
                    flipped,
                )
            };
        }
        let (
            MateRef::Axis {
                anchor: first_anchor,
                direction: first_direction,
                ..
            },
            MateRef::Axis {
                anchor: second_anchor,
                direction: second_direction,
                ..
            },
        ) = (first, second)
        else {
            return None;
        };
        if kind == MateKind::Distance {
            // Two axes at the requested shortest distance: translate only the
            // second component along the common perpendicular (parallel axes
            // separate along their perpendicular; coincident ones have none).
            return line_pair_distance_delta(
                first_anchor,
                first_direction,
                second_anchor,
                second_direction,
                value,
                flipped,
            );
        }
        if kind != MateKind::Concentric {
            return None;
        }
        // Two axes: the same line-collinearity solution as a linear
        // coincident mate; the axial slide stays free.
        return super::mate_line::line_coincident_delta(
            first_anchor,
            first_direction,
            second_anchor,
            second_direction,
            flipped,
        );
    }
    if kind == MateKind::Distance {
        // A planar face with a parallel linear edge (either order), a planar
        // face with a spherical centre, two spherical centres or a linear
        // edge with a spherical centre; other pairs fall through.
        if let Some(delta) =
            super::mate_distance::face_edge_distance_delta(first, second, value, flipped)
        {
            return Some(delta);
        }
        if let Some(delta) =
            super::mate_distance::face_or_center_distance_delta(first, second, value, flipped)
        {
            return Some(delta);
        }
        if let Some(delta) =
            super::mate_distance::line_center_pair_distance_delta(first, second, value, flipped)
        {
            return Some(delta);
        }
    }
    let is_face = matches!(first, MateRef::Face { .. });
    let (first_anchor, first_normal, second_anchor, second_normal) = match (first, second) {
        (
            MateRef::Face {
                anchor: fa,
                normal: fnrm,
            },
            MateRef::Face {
                anchor: sa,
                normal: snrm,
            },
        ) => (fa, fnrm, sa, snrm),
        (
            MateRef::Edge {
                anchor: fa,
                direction: fd,
            },
            MateRef::Edge {
                anchor: sa,
                direction: sd,
            },
        ) => (fa, fd, sa, sd),
        _ => return None,
    };
    if kind == MateKind::Distance {
        if !is_face {
            // Two linear mesh edges: the same infinite supporting-line formula
            // as two axes (the segment endpoints do not bound the distance),
            // so the second component only translates along the common
            // perpendicular and the edge directions stay put.
            return line_pair_distance_delta(
                first_anchor,
                first_normal,
                second_anchor,
                second_normal,
                value,
                flipped,
            );
        }
        // A face/face distance is a side-aware signed separation: the second
        // face's normal is aligned opposite the first, then the second face
        // moves along the first normal until its signed offset is the value on
        // the current side (`flipped` asks for the opposite side once; zero
        // has no side, so both sides coincide). Other shapes never reach this.
        let value = value.filter(|v| v.is_finite() && *v >= 0.0)?;
        let target = Point3 {
            x: -first_normal.x,
            y: -first_normal.y,
            z: -first_normal.z,
        };
        let rotation = rotation_between(second_normal, target)?;
        let rotated = rotated_about(second_anchor, &rotation);
        // Rotation about the second anchor keeps it fixed, so the signed
        // separation is measured before the rotation. An offset within the
        // tolerance below zero counts as the positive side.
        let signed = dot(
            Point3 {
                x: second_anchor.x - first_anchor.x,
                y: second_anchor.y - first_anchor.y,
                z: second_anchor.z - first_anchor.z,
            },
            first_normal,
        );
        let side = if signed < -1e-12 { -1.0 } else { 1.0 };
        let target_signed = if flipped { -side * value } else { side * value };
        let shift = target_signed - signed;
        let translation = Transform3::translation(Point3 {
            x: first_normal.x * shift,
            y: first_normal.y * shift,
            z: first_normal.z * shift,
        });
        return Some(translation.matrix_mul(&rotated));
    }
    let target = match kind {
        MateKind::Coincident if is_face => Point3 {
            x: -first_normal.x,
            y: -first_normal.y,
            z: -first_normal.z,
        },
        MateKind::Coincident | MateKind::Parallel => first_normal,
        // Distance was handled above for the face/face and axis/axis pairs;
        // every other distance reference shape has no solution here.
        MateKind::Distance
        | MateKind::Lock
        | MateKind::LockRotation
        | MateKind::Concentric
        | MateKind::Tangent
        | MateKind::Symmetric => {
            return None;
        }
        MateKind::Angle | MateKind::Perpendicular => {
            // Unflipped keeps the side the second reference is on; a flipped
            // row mirrors the sweep to the other side (see `mate_flip`).
            return super::mate_flip::angle_side_delta(
                kind,
                value,
                first_normal,
                second_normal,
                second_anchor,
                flipped,
            );
        }
    };
    let target = if flipped {
        Point3 {
            x: -target.x,
            y: -target.y,
            z: -target.z,
        }
    } else {
        target
    };
    let rotation = rotation_between(second_normal, target)?;
    let rotated = rotated_about(second_anchor, &rotation);
    if kind == MateKind::Parallel {
        return Some(rotated);
    }
    let translation = Transform3::translation(Point3 {
        x: first_anchor.x - second_anchor.x,
        y: first_anchor.y - second_anchor.y,
        z: first_anchor.z - second_anchor.z,
    });
    Some(translation.matrix_mul(&rotated))
}
