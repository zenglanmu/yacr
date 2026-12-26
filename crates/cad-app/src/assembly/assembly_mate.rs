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
    /// Whether a flippable mate is aligned in its reversed orientation. For an
    /// angle/perpendicular/distance mate the flag records the one-shot
    /// `MATEFLIP` side move; the steady-state solver keeps the stored side.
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
/// The placement delta that puts the second of two infinite lines at the
/// requested shortest distance from the first: translate the second line along
/// the common perpendicular of the unit directions (for parallel lines, along
/// their perpendicular separation) to the side it is currently on, mirrored
/// once when `flipped`. Only the second component is translated, so the line
/// directions stay put. Two lines that share one line have no unique
/// separation direction (`None`); a zero distance has no side for `MATEFLIP`
/// (handled by the caller). Used by the axis/axis and linear mesh-edge/edge
/// distance mates.
pub(crate) fn line_pair_distance_delta(
    first_anchor: Point3,
    first_direction: Point3,
    second_anchor: Point3,
    second_direction: Point3,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    let value = value.filter(|v| v.is_finite() && *v >= 0.0)?;
    let d1 = normalized(first_direction)?;
    let d2 = normalized(second_direction)?;
    let offset = Point3 {
        x: second_anchor.x - first_anchor.x,
        y: second_anchor.y - first_anchor.y,
        z: second_anchor.z - first_anchor.z,
    };
    let n = match normalized(cross(d1, d2)) {
        Some(unit) => unit,
        None => {
            let along = dot(offset, d1);
            normalized(Point3 {
                x: offset.x - d1.x * along,
                y: offset.y - d1.y * along,
                z: offset.z - d1.z * along,
            })?
        }
    };
    let signed = dot(offset, n);
    let side = if signed < -1e-12 { -1.0 } else { 1.0 };
    let target_signed = if flipped { -side * value } else { side * value };
    let shift = target_signed - signed;
    Some(Transform3::translation(Point3 {
        x: n.x * shift,
        y: n.y * shift,
        z: n.z * shift,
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
    /// B-rep placement) for a cylinder and `None` for a cone. A cone with a
    /// valid half angle (0 < theta <= 90 degrees, `sin_half_angle > 0` and
    /// `cos_half_angle >= 0` in the B-rep record) also carries
    /// `half_angle = Some(theta)` and `apex = Some(world apex)`, where the
    /// placement-mapped apex is `apply(origin - axis * (radius * cos / sin))`
    /// (the reference-section radius over the cone slope). An invalid or
    /// unknown cone half angle leaves both `None`. Concentric, Parallel,
    /// Perpendicular and Distance accept any axis (Distance also accepts a
    /// planar face against a parallel axis, in either order); Coincident
    /// accepts an axis against another axis or a linear mesh edge in either
    /// order (making the supporting lines collinear); Tangent accepts a
    /// cylinder (`radius: Some`) or a cone with a known half angle and apex
    /// against a planar face, in either order.
    Axis {
        anchor: Point3,
        direction: Point3,
        radius: Option<f64>,
        half_angle: Option<f64>,
        apex: Option<Point3>,
    },
    /// A spherical B-rep face's centre and world radius: the placement-mapped
    /// sphere centre plus the placement-scaled radius. It has no direction, so
    /// `Concentric` accepts it (sphere–sphere coincident centres, or
    /// sphere–axis with the sphere centre on the axis; the radius is ignored
    /// there) and `Tangent` accepts it against a planar face (centre-to-plane
    /// distance = radius, in either selection order), against a cylinder axis
    /// (centre-to-axis distance `r_sphere + r_cylinder`, either order, no
    /// flipped side) or against another sphere centre (centre distance
    /// `r1 + r2`, or `|r1 - r2|` when the row is flipped). `MATEFLIP` refuses
    /// a concentric row that names one and a sphere/cylinder tangent row; a
    /// plane/sphere tangent row flips between the two sides of the plane and a
    /// sphere/sphere row switches between external and internal tangency.
    Center {
        anchor: Point3,
        radius: f64,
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
/// The perpendicular offset from the line through `anchor` along the unit
/// `direction` to `point`: the component of `point - anchor` perpendicular to
/// the direction. The coordinate along the direction is unchanged, so a point
/// already on the line returns the zero vector. Moving the line by this offset
/// puts the point on it; moving the point by its negative lands it on the line.
fn point_to_line(point: Point3, anchor: Point3, direction: Point3) -> Point3 {
    let along = dot(
        Point3 {
            x: point.x - anchor.x,
            y: point.y - anchor.y,
            z: point.z - anchor.z,
        },
        direction,
    );
    Point3 {
        x: point.x - anchor.x - direction.x * along,
        y: point.y - anchor.y - direction.y * along,
        z: point.z - anchor.z - direction.z * along,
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
/// The placement delta for one face/edge/axis mate or one face/face,
/// axis/axis, edge/edge, planar-face/parallel-edge, planar-face/sphere-centre,
/// sphere-centre/sphere-centre or planar-face/parallel-axis distance mate
/// (`concentric` aligns lines; `parallel`/`perpendicular`/`angle` rotate the
/// second direction, mirrored when flipped; `distance` only translates along
/// the separation direction, on the current side).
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
            let line = |reference: MateRef| match reference {
                MateRef::Axis {
                    anchor, direction, ..
                }
                | MateRef::Edge { anchor, direction } => Some((anchor, direction)),
                _ => None,
            };
            let (first_anchor, first_direction) = line(first)?;
            let (second_anchor, second_direction) = line(second)?;
            return super::mate_line::line_coincident_delta(
                first_anchor,
                first_direction,
                second_anchor,
                second_direction,
                flipped,
            );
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
        if kind == MateKind::Parallel {
            // Two axes only need to be parallel: rotate the second about its
            // anchor to the first direction (or its negation when flipped);
            // no translation, so offset axes stay offset.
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
            return Some(rotated_about(second_anchor, &rotation));
        }
        if kind == MateKind::Perpendicular {
            // Two axes only need to be perpendicular: rotate the second
            // about its anchor to the 90° direction closest to its current
            // one (a deterministic perpendicular when collinear), negated
            // when flipped; no translation, so offset axes stay offset.
            let target = direction_at_angle(
                first_direction,
                second_direction,
                std::f64::consts::FRAC_PI_2,
            )?;
            let target = if flipped {
                Point3 {
                    x: -target.x,
                    y: -target.y,
                    z: -target.z,
                }
            } else {
                target
            };
            let rotation = rotation_between(second_direction, target)?;
            return Some(rotated_about(second_anchor, &rotation));
        }
        if kind == MateKind::Angle {
            // Two axes at the requested angle: rotate the second about its
            // anchor to that angle from the first on the side it is on,
            // mirrored when flipped; no translation, so offset axes stay
            // offset and a settled pair is a no-op.
            return super::mate_flip::angle_side_delta(
                kind,
                value,
                first_direction,
                second_direction,
                second_anchor,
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
