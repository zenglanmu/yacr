//! Post-pass: resolve imported HATCH boundary handles into entity associations.
//!
//! `read_entities` converts each HATCH before every later entity has an id, so
//! the endpoints named by group `97`/`330` cannot be resolved at conversion
//! time. This pass runs after the entity walk and maps each source handle
//! through `entity_by_handle`, recording the association on the stored
//! `HatchGeometry`. A handle that was not imported (dropped at the entity limit,
//! or naming a non-imported record) is reported, never replaced by a guessed
//! entity; when nothing resolves the hatch stays non-associative.

use super::*;

impl<'a> ImporterBuilder<'a> {
    pub(crate) fn link_hatch_associations(&mut self) -> CadResult<()> {
        let pending = std::mem::take(&mut self.hatch_assoc_pending);
        for (source_handle, raw_paths) in pending {
            let Some(entity_id) = self.entity_by_handle.get(&source_handle).copied() else {
                // The hatch itself was not imported (for example dropped at the
                // entity limit); its drop is already accounted for.
                continue;
            };
            let mut missing: Vec<u64> = Vec::new();
            let mut paths = Vec::new();
            for (loop_index, handles) in raw_paths {
                let mut boundaries: Vec<EntityId> = Vec::new();
                for handle in handles {
                    if handle == 0 {
                        missing.push(handle);
                        continue;
                    }
                    match self.entity_by_handle.get(&handle).copied() {
                        Some(boundary) => {
                            if !boundaries.contains(&boundary) {
                                boundaries.push(boundary);
                            }
                        }
                        None => missing.push(handle),
                    }
                }
                if !boundaries.is_empty() {
                    paths.push(HatchAssocPath::new(loop_index, boundaries));
                }
            }
            if !missing.is_empty() {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.hatch_assoc_boundary_missing".into(),
                    message: format!(
                        "HATCH (source handle {source_handle:X}) boundary association names \
                         source handle(s) [{}] that were not imported; those handles stay \
                         unassociated and only the resolved boundary entities are recorded",
                        missing
                            .iter()
                            .map(|handle| format!("{handle:X}"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                });
            }
            if paths.is_empty() {
                continue;
            }
            let Some(SemanticGeometry::Hatch(hatch)) =
                self.builder.entity_geometry(entity_id).cloned()
            else {
                continue;
            };
            let assoc = HatchAssociativity::new(paths);
            let updated = match hatch.with_associativity(Some(assoc)) {
                Ok(updated) => updated,
                Err(error) => {
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.hatch_assoc_invalid".into(),
                        message: format!(
                            "HATCH (source handle {source_handle:X}) boundary association was \
                             refused by the domain model: {error}"
                        ),
                    });
                    continue;
                }
            };
            if let Err(error) = self
                .builder
                .set_entity_geometry(entity_id, SemanticGeometry::Hatch(Box::new(updated)))
            {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.hatch_assoc_failed".into(),
                    message: format!(
                        "HATCH (source handle {source_handle:X}) boundary association could not \
                         be stored: {error}"
                    ),
                });
            }
        }
        Ok(())
    }
}
