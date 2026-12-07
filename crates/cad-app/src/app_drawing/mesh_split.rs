//! Auto-split a mesh face after the concept domain draws a LINE across it.
//!
//! SketchUp turns an edge drawn on a face into a real face boundary. This layer
//! hooks that behaviour to the committed LINE: a plan-view segment is projected
//! onto a face plane it is parallel to, and the first closed `Mesh` row whose
//! planar face the segment crosses is split through `cad-mesh-edit`.
//!
//! Scope (deliberately narrow, see ADR-0107):
//! * only `SemanticGeometry::Mesh` rows in model space and only the **concept**
//!   application domain: other domains keep the plain LINE;
//! * one face per LINE (the first in entity/key order); a line that crosses a
//!   top and a bottom face at once splits one of them and reports that fact;
//! * the split is a second transaction (undo removes the split first, then the
//!   line); the drawn LINE row stays where it was drawn, it is not merged into
//!   the mesh;
//! * exact `Body3d` rows are never rewritten into meshes by this path.

use super::*;
use cad_domain::{ApplicationDomain, EntityId, Point3, SpaceId, SubElementId};
use std::collections::BTreeSet;

impl Application {
    /// Split the first mesh face the committed LINE crosses; `None` when no face
    /// is coplanar/parallel or the document is not the concept domain.
    pub(crate) fn split_mesh_face_by_line(
        &mut self,
        command: &Command,
        start: Point3,
        end: Point3,
    ) -> CadResult<Option<CommandOutcome>> {
        let found = {
            let Some(document) = self.workspace.documents.get(&command.document) else {
                return Ok(None);
            };
            if document.persistence.header.application_domain != Some(ApplicationDomain::Concept) {
                return Ok(None);
            }
            let mut found = None;
            'entities: for entity in document.drawing.entities() {
                if entity.space != SpaceId::Model {
                    continue;
                }
                let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
                    continue;
                };
                if mesh.face_sources.iter().all(Option::is_none) {
                    continue;
                }
                let keys: BTreeSet<&str> = mesh
                    .face_sources
                    .iter()
                    .filter_map(|source| source.as_ref().map(|id| id.source_key.as_str()))
                    .collect();
                for key in keys {
                    if let Ok(split) = cad_mesh_edit::split_face_projected(mesh, key, start, end) {
                        found = Some((entity.id, key.to_string(), split));
                        break 'entities;
                    }
                }
            }
            found
        };
        let Some((id, key, split)) = found else {
            return Ok(None);
        };
        let diagnostics = vec![Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "mesh.split_face".into(),
            message: format!(
                "split source face {key:?} into {:?}; {} -> {} triangle(s); the drawn LINE stays \
                 a separate row",
                split.created_key, split.triangles_before, split.triangles_after
            ),
        }];
        let outcome = self.commit_mesh_edits(
            command.document,
            vec![(id, split.mesh)],
            "split mesh face",
            diagnostics,
        )?;
        Ok(Some(outcome))
    }
}
