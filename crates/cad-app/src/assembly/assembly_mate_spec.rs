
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
    /// unknown cone half angle leaves both `None`. Concentric, Perpendicular
    /// and Distance accept any axis (Distance also accepts a planar face
    /// against a parallel axis, in either order); Parallel and Coincident
    /// accept an axis against another axis or a linear mesh edge in either
    /// order (rotating the second about its anchor, or making the supporting
    /// lines collinear); Tangent accepts a cylinder (`radius: Some`) or a
    /// cone with a known half angle and apex against a planar face, in either
    /// order.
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
