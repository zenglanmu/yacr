//! Sticky edge topology for the concept domain (ADR-0110).
//!
//! A newly drawn LINE that crosses existing coplanar edges splits those edges at
//! the intersection:
//! * `LINE` rows are replaced by two halves in one transaction;
//! * mesh feature edges get a new vertex and their adjacent triangles fan, so the
//!   face stays conforming (the closed/open class is unchanged).
//!
//! The drawn line itself stays one row. The pass is concept-only, model-space
//! only and runs before the face-split/loop-face passes, so those see the already
//! split boundary vertices.

use super::*;
use cad_domain::{ApplicationDomain, EntityId, Point3, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_mesh_edit::split_edge_at;
use std::collections::BTreeMap;

impl Application {
    /// Split existing coplanar edges crossed by the committed LINE; `None` when
    /// the document is not the concept domain or nothing was crossed.
    pub(crate) fn split_crossed_edges(
        &mut self,
        command: &Command,
        new_line: EntityId,
        start: Point3,
        end: Point3,
    ) -> CadResult<Option<CommandOutcome>> {
        let (mesh_edits, line_splits) = {
            let Some(document) = self.workspace.documents.get(&command.document) else {
                return Ok(None);
            };
            if document.persistence.header.application_domain != Some(ApplicationDomain::Concept) {
                return Ok(None);
            }
            let scale = document
                .drawing
                .entities()
                .flat_map(|entity| match &entity.geometry {
                    SemanticGeometry::Line { start, end } => vec![*start, *end],
                    SemanticGeometry::Mesh(mesh) => mesh.vertices.clone(),
                    _ => Vec::new(),
                })
                .fold(1.0_f64, |max, p| {
                    max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
                });
            let tolerance = 1e-6 * scale;
            let mut mesh_edits = Vec::new();
            let mut line_splits = Vec::new();
            for entity in document.drawing.entities() {
                if entity.space != SpaceId::Model {
                    continue;
                }
                match &entity.geometry {
                    SemanticGeometry::Mesh(mesh) => {
                        let crossings = mesh_crossings(mesh, start, end, tolerance);
                        if crossings.is_empty() {
                            continue;
                        }
                        let mut product = mesh.clone();
                        let mut splits = 0;
                        for (key, point) in crossings {
                            if let Ok(split) = split_edge_at(&product, &key, point) {
                                product = split.mesh;
                                splits += 1;
                            }
                        }
                        if splits > 0 {
                            mesh_edits.push((entity.id, product, splits));
                        }
                    }
                    SemanticGeometry::Line {
                        start: line_start,
                        end: line_end,
                    } if entity.id != new_line => {
                        if let Some(point) =
                            line_crossing(*line_start, *line_end, start, end, tolerance)
                        {
                            line_splits.push((entity.id, point));
                        }
                    }
                    _ => {}
                }
            }
            (mesh_edits, line_splits)
        };
        let mut diagnostics = Vec::new();
        if !mesh_edits.is_empty() {
            let edits: Vec<(EntityId, cad_domain::Mesh)> = mesh_edits
                .iter()
                .map(|(id, mesh, _)| (*id, mesh.clone()))
                .collect();
            for (id, _, splits) in &mesh_edits {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(id.0)),
                    code: "mesh.edge_split".into(),
                    message: format!(
                        "split {splits} crossed mesh edge(s); the adjacent triangles fanned and the \
                         topology class is unchanged"
                    ),
                });
            }
            self.commit_mesh_edits(
                command.document,
                edits,
                "split crossed mesh edges",
                diagnostics.clone(),
            )?;
        }
        for (old_id, point) in line_splits {
            let (new_ids, old_label) = self.split_line_at(command, old_id, point)?;
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(old_id.0)),
                code: "sticky.line_split".into(),
                message: format!(
                    "split {old_label} at ({}, {}, {}) into {} and {}",
                    point.x, point.y, point.z, new_ids.0 .0, new_ids.1 .0
                ),
            });
        }
        if diagnostics.is_empty() {
            return Ok(None);
        }
        let mut outcome = CommandOutcome::none();
        outcome.diagnostics = diagnostics;
        Ok(Some(outcome))
    }

    /// Replace one LINE with its two halves at `point` in one transaction.
    fn split_line_at(
        &mut self,
        command: &Command,
        old_id: EntityId,
        point: Point3,
    ) -> CadResult<((EntityId, EntityId), &'static str)> {
        let mut candidate = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            document.drawing.as_ref().clone()
        };
        let before = candidate
            .entity(old_id)
            .cloned()
            .ok_or_else(|| CadError::InvalidInput("split line no longer exists".into()))?;
        let (start, end) = match before.geometry {
            SemanticGeometry::Line { start, end } => (start, end),
            _ => {
                return Err(CadError::InvalidInput(
                    "sticky split target is not a LINE".into(),
                ))
            }
        };
        let first = candidate.allocate_entity_id();
        let second = candidate.allocate_entity_id();
        let transaction = crate::app_drawing::next_transaction_id();
        let mut staged =
            candidate.begin_drawing_transaction("split line at intersection", transaction)?;
        staged.delete_entity(old_id)?;
        let halves = [(first, start, point), (second, point, end)];
        for (id, from, to) in halves {
            let mut entity = before.clone();
            entity.id = id;
            entity.object.id = ObjectId(id.0);
            entity.object.revision = Revision(0);
            entity.object.source_handle = None;
            entity.geometry = SemanticGeometry::Line {
                start: from,
                end: to,
            };
            staged.insert_entity(entity)?;
        }
        let change_set = staged.commit()?;
        let first_after = candidate
            .entity(first)
            .cloned()
            .ok_or_else(|| CadError::Invariant("the first line half vanished".into()))?;
        let second_after = candidate
            .entity(second)
            .cloned()
            .ok_or_else(|| CadError::Invariant("the second line half vanished".into()))?;
        let patches = vec![
            drawing_patch(old_id, Some(before), None),
            drawing_patch(first, None, Some(first_after)),
            drawing_patch(second, None, Some(second_after)),
        ];
        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "split line at intersection".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(((first, second), "LINE"))
    }
}

/// Every feature edge of `mesh` crossed by the segment, with the edge's current
/// geometry-derived key and the intersection point.
type MeshEdgeKey = ([u64; 3], [u64; 3]);
type MeshEdgeValue = (Point3, Point3, Vec<Option<String>>);

fn mesh_crossings(
    mesh: &cad_domain::Mesh,
    start: Point3,
    end: Point3,
    tolerance: f64,
) -> Vec<(String, Point3)> {
    let mut edges: BTreeMap<MeshEdgeKey, MeshEdgeValue> = BTreeMap::new();
    let sources = if mesh.face_sources.len() == mesh.triangles.len() {
        mesh.face_sources.as_slice()
    } else {
        return Vec::new();
    };
    for (triangle, source) in mesh.triangles.iter().zip(sources.iter()) {
        let Some(points) = triangle
            .iter()
            .map(|index| mesh.vertices.get(*index as usize).copied())
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        let corners: [Point3; 3] = match points.try_into() {
            Ok(corners) => corners,
            Err(_) => continue,
        };
        for (a, b) in [
            (corners[0], corners[1]),
            (corners[1], corners[2]),
            (corners[2], corners[0]),
        ] {
            let ka = canonical_point(a);
            let kb = canonical_point(b);
            let (lo, hi, from, to) = if ka <= kb {
                (ka, kb, a, b)
            } else {
                (kb, ka, b, a)
            };
            edges
                .entry((lo, hi))
                .or_insert_with(|| (from, to, Vec::new()))
                .2
                .push(source.as_ref().map(|id| id.source_key.clone()));
        }
    }
    let mut crossings = Vec::new();
    for (_, (a, b, keys)) in edges {
        let feature = keys.len() == 1 || keys.windows(2).any(|pair| pair[0] != pair[1]);
        if !feature {
            continue;
        }
        if let Some((point, _, edge_t)) = segment_intersection(start, end, a, b, tolerance) {
            if edge_t > 1e-9 && edge_t < 1.0 - 1e-9 {
                crossings.push((cad_domain::mesh_edge_key(a, b), point));
            }
        }
    }
    crossings
}

/// The intersection of the new segment with an existing LINE, if it lands in
/// the existing line's interior (a crossing or a T-junction on the new endpoint).
fn line_crossing(
    old_start: Point3,
    old_end: Point3,
    start: Point3,
    end: Point3,
    tolerance: f64,
) -> Option<Point3> {
    let (point, _, old_t) = segment_intersection(start, end, old_start, old_end, tolerance)?;
    if old_t <= 1e-9 || old_t >= 1.0 - 1e-9 {
        return None;
    }
    // An intersection at an existing endpoint is already a vertex; splitting
    // there would create a zero-length half.
    (distance(point, old_start).min(distance(point, old_end)) > tolerance).then_some(point)
}

/// Closest-point intersection of two 3D segments: the midpoint and both
/// parameters when the closest distance is within `tolerance`.
fn segment_intersection(
    a: Point3,
    b: Point3,
    c: Point3,
    d: Point3,
    tolerance: f64,
) -> Option<(Point3, f64, f64)> {
    let u = sub(b, a);
    let v = sub(d, c);
    let w = sub(a, c);
    let aa = dot(u, u);
    let bb = dot(u, v);
    let cc = dot(v, v);
    let dd = dot(u, w);
    let ee = dot(v, w);
    let denominator = aa * cc - bb * bb;
    if denominator.abs() <= 1e-18 * (aa * cc).max(1.0) {
        return None;
    }
    let mut t = (bb * ee - cc * dd) / denominator;
    let mut s = (aa * ee - bb * dd) / denominator;
    t = t.clamp(0.0, 1.0);
    s = s.clamp(0.0, 1.0);
    let point_a = add(a, mul(u, t));
    let point_b = add(c, mul(v, s));
    if distance(point_a, point_b) > tolerance {
        return None;
    }
    Some((
        Point3 {
            x: (point_a.x + point_b.x) * 0.5,
            y: (point_a.y + point_b.y) * 0.5,
            z: (point_a.z + point_b.z) * 0.5,
        },
        t,
        s,
    ))
}

fn canonical_point(point: Point3) -> [u64; 3] {
    [
        canonical_bits(point.x),
        canonical_bits(point.y),
        canonical_bits(point.z),
    ]
}

fn canonical_bits(value: f64) -> u64 {
    if value == 0.0 {
        0.0f64.to_bits()
    } else {
        value.to_bits()
    }
}

fn distance(a: Point3, b: Point3) -> f64 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn mul(a: Point3, factor: f64) -> Point3 {
    Point3 {
        x: a.x * factor,
        y: a.y * factor,
        z: a.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
