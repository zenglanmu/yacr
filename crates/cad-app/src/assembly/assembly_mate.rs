#![allow(unused_imports, unused_macros)]
use super::*;

/// One session mate between two component INSERT entities.
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyMate {
    pub kind: MateKind,
    pub components: Vec<EntityId>,
    /// [`MateKind::Distance`], [`MateKind::Angle`] and
    /// [`MateKind::LockRotation`] carry a scalar; the other kinds do not.
    pub value: Option<f64>,
    /// The sub-element keys for a face/edge mate (two keys, or three for a
    /// [`MateKind::Symmetric`] face/plane mate), or two `None` for a
    /// component-origin mate.
    pub sub_elements: Vec<Option<String>>,
    /// Whether a flippable mate is aligned in its reversed orientation.
    pub flipped: bool,
}
/// The payload of one `MATE` command: the kind and its optional scalar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssemblyMateSpec {
    pub kind: MateKind,
    pub value: Option<f64>,
}
/// The insertion point of an INSERT (its placement translation).
pub(crate) fn component_insertion(entity: &cad_db::DbEntity) -> Option<Point3> {
    let SemanticGeometry::Insert { transform, .. } = &entity.geometry else {
        return None;
    };
    Some(Point3 {
        x: transform.matrix[0][3],
        y: transform.matrix[1][3],
        z: transform.matrix[2][3],
    })
}
/// Translate one component so its insertion point meets `target`.
pub(crate) fn coincident_translation(
    entity: &cad_db::DbEntity,
    target: Point3,
) -> Option<Transform3> {
    let current = component_insertion(entity)?;
    Some(Transform3::translation(Point3 {
        x: target.x - current.x,
        y: target.y - current.y,
        z: target.z - current.z,
    }))
}
pub(crate) fn mates_to_table(mates: &[AssemblyMate]) -> Result<MateTable, String> {
    MateTable::from_rows(
        mates
            .iter()
            .map(|mate| MateRow {
                kind: mate.kind,
                components: mate.components.iter().map(|id| id.0).collect(),
                value: mate.value,
                sub_elements: mate.sub_elements.clone(),
                flipped: mate.flipped,
            })
            .collect(),
    )
}
pub(crate) fn mates_from_table(table: &MateTable) -> Vec<AssemblyMate> {
    table
        .rows()
        .iter()
        .map(|row| AssemblyMate {
            kind: row.kind,
            components: row.components.iter().map(|id| EntityId(*id)).collect(),
            value: row.value,
            sub_elements: row.sub_elements.clone(),
            flipped: row.flipped,
        })
        .collect()
}
/// Drop mates whose components are missing or no longer INSERTs.
pub(crate) fn retain_valid_mates(mates: &mut Vec<AssemblyMate>, drawing: &DrawingDatabase) {
    mates.retain(|mate| {
        let arity = if mate.kind == MateKind::Symmetric {
            3
        } else {
            2
        };
        mate.components.len() == arity
            && mate.components.iter().enumerate().all(|(index, id)| {
                drawing
                    .entity(*id)
                    .is_some_and(|entity| match &entity.geometry {
                        SemanticGeometry::Insert { .. } => mate.kind != MateKind::Symmetric,
                        SemanticGeometry::Body3d(_) => mate
                            .sub_elements
                            .get(index)
                            .and_then(|key| key.as_deref())
                            .is_some_and(|key| resolve_mate_ref(entity, key).is_some()),
                        _ => false,
                    })
            })
    });
}
/// The first component's local X axis (unit), or world X when degenerate.
pub(crate) fn local_x(entity: &cad_db::DbEntity) -> Point3 {
    let Some(SemanticGeometry::Insert { transform, .. }) = Some(&entity.geometry) else {
        return Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
    };
    let x = Point3 {
        x: transform.matrix[0][0],
        y: transform.matrix[1][0],
        z: transform.matrix[2][0],
    };
    let len = x.x.hypot(x.y).hypot(x.z);
    if len.is_finite() && len > 1e-12 {
        Point3 {
            x: x.x / len,
            y: x.y / len,
            z: x.z / len,
        }
    } else {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    }
}
/// Rotate a component about its insertion point around world Z.
pub(crate) fn rotation_about(entity: &cad_db::DbEntity, angle: f64) -> Option<Transform3> {
    let pivot = component_insertion(entity)?;
    let (sin, cos) = angle.sin_cos();
    let mut m = Transform3::identity().matrix;
    m[0][0] = cos;
    m[0][1] = -sin;
    m[1][0] = sin;
    m[1][1] = cos;
    m[0][3] = pivot.x - (cos * pivot.x - sin * pivot.y);
    m[1][3] = pivot.y - (sin * pivot.x + cos * pivot.y);
    Some(Transform3 { matrix: m })
}
/// Move the second component so the separation from `first` is `value` along the
/// current direction (or the first's local X when the origins coincide).
pub(crate) fn distance_translation(
    first: &cad_db::DbEntity,
    second: &cad_db::DbEntity,
    value: f64,
) -> Option<Transform3> {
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
    if len > 1e-12 {
        dir = Point3 {
            x: dir.x / len,
            y: dir.y / len,
            z: dir.z / len,
        };
    } else {
        dir = local_x(first);
    }
    let target = Point3 {
        x: from.x + dir.x * value,
        y: from.y + dir.y * value,
        z: from.z + dir.z * value,
    };
    Some(Transform3::translation(Point3 {
        x: target.x - at.x,
        y: target.y - at.y,
        z: target.z - at.z,
    }))
}
/// One resolved face/edge/axis reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MateRef {
    Face {
        anchor: Point3,
        normal: Point3,
    },
    Edge {
        anchor: Point3,
        direction: Point3,
    },
    /// A cylindrical or conical B-rep face's axis: a point on the axis and its
    /// unit direction. `radius` is `Some(r)` (the world radius, scaled by the
    /// B-rep placement) for a cylinder and `None` for a cone. Concentric
    /// accepts both; Tangent accepts only cylinders.
    Axis {
        anchor: Point3,
        direction: Point3,
        radius: Option<f64>,
    },
}
pub(crate) fn normalized(vector: Point3) -> Option<Point3> {
    let length = vector.x.hypot(vector.y).hypot(vector.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: vector.x / length,
        y: vector.y / length,
        z: vector.z / length,
    })
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
pub(crate) fn decode_mesh_edge(key: &str) -> Option<(Point3, Point3)> {
    let rest = key.strip_prefix("mesh:edge:")?;
    let (a, b) = rest.split_once(':')?;
    let point = |text: &str| -> Option<Point3> {
        if text.len() != 48 {
            return None;
        }
        let bits = |range: std::ops::Range<usize>| {
            u64::from_str_radix(&text[range], 16)
                .ok()
                .map(f64::from_bits)
        };
        Some(Point3 {
            x: bits(0..16)?,
            y: bits(16..32)?,
            z: bits(32..48)?,
        })
    };
    Some((point(a)?, point(b)?))
}
/// Every unique welded triangle edge of a body, sorted by its geometry key.
pub(crate) fn edge_keys(entity: &cad_db::DbEntity) -> Vec<String> {
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Vec::new();
    };
    let mut keys = std::collections::BTreeSet::new();
    for triangle in &body.display.mesh.triangles {
        for (a, b) in [
            (triangle[0], triangle[1]),
            (triangle[1], triangle[2]),
            (triangle[2], triangle[0]),
        ] {
            let (Some(start), Some(end)) = (
                body.display.mesh.vertices.get(a as usize),
                body.display.mesh.vertices.get(b as usize),
            ) else {
                continue;
            };
            keys.insert(cad_domain::mesh_edge_key(*start, *end));
        }
    }
    keys.into_iter().collect()
}
/// Canonicalise a picked sub-element to a persistence-stable key.
///
/// A picked mesh edge is keyed by its **current world endpoints**, which move
/// with the component. Persisting that key would make a re-solve or a reopened
/// document look for an edge that no longer exists there. The stable spelling is
/// the edge's two mesh **vertex indices** (`mesh:edge-vertices:<a>:<b>`, a < b):
/// `transform_geometry` maps the display mesh vertices in place and keeps their
/// order, so the same pair names the same edge through every placement
/// transform. The older `mesh:edge-index:<n>` spelling (index into the sorted
/// coordinate-key list) stays readable for already-saved documents; a fresh pick
/// never produces it because that order changes when the body moves. Face keys
/// (`brep:face:<shell>/<face>`) are already stable.
pub(crate) fn canonical_sub_element(entity: &cad_db::DbEntity, key: &str) -> Option<String> {
    if key.starts_with("brep:face:") {
        return resolve_mate_ref(entity, key).map(|_| key.to_string());
    }
    if let Some(rest) = key.strip_prefix("mesh:edge-vertices:") {
        let (a, b) = rest.split_once(':')?;
        let (a, b) = (a.parse::<usize>().ok()?, b.parse::<usize>().ok()?);
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            return None;
        };
        let vertices = &body.display.mesh.vertices;
        if a >= b || b >= vertices.len() {
            return None;
        }
        let exists = body.display.mesh.triangles.iter().any(|triangle| {
            [0usize, 1, 2].iter().any(|first| {
                let second = (first + 1) % 3;
                let (v0, v1) = (triangle[*first] as usize, triangle[second] as usize);
                (v0 == a && v1 == b) || (v0 == b && v1 == a)
            })
        });
        return exists.then(|| key.to_string());
    }
    if let Some(index) = key.strip_prefix("mesh:edge-index:") {
        let index = index.parse::<usize>().ok()?;
        return (index < edge_keys(entity).len()).then(|| key.to_string());
    }
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return None;
    };
    let mesh = &body.display.mesh;
    for triangle in &mesh.triangles {
        for pair in [(0usize, 1usize), (1, 2), (2, 0)] {
            let (Some(&pa), Some(&pb)) = (
                mesh.vertices.get(triangle[pair.0] as usize),
                mesh.vertices.get(triangle[pair.1] as usize),
            ) else {
                continue;
            };
            if cad_domain::mesh_edge_key(pa, pb) == key {
                let first = triangle[pair.0] as usize;
                let second = triangle[pair.1] as usize;
                let (lo, hi) = if first < second {
                    (first, second)
                } else {
                    (second, first)
                };
                return Some(format!("mesh:edge-vertices:{lo}:{hi}"));
            }
        }
    }
    None
}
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
            // mates never accept this shape; only `Concentric` and `Tangent` do.
            BrepSurface::Cylinder {
                origin,
                axis,
                radius,
                ..
            } => Some(MateRef::Axis {
                anchor: placement.apply(*origin),
                direction: normalized(placement.apply_direction(*axis))?,
                radius: Some((*radius).abs() * placement.scale.abs()),
            }),
            // A conical face contributes only its axis (the reference-section
            // origin and unit direction); a cone has no single radius.
            BrepSurface::Cone { origin, axis, .. } => Some(MateRef::Axis {
                anchor: placement.apply(*origin),
                direction: normalized(placement.apply_direction(*axis))?,
                radius: None,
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
/// The placement delta for one face/edge or axis (concentric) mate.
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
    if matches!(first, MateRef::Axis { .. }) || matches!(second, MateRef::Axis { .. }) {
        let (
            MateRef::Axis {
                anchor: first_anchor,
                direction: first_direction,
                radius: _,
            },
            MateRef::Axis {
                anchor: second_anchor,
                direction: second_direction,
                radius: _,
            },
        ) = (first, second)
        else {
            return None;
        };
        if kind != MateKind::Concentric {
            return None;
        }
        let target = if flipped {
            Point3 {
                x: -first_direction.x,
                y: -first_direction.y,
                z: -first_direction.z,
            }
        } else {
            first_direction
        };
        let rotation = rotation_between(second_direction, target)?;
        let rotated = rotated_about(second_anchor, &rotation);
        // The closest point on the first axis to the second anchor: moving the
        // second anchor there aligns the lines but keeps its axial position, so
        // slides along the shared axis remain free.
        let along = dot(
            Point3 {
                x: second_anchor.x - first_anchor.x,
                y: second_anchor.y - first_anchor.y,
                z: second_anchor.z - first_anchor.z,
            },
            first_direction,
        );
        let closest = Point3 {
            x: first_anchor.x + first_direction.x * along,
            y: first_anchor.y + first_direction.y * along,
            z: first_anchor.z + first_direction.z * along,
        };
        let translation = Transform3::translation(Point3 {
            x: closest.x - second_anchor.x,
            y: closest.y - second_anchor.y,
            z: closest.z - second_anchor.z,
        });
        return Some(translation.matrix_mul(&rotated));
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
    let target = match kind {
        MateKind::Coincident if is_face => Point3 {
            x: -first_normal.x,
            y: -first_normal.y,
            z: -first_normal.z,
        },
        MateKind::Coincident | MateKind::Parallel => first_normal,
        MateKind::Distance
        | MateKind::Lock
        | MateKind::LockRotation
        | MateKind::Concentric
        | MateKind::Tangent
        | MateKind::Symmetric => {
            return None;
        }
        MateKind::Angle | MateKind::Perpendicular => {
            // An angle/perpendicular relation has no reversed spelling; a
            // stored flag on one is not guessed at.
            if flipped {
                return None;
            }
            let radians = match kind {
                MateKind::Angle => value
                    .filter(|v| v.is_finite() && (0.0..=180.0).contains(v))?
                    .to_radians(),
                _ => std::f64::consts::FRAC_PI_2,
            };
            let target = direction_at_angle(first_normal, second_normal, radians)?;
            let rotation = rotation_between(second_normal, target)?;
            return Some(rotated_about(second_anchor, &rotation));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn direction(angle: f64) -> Point3 {
        Point3 {
            x: angle.cos(),
            y: angle.sin(),
            z: 0.0,
        }
    }

    fn ref_direction(reference: MateRef) -> Point3 {
        match reference {
            MateRef::Face { normal, .. } => normal,
            MateRef::Edge { direction, .. } => direction,
            MateRef::Axis { direction, .. } => direction,
        }
    }

    fn apply_point(transform: &Transform3, point: Point3) -> Point3 {
        let m = &transform.matrix;
        Point3 {
            x: m[0][0] * point.x + m[0][1] * point.y + m[0][2] * point.z + m[0][3],
            y: m[1][0] * point.x + m[1][1] * point.y + m[1][2] * point.z + m[1][3],
            z: m[2][0] * point.x + m[2][1] * point.y + m[2][2] * point.z + m[2][3],
        }
    }

    fn axis(anchor: Point3, direction: Point3) -> MateRef {
        MateRef::Axis {
            anchor,
            direction,
            radius: Some(3.0),
        }
    }

    fn transform_is_identity(transform: &Transform3) -> bool {
        let identity = Transform3::identity().matrix;
        (0..3).all(|row| {
            (0..4)
                .all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
        })
    }

    fn apply_direction(transform: &Transform3, vector: Point3) -> Point3 {
        let m = &transform.matrix;
        Point3 {
            x: m[0][0] * vector.x + m[0][1] * vector.y + m[0][2] * vector.z,
            y: m[1][0] * vector.x + m[1][1] * vector.y + m[1][2] * vector.z,
            z: m[2][0] * vector.x + m[2][1] * vector.y + m[2][2] * vector.z,
        }
    }

    #[test]
    fn direction_at_angle_lands_at_the_requested_angle() {
        let reference = Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        let current = direction(0.3);
        for degrees in [0.0_f64, 30.0, 90.0, 180.0] {
            let target = direction_at_angle(reference, current, degrees.to_radians())
                .expect("a target direction");
            let angle = dot(reference, target).clamp(-1.0, 1.0).acos();
            assert!((angle - degrees.to_radians()).abs() < 1e-9, "{degrees}");
        }
    }

    #[test]
    fn a_face_angle_mate_rotates_the_second_normal_to_the_requested_angle() {
        let first = MateRef::Face {
            anchor: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let second = MateRef::Face {
            anchor: Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        for degrees in [30.0_f64, 90.0, 180.0] {
            let delta = sub_element_delta(MateKind::Angle, Some(degrees), first, second, false)
                .expect("an angle delta");
            let rotated = apply_direction(&delta, ref_direction(second));
            let angle = dot(rotated, ref_direction(first)).clamp(-1.0, 1.0).acos();
            assert!((angle - degrees.to_radians()).abs() < 1e-9, "{degrees}");
        }
    }

    #[test]
    fn a_face_perpendicular_mate_puts_the_second_normal_at_ninety_degrees() {
        let first = MateRef::Face {
            anchor: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let second = MateRef::Face {
            anchor: Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let delta = sub_element_delta(MateKind::Perpendicular, None, first, second, false)
            .expect("a perpendicular delta");
        let rotated = apply_direction(&delta, ref_direction(second));
        let angle = dot(rotated, ref_direction(first)).clamp(-1.0, 1.0).acos();
        assert!((angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    }

    #[test]
    fn a_lock_sub_element_mate_contributes_no_delta() {
        let face = MateRef::Face {
            anchor: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        assert!(sub_element_delta(MateKind::Lock, None, face, face, false).is_none());
        assert!(sub_element_delta(MateKind::LockRotation, None, face, face, false).is_none());
    }

    #[test]
    fn an_edge_angle_mate_rotates_the_second_direction_to_the_requested_angle() {
        let first = MateRef::Edge {
            anchor: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            direction: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let second = MateRef::Edge {
            anchor: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            direction: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let delta = sub_element_delta(MateKind::Angle, Some(60.0), first, second, false)
            .expect("an angle delta");
        let rotated = apply_direction(&delta, ref_direction(second));
        let angle = dot(rotated, ref_direction(first)).clamp(-1.0, 1.0).acos();
        assert!((angle - 60.0_f64.to_radians()).abs() < 1e-9);
    }

    fn face(normal: Point3) -> MateRef {
        MateRef::Face {
            anchor: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal,
        }
    }

    fn edge(direction: Point3) -> MateRef {
        MateRef::Edge {
            anchor: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            direction,
        }
    }

    #[test]
    fn flipping_a_face_coincident_makes_the_normals_point_the_same_way() {
        let first = face(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
        let second = face(Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        });
        let not_flipped = sub_element_delta(MateKind::Coincident, None, first, second, false)
            .expect("default face delta");
        let aligned = apply_direction(&not_flipped, ref_direction(second));
        assert!(
            (dot(aligned, ref_direction(first)) + 1.0).abs() < 1e-9,
            "opposed by default"
        );

        let flipped = sub_element_delta(MateKind::Coincident, None, first, second, true)
            .expect("flipped face delta");
        let reversed = apply_direction(&flipped, ref_direction(second));
        assert!(
            (dot(reversed, ref_direction(first)) - 1.0).abs() < 1e-9,
            "the flipped face mate aligns the normals in the same direction"
        );
    }

    #[test]
    fn flipping_an_edge_or_parallel_mate_reverses_the_target() {
        let x = Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        for (kind, first, second) in [
            (MateKind::Coincident, edge(x), edge(x)),
            (MateKind::Parallel, edge(x), edge(x)),
            (MateKind::Parallel, face(x), face(x)),
        ] {
            let delta = sub_element_delta(kind, None, first, second, true)
                .unwrap_or_else(|| panic!("{kind:?} flipped delta"));
            let rotated = apply_direction(&delta, ref_direction(second));
            assert!(
                (dot(rotated, ref_direction(first)) + 1.0).abs() < 1e-9,
                "{kind:?} flipped reverses the direction"
            );
        }
    }

    #[test]
    fn angle_and_perpendicular_do_not_invent_a_flipped_delta() {
        let first = face(Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        });
        let second = first;
        assert!(sub_element_delta(MateKind::Angle, Some(45.0), first, second, true).is_none());
        assert!(sub_element_delta(MateKind::Perpendicular, None, first, second, true).is_none());
    }

    #[test]
    fn concentric_axis_mate_aligns_the_lines_and_keeps_the_axial_slide() {
        let first = axis(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        );
        let second = axis(
            Point3 {
                x: 10.0,
                y: 5.0,
                z: 7.0,
            },
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        );
        let delta = sub_element_delta(MateKind::Concentric, None, first, second, false)
            .expect("a concentric axis delta");
        let direction = apply_direction(&delta, ref_direction(second));
        assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
        let moved = apply_point(
            &delta,
            Point3 {
                x: 10.0,
                y: 5.0,
                z: 7.0,
            },
        );
        assert!(moved.x.abs() < 1e-9 && moved.y.abs() < 1e-9, "{moved:?}");
        assert!(
            (moved.z - 7.0).abs() < 1e-9,
            "the axial slide is kept: {moved:?}"
        );

        // Solving the same pair again is a no-op.
        let settled = axis(moved, direction);
        let again = sub_element_delta(MateKind::Concentric, None, first, settled, false)
            .expect("a settled delta");
        assert!(transform_is_identity(&again), "{again:?}");

        // The flipped orientation reverses the axis direction by 180 degrees
        // while keeping the anchor on the same line.
        let flipped = sub_element_delta(MateKind::Concentric, None, first, settled, true)
            .expect("a flipped concentric delta");
        let reversed = apply_direction(&flipped, direction);
        assert!((reversed.z + 1.0).abs() < 1e-9, "{reversed:?}");
        let flipped_anchor = apply_point(&flipped, moved);
        assert!(
            flipped_anchor.x.abs() < 1e-9 && flipped_anchor.y.abs() < 1e-9,
            "{flipped_anchor:?}"
        );
        let trace = flipped.matrix[0][0] + flipped.matrix[1][1] + flipped.matrix[2][2];
        assert!((trace + 1.0).abs() < 1e-9, "a 180-degree rotation: {trace}");
    }

    #[test]
    fn concentric_axis_mate_rejects_planar_and_mixed_references() {
        let x = Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        let axis_ref = axis(Point3::default(), x);
        let face_ref = face(x);
        let edge_ref = edge(x);
        assert!(sub_element_delta(MateKind::Concentric, None, face_ref, face_ref, false).is_none());
        assert!(sub_element_delta(MateKind::Concentric, None, edge_ref, edge_ref, false).is_none());
        assert!(sub_element_delta(MateKind::Concentric, None, axis_ref, face_ref, false).is_none());
        assert!(sub_element_delta(MateKind::Coincident, None, axis_ref, axis_ref, false).is_none());
        assert!(sub_element_delta(MateKind::Parallel, None, axis_ref, axis_ref, false).is_none());
    }
}
