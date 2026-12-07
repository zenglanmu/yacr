//! Closed coplanar LINE loops create one planar face (the concept-domain
//! "drawing the last edge makes a face" behaviour).
//!
//! The detection runs after the committed LINE, over model-space `LINE` rows.
//! The shortest cycle through the new segment is taken, validated by
//! `cad-mesh-edit::face_from_loop` and inserted as one open `AcDbSubDMesh` row
//! whose triangles all carry the stable `loop:face:<hash>` key. The row is
//! selectable and paintable; it is **not** a closed body, so press/pull and face
//! move still refuse it by name.
//!
//! Scope: concept domain only, `LINE` rows only (not polylines), one face per
//! drawn line, second transaction (undo removes the face before the line).

use super::*;
use cad_domain::{ApplicationDomain, EntityId, Point3, SpaceId};
use std::collections::VecDeque;

impl Application {
    /// Create a face if the committed LINE closes a coplanar loop; `None`
    /// otherwise.
    pub(crate) fn create_face_for_line(
        &mut self,
        session: &SessionState,
        command: &Command,
        line_id: EntityId,
    ) -> CadResult<Option<CommandOutcome>> {
        let cycle = {
            let Some(document) = self.workspace.documents.get(&command.document) else {
                return Ok(None);
            };
            if document.persistence.header.application_domain != Some(ApplicationDomain::Concept) {
                return Ok(None);
            }
            let mut segments: Vec<(EntityId, Point3, Point3)> = Vec::new();
            for entity in document.drawing.entities() {
                if entity.space != SpaceId::Model {
                    continue;
                }
                if let SemanticGeometry::Line { start, end } = &entity.geometry {
                    segments.push((entity.id, *start, *end));
                }
            }
            let Some(seed) = segments.iter().position(|(id, _, _)| *id == line_id) else {
                return Ok(None);
            };
            let scale = segments
                .iter()
                .flat_map(|(_, a, b)| [*a, *b])
                .fold(1.0_f64, |max, p| {
                    max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
                });
            let tolerance = 1e-6 * scale;
            let mut vertices: Vec<Point3> = Vec::new();
            let node = |vertices: &mut Vec<Point3>, point: Point3| -> usize {
                if let Some(index) = vertices
                    .iter()
                    .position(|existing| distance(*existing, point) <= tolerance)
                {
                    return index;
                }
                vertices.push(point);
                vertices.len() - 1
            };
            let mut adjacency: Vec<Vec<(usize, usize)>> = Vec::new();
            let mut edges: Vec<(usize, usize)> = Vec::with_capacity(segments.len());
            for (index, (_, a, b)) in segments.iter().enumerate() {
                let na = node(&mut vertices, *a);
                let nb = node(&mut vertices, *b);
                if na == nb {
                    edges.push((na, nb));
                    continue;
                }
                while adjacency.len() < vertices.len() {
                    adjacency.push(Vec::new());
                }
                adjacency[na].push((nb, index));
                adjacency[nb].push((na, index));
                edges.push((na, nb));
            }
            while adjacency.len() < vertices.len() {
                adjacency.push(Vec::new());
            }
            let (a, b) = edges[seed];
            let mut visited = vec![false; vertices.len()];
            let mut parent: Vec<Option<(usize, usize)>> = vec![None; vertices.len()];
            let mut queue = VecDeque::from([a]);
            visited[a] = true;
            while let Some(current) = queue.pop_front() {
                for (next, edge) in &adjacency[current] {
                    if *edge == seed || visited[*next] {
                        continue;
                    }
                    visited[*next] = true;
                    parent[*next] = Some((current, *edge));
                    if *next == b {
                        break;
                    }
                    queue.push_back(*next);
                }
                if visited[b] {
                    break;
                }
            }
            if !visited[b] {
                return Ok(None);
            }
            let mut path: Vec<usize> = vec![b];
            let mut cursor = b;
            while let Some((previous, _)) = parent[cursor] {
                path.push(previous);
                cursor = previous;
                if cursor == a {
                    break;
                }
            }
            if cursor != a || path.len() < 3 {
                return Ok(None);
            }
            path.reverse();
            path.iter()
                .map(|index| vertices[*index])
                .collect::<Vec<_>>()
        };

        let face = match cad_mesh_edit::face_from_loop(&cycle) {
            Ok(face) => face,
            Err(_) => return Ok(None),
        };
        // Never create the same loop twice (drawing a duplicate edge or undoing
        // and redrawing must not stack a second face).
        {
            let Some(document) = self.workspace.documents.get(&command.document) else {
                return Ok(None);
            };
            let exists = document.drawing.entities().any(|entity| {
                matches!(&entity.geometry, SemanticGeometry::Mesh(mesh)
                if mesh.face_sources.iter().any(|source| {
                    source
                        .as_ref()
                        .is_some_and(|id| id.source_key == face.key)
                }))
            });
            if exists {
                return Ok(None);
            }
        }
        let vertices = face.mesh.vertices.len();
        let triangles = face.mesh.triangles.len();
        let key = face.key.clone();
        let diagnostics = vec![Diagnostic {
            code: "mesh.loop_face".into(),
            object: None,
            message: format!(
                "created one face from a closed {vertices}-vertex loop ({triangles} triangle(s), \
                 key {key:?}); the loop edges stay as drawn and the face is an open row"
            ),
        }];
        let outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Mesh(face.mesh),
            crate::app_drawing::MESH_TYPE_KEY,
            "create face",
        )?;
        let mut outcome = outcome;
        outcome.diagnostics.extend(diagnostics);
        Ok(Some(outcome))
    }
}

fn distance(a: Point3, b: Point3) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}
