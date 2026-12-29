/// Resolve one persisted sub-element key against the current body.
pub(crate) fn resolve_mate_ref(entity: &cad_db::DbEntity, key: &str) -> Option<MateRef> {
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return None;
    };
    if let Some(rest) = key.strip_prefix("brep:face:") {
        let (shell_id, face_id) = rest.split_once('/')?;
        let shell_id = shell_id.parse::<u32>().ok()?;
        let face_id = face_id.parse::<u32>().ok()?;
        let brep = body.exact_brep()?;
        let shell = brep.shells.iter().find(|shell| shell.id == shell_id)?;
        let face = shell.faces.iter().find(|face| face.id == face_id)?;
        let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
        match &face.surface {
            BrepSurface::Plane { origin, normal, .. } => {
                let normal = if face.reversed {
                    Point3 {
                        x: -normal.x,
                        y: -normal.y,
                        z: -normal.z,
                    }
                } else {
                    *normal
                };
                Some(MateRef::Face {
                    anchor: placement.apply(*origin),
                    normal: normalized(placement.apply_direction(normal))?,
                })
            }
            // A cylindrical face contributes its axis: the placement-mapped
            // origin point and the unit direction of the axis. Planar/edge
            // mates never accept this shape; only `Coincident` (against
            // another linear reference), `Concentric`, `Parallel`,
            // `Perpendicular`, `Angle`, `Distance`, `Tangent` and `Symmetric`
            // do.
            BrepSurface::Cylinder {
                origin,
                axis,
                radius,
                ..
            } => Some(MateRef::Axis {
                anchor: placement.apply(*origin),
                direction: normalized(placement.apply_direction(*axis))?,
                radius: Some((*radius).abs() * placement.scale.abs()),
                half_angle: None,
                apex: None,
            }),
            // A conical face contributes its axis (the reference-section
            // origin and unit direction), the half angle and the world apex.
            // A cone has no single radius, so `radius` stays `None`. The
            // half angle is stored only when the record gives a real cone
            // (`sin_half_angle > 0`, `cos_half_angle >= 0`, both finite); the
            // apex is the reference-section origin moved back along the axis
            // by `radius * cos / sin` and mapped by the placement (which also
            // applies the scale, like the cylinder's world radius). Degenerate
            // half angles keep Concentric/Parallel/Perpendicular/Angle working
            // on the axis while Tangent refuses the pair (`half_angle: None`).
            BrepSurface::Cone {
                origin,
                axis,
                radius,
                sin_half_angle,
                cos_half_angle,
                ..
            } => {
                let valid_angle = sin_half_angle.is_finite()
                    && cos_half_angle.is_finite()
                    && *sin_half_angle > 0.0
                    && *cos_half_angle >= 0.0;
                let half_angle = valid_angle.then_some((*sin_half_angle).atan2(*cos_half_angle));
                let apex = if valid_angle && radius.is_finite() {
                    let offset = *radius * *cos_half_angle / *sin_half_angle;
                    let local = Point3 {
                        x: origin.x - axis.x * offset,
                        y: origin.y - axis.y * offset,
                        z: origin.z - axis.z * offset,
                    };
                    let world = placement.apply(local);
                    [world.x, world.y, world.z]
                        .iter()
                        .all(|value| value.is_finite())
                        .then_some(world)
                } else {
                    None
                };
                Some(MateRef::Axis {
                    anchor: placement.apply(*origin),
                    direction: normalized(placement.apply_direction(*axis))?,
                    radius: None,
                    half_angle,
                    apex,
                })
            }
            // A spherical face contributes its centre (the placement-mapped
            // sphere centre) and its placement-scaled radius. It has no
            // direction, so `Concentric`, `Tangent` and `Distance` accept it
            // (against a plane, a cylinder/cone axis for tangent, or another
            // sphere centre); the planar/edge/axis mates never accept this
            // shape.
            BrepSurface::Sphere { center, radius, .. } => Some(MateRef::Center {
                anchor: placement.apply(*center),
                radius: (*radius).abs() * placement.scale.abs(),
            }),
            _ => None,
        }
    } else {
        let (start, end) = if let Some(rest) = key.strip_prefix("mesh:edge-vertices:") {
            let (a, b) = rest.split_once(':')?;
            let (a, b) = (a.parse::<usize>().ok()?, b.parse::<usize>().ok()?);
            let vertices = &body.display.mesh.vertices;
            (*vertices.get(a)?, *vertices.get(b)?)
        } else {
            let edge_key = if let Some(index) = key.strip_prefix("mesh:edge-index:") {
                edge_keys(entity).get(index.parse::<usize>().ok()?)?.clone()
            } else {
                key.to_string()
            };
            decode_mesh_edge(&edge_key)?
        };
        let anchor = Point3 {
            x: (start.x + end.x) * 0.5,
            y: (start.y + end.y) * 0.5,
            z: (start.z + end.z) * 0.5,
        };
        Some(MateRef::Edge {
            anchor,
            direction: normalized(Point3 {
                x: end.x - start.x,
                y: end.y - start.y,
                z: end.z - start.z,
            })?,
        })
    }
}
/// The rotation taking `from` onto `to`, about the origin.
pub(crate) fn rotation_between(from: Point3, to: Point3) -> Option<Transform3> {
    let from = normalized(from)?;
    let to = normalized(to)?;
    let cosine = dot(from, to).clamp(-1.0, 1.0);
    if cosine > 1.0 - 1e-12 {
        return Some(Transform3::identity());
    }
    let axis = if cosine < -1.0 + 1e-12 {
        // Opposite vectors: any perpendicular axis is a 180° rotation.
        let helper = if from.x.abs() < 0.9 {
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            }
        } else {
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
        };
        normalized(cross(from, helper))?
    } else {
        normalized(cross(from, to))?
    };
    let angle = cosine.acos();
    let (sin, cos) = angle.sin_cos();
    let (x, y, z) = (axis.x, axis.y, axis.z);
    let mut m = Transform3::identity().matrix;
    m[0][0] = cos + x * x * (1.0 - cos);
    m[0][1] = x * y * (1.0 - cos) - z * sin;
    m[0][2] = x * z * (1.0 - cos) + y * sin;
    m[1][0] = y * x * (1.0 - cos) + z * sin;
    m[1][1] = cos + y * y * (1.0 - cos);
    m[1][2] = y * z * (1.0 - cos) - x * sin;
    m[2][0] = z * x * (1.0 - cos) - y * sin;
    m[2][1] = z * y * (1.0 - cos) + x * sin;
    m[2][2] = cos + z * z * (1.0 - cos);
    Some(Transform3 { matrix: m })
}
/// `T(pivot) * rotation * T(-pivot)`.
pub(crate) fn rotated_about(pivot: Point3, rotation: &Transform3) -> Transform3 {
    Transform3::translation(Point3 {
        x: pivot.x,
        y: pivot.y,
        z: pivot.z,
    })
    .matrix_mul(rotation)
    .matrix_mul(&Transform3::translation(Point3 {
        x: -pivot.x,
        y: -pivot.y,
        z: -pivot.z,
    }))
}
/// A unit direction at `angle` radians from `reference`, in the plane spanned by
/// `reference` and `current`; when `current` is collinear with `reference`, a
/// deterministic perpendicular direction is used.
pub(crate) fn direction_at_angle(reference: Point3, current: Point3, angle: f64) -> Option<Point3> {
    let reference = normalized(reference)?;
    let projection = dot(current, reference);
    let perpendicular = Point3 {
        x: current.x - projection * reference.x,
        y: current.y - projection * reference.y,
        z: current.z - projection * reference.z,
    };
    let perpendicular = match normalized(perpendicular) {
        Some(unit) => unit,
        None => {
            let helper = if reference.x.abs() < 0.9 {
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                }
            } else {
                Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                }
            };
            normalized(cross(reference, helper))?
        }
    };
    let (sin, cos) = angle.sin_cos();
    Some(Point3 {
        x: reference.x * cos + perpendicular.x * sin,
        y: reference.y * cos + perpendicular.y * sin,
        z: reference.z * cos + perpendicular.z * sin,
    })
}
/// The supporting line `(anchor, direction)` of an axis or linear mesh edge.
fn linear_reference(reference: MateRef) -> Option<(Point3, Point3)> {
    match reference {
        MateRef::Axis {
            anchor, direction, ..
        }
        | MateRef::Edge { anchor, direction } => Some((anchor, direction)),
        _ => None,
    }
}
