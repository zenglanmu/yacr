//! Bounded assembly slice: component inserts and component-origin mates.
//!
//! Components are ordinary block references (`SemanticGeometry::Insert`); this
//! module owns the mate graph and its placement rules. A mate always moves its
//! **second** component onto the first: coincident matches insertion points,
//! distance preserves the current direction at a fixed separation, and parallel
//! copies the first component's local X axis. Mates are session metadata written
//! to `tables/mates.json` at the snapshot boundary (minor 37), never a second
//! copy of the drawing.

use cad_db::DrawingDatabase;
use cad_domain::assembly::{MateKind, MateRow, MateTable};
use cad_domain::{BrepPlacement, BrepSurface, EntityId, Point3, SemanticGeometry, Transform3};

use crate::SessionState;

/// One session mate between two component INSERT entities.
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyMate {
    pub kind: MateKind,
    pub components: Vec<EntityId>,
    /// Only [`MateKind::Distance`] carries a scalar.
    pub value: Option<f64>,
    /// The two sub-element keys for a face/edge mate, or two `None` for a
    /// component-origin mate.
    pub sub_elements: Vec<Option<String>>,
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
        })
        .collect()
}

/// Drop mates whose components are missing or no longer INSERTs.
pub(crate) fn retain_valid_mates(mates: &mut Vec<AssemblyMate>, drawing: &DrawingDatabase) {
    mates.retain(|mate| {
        mate.components.len() == 2
            && mate.components.iter().enumerate().all(|(index, id)| {
                drawing
                    .entity(*id)
                    .is_some_and(|entity| match &entity.geometry {
                        SemanticGeometry::Insert { .. } => true,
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
fn local_x(entity: &cad_db::DbEntity) -> Point3 {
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
fn rotation_about(entity: &cad_db::DbEntity, angle: f64) -> Option<Transform3> {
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
fn distance_translation(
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

/// One resolved face/edge reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MateRef {
    Face { anchor: Point3, normal: Point3 },
    Edge { anchor: Point3, direction: Point3 },
}

fn normalized(vector: Point3) -> Option<Point3> {
    let length = vector.x.hypot(vector.y).hypot(vector.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: vector.x / length,
        y: vector.y / length,
        z: vector.z / length,
    })
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn decode_mesh_edge(key: &str) -> Option<(Point3, Point3)> {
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
fn edge_keys(entity: &cad_db::DbEntity) -> Vec<String> {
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
/// the edge's index in the body's sorted unique-edge list
/// (`mesh:edge-index:<n>`); the same index follows the body through every
/// transform. Face keys (`brep:face:<shell>/<face>`) are already stable.
pub(crate) fn canonical_sub_element(entity: &cad_db::DbEntity, key: &str) -> Option<String> {
    if key.starts_with("brep:face:") {
        return resolve_mate_ref(entity, key).map(|_| key.to_string());
    }
    if let Some(index) = key.strip_prefix("mesh:edge-index:") {
        let index = index.parse::<usize>().ok()?;
        return (index < edge_keys(entity).len()).then(|| key.to_string());
    }
    let keys = edge_keys(entity);
    keys.iter()
        .position(|existing| existing == key)
        .map(|index| format!("mesh:edge-index:{index}"))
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
        let BrepSurface::Plane { origin, normal, .. } = &face.surface else {
            return None;
        };
        let normal = if face.reversed {
            Point3 {
                x: -normal.x,
                y: -normal.y,
                z: -normal.z,
            }
        } else {
            *normal
        };
        let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
        Some(MateRef::Face {
            anchor: placement.apply(*origin),
            normal: normalized(placement.apply_direction(normal))?,
        })
    } else {
        let edge_key = if let Some(index) = key.strip_prefix("mesh:edge-index:") {
            edge_keys(entity).get(index.parse::<usize>().ok()?)?.clone()
        } else {
            key.to_string()
        };
        let (start, end) = decode_mesh_edge(&edge_key)?;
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
fn rotation_between(from: Point3, to: Point3) -> Option<Transform3> {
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
fn rotated_about(pivot: Point3, rotation: &Transform3) -> Transform3 {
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

/// The placement delta for one face/edge mate.
fn sub_element_delta(kind: MateKind, first: MateRef, second: MateRef) -> Option<Transform3> {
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
        MateKind::Distance => return None,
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

fn transform_is_noop(transform: &Transform3) -> bool {
    let identity = Transform3::identity().matrix;
    (0..3).all(|row| {
        (0..4).all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
    })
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
            let sub_delta = if mate.sub_elements.len() == 2 {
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
                sub_element_delta(mate.kind, first_ref, second_ref)
            } else {
                None
            };
            let delta = if mate.sub_elements.len() == 2 {
                let Some(delta) = sub_delta else {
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
                        let target = local_x(first);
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
fn insert_placement_differs(before: &cad_db::DbEntity, after: &cad_db::DbEntity) -> bool {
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

/// Whether a selected pair already carries this mate (order-insensitive).
pub(crate) fn has_mate(
    session: &SessionState,
    kind: MateKind,
    value: Option<f64>,
    first: EntityId,
    second: EntityId,
    sub_elements: &[Option<String>],
) -> bool {
    session.assembly_mates.iter().any(|mate| {
        mate.kind == kind
            && mate.value.map_or(value.is_none(), |existing| {
                value.is_some_and(|wanted| (existing - wanted).abs() < 1e-12)
            })
            && mate.components.len() == 2
            && mate.components.contains(&first)
            && mate.components.contains(&second)
            && mate.sub_elements == sub_elements
    })
}
