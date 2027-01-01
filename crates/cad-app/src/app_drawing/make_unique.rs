//! `MAKEUNIQUE`: clone one block definition so a single reference diverges
//! (SketchUp's "Make Unique" on a component instance).
//!
//! The current selection is the whole input: exactly one directly addressable
//! **model-space** [`SemanticGeometry::Insert`]. The command clones the
//! referenced definition (fresh [`EntityId`] for every member, same geometry /
//! layer / draw order, `space = SpaceId::Block(new_block)`), retargets only the
//! selected reference to the clone, and leaves every other reference on the
//! original definition. Definition, members and the retargeted reference commit
//! in **one** transaction / one undo step.
//!
//! ## Names
//!
//! The clone is named `"<source> unique"`, then `"<source> unique 2"`, … — the
//! first suffix whose name does not resolve in the drawing (`block_by_name`,
//! exact then ASCII case-insensitive, exactly like `BLOCK`'s duplicate rule).
//! The scan is bounded (`makeunique.name_exhausted`), so a hostile name table
//! cannot turn generation into an unbounded loop.
//!
//! ## Refusals (all before any write, never a partial clone)
//!
//! | code | meaning |
//! | --- | --- |
//! | `makeunique.payload` | the command takes no payload; the selection is the input |
//! | `makeunique.selection` | the selection is empty or holds more than one reference |
//! | `makeunique.not_addressable` | the ref is another document's, an instance member or a sub-element |
//! | `makeunique.not_insert` | the selected entity is missing or is not a block reference |
//! | `makeunique.space` | the reference is paper space or a block member |
//! | `makeunique.block_missing` | the referenced block definition is gone |
//! | `makeunique.unnamed_block` | the definition has no stored name/base point |
//! | `makeunique.dynamic_visibility` | the definition carries a dynamic-visibility descriptor (not modelled) |
//! | `makeunique.name_exhausted` | every bounded `"<source> unique N"` name is taken |
//!
//! A locked member/reference layer is refused by the stager's own
//! `layer.locked` chokepoint. Viewer mode is refused by the command's Work-only
//! authorization.
//!
//! ## Result
//!
//! The success diagnostic is `drawing.makeunique`; the selected reference keeps
//! its id, layer, draw order, transform and instance attribute values, and the
//! session selection is unchanged (it still names the same entity id).

use super::*;
use cad_db::{BlockDefinition, BlockMetadata, BlockPatch, BlockRow};
use cad_history::{DrawingPatch, DrawingUndoRecord};

/// The hard cap on the `"<source> unique N"` suffix scan.
///
/// A bound keeps a hostile table from turning name generation into an unbounded
/// loop; reaching it is `makeunique.name_exhausted`, never a reused name.
const MAX_MAKEUNIQUE_SUFFIX: usize = 10_000;

/// A `MAKEUNIQUE` refusal: `InvalidInput` carrying its stable code.
fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// Clone the selected reference's definition and retarget just that instance.
    ///
    /// One transaction / one undo step; every refusal leaves the drawing, the
    /// block table, the history and the session selection untouched.
    pub(crate) fn make_unique(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(refusal(
                "makeunique.payload",
                "MAKEUNIQUE takes no payload; the current selection is the input",
            ));
        }
        // 1. Exactly one directly addressable reference in this document.
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(refusal(
                "makeunique.selection",
                format!(
                    "MAKEUNIQUE needs exactly one selected block reference, got {} object(s)",
                    refs.len()
                ),
            ));
        }
        let reference = refs[0].clone();
        if reference.document != command.document
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return Err(refusal(
                "makeunique.not_addressable",
                format!(
                    "MAKEUNIQUE target {} is another document's object, a block-instance member or \
                     a sub-element; only a directly addressable model-space reference can be made \
                     unique",
                    reference.entity.0
                ),
            ));
        }

        let document_id = command.document;
        // 2. Resolve and validate the reference and its definition against the
        //    authoritative drawing, as plain data, before any transaction.
        let (source, source_block) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| refusal("makeunique.not_insert", "document not open"))?;
            let drawing = document.drawing.as_ref();
            let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                refusal(
                    "makeunique.not_insert",
                    format!(
                        "MAKEUNIQUE target {} does not exist in this drawing",
                        reference.entity.0
                    ),
                )
            })?;
            let source_block = match &source.geometry {
                SemanticGeometry::Insert { block, .. } => *block,
                _ => {
                    return Err(refusal(
                        "makeunique.not_insert",
                        format!("MAKEUNIQUE target {} is not a block reference", source.id.0),
                    ));
                }
            };
            if source.space != SpaceId::Model {
                return Err(refusal(
                    "makeunique.space",
                    format!(
                        "MAKEUNIQUE target {} is not a model-space reference; paper space and block \
                         members are not addressable",
                        source.id.0
                    ),
                ));
            }
            if drawing.block(source_block).is_none() {
                return Err(refusal(
                    "makeunique.block_missing",
                    format!(
                        "MAKEUNIQUE target {} references block {:?}, which does not exist in this \
                         drawing",
                        source.id.0, source_block
                    ),
                ));
            }
            (source, source_block)
        };

        // 3. The definition metadata, its member list, the clone name and the
        //    dynamic-visibility policy. A definition with no stored name/base
        //    point is never given an invented one.
        let (name, base_point, source_members) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| refusal("makeunique.not_insert", "document not open"))?;
            let drawing = document.drawing.as_ref();
            let metadata = drawing.block_metadata(source_block).ok_or_else(|| {
                refusal(
                    "makeunique.unnamed_block",
                    format!(
                        "block {:?} has no stored name/base point; MAKEUNIQUE will not invent one",
                        source_block
                    ),
                )
            })?;
            if metadata.name.trim().is_empty() {
                return Err(refusal(
                    "makeunique.unnamed_block",
                    format!("block {:?} has an empty stored name", source_block),
                ));
            }
            if drawing.block_dynamic_visibility(source_block).is_some() {
                return Err(refusal(
                    "makeunique.dynamic_visibility",
                    format!(
                        "block {:?} carries a dynamic-visibility descriptor; cloning dynamic \
                         visibility is not modelled",
                        source_block
                    ),
                ));
            }
            let source_definition = drawing
                .block(source_block)
                .ok_or_else(|| refusal("makeunique.block_missing", "block vanished"))?;
            let source_name = metadata.name.trim();
            let mut suffix = 1usize;
            let name = loop {
                let candidate = if suffix == 1 {
                    format!("{source_name} unique")
                } else {
                    format!("{source_name} unique {suffix}")
                };
                if drawing.block_by_name(&candidate).is_none() {
                    break candidate;
                }
                if suffix >= MAX_MAKEUNIQUE_SUFFIX {
                    return Err(refusal(
                        "makeunique.name_exhausted",
                        format!(
                            "MAKEUNIQUE could not find a free name among '{source_name} unique'..\
                             '{source_name} unique {MAX_MAKEUNIQUE_SUFFIX}'"
                        ),
                    ));
                }
                suffix += 1;
            };
            (
                name,
                metadata.base_point,
                source_definition.entities.clone(),
            )
        };

        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| refusal("makeunique.not_insert", "document not open"))?
            .drawing
            .as_ref()
            .clone();

        // 4. The clone's id, its fresh member ids and the captured display
        //    states. Every allocation happens before the transaction borrows the
        //    candidate.
        let new_block = candidate.allocate_block_id();
        let mut members: Vec<(EntityId, DbEntity, cad_db::EntityDisplayState)> =
            Vec::with_capacity(source_members.len());
        for member_id in &source_members {
            let source_member = candidate.entity(*member_id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block {:?} lists member {:?}, which does not exist",
                    source_block, member_id
                ))
            })?;
            let source_display = candidate.entity_display_state(*member_id);
            let new_id = candidate.allocate_entity_id();
            let member = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(new_id.0),
                    type_key: source_member.object.type_key.clone(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                // Layer, geometry and draw order are preserved exactly; a nested
                // INSERT keeps its existing block reference, and only the member
                // space moves into the new definition.
                layer: source_member.layer,
                space: SpaceId::Block(new_block),
                geometry: source_member.geometry.clone(),
                draw_order: source_member.draw_order,
            };
            // The display state is the member's own render attributes plus its
            // membership in the **new** block. Copying the source block id would
            // register the fresh id in the source definition's member list.
            let display = cad_db::EntityDisplayState {
                attributes: source_display.attributes,
                visibility: cad_db::VisibilityMembership {
                    blocks: vec![new_block],
                    visibility: Vec::new(),
                },

                construct_line: None,
            };
            members.push((new_id, member, display));
        }
        // The stored member list is ordered by draw order (the database's own
        // membership rule), with the id as the stable tie-break.
        members.sort_by_key(|(id, member, _)| (member.draw_order, id.0));
        let member_ids: Vec<EntityId> = members.iter().map(|(id, _, _)| *id).collect();

        // 5. Only the selected reference is retargeted: transform, layer, draw
        //    order, space and the instance attribute values stay bit-for-bit.
        let retargeted = DbEntity {
            geometry: match &source.geometry {
                SemanticGeometry::Insert {
                    transform,
                    attributes,
                    ..
                } => SemanticGeometry::Insert {
                    block: new_block,
                    transform: *transform,
                    attributes: attributes.clone(),
                },
                other => {
                    return Err(CadError::Invariant(format!(
                        "MAKEUNIQUE target changed kind to {} before retargeting",
                        geometry_kind(other)
                    )));
                }
            },
            ..source.clone()
        };

        let block_row = BlockRow {
            definition: BlockDefinition {
                id: new_block,
                entities: member_ids.clone(),
                // The source carries no dynamic-visibility descriptor (refused
                // above), so the clone has none either.
                dynamic_visibility: None,
            },
            metadata: Some(BlockMetadata {
                name: name.clone(),
                base_point,
            }),
        };

        // 6. One transaction: the definition row, the fresh members (with their
        //    rewritten display states) and the retargeted reference update.
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("make unique", transaction)?;
            for (id, member, display) in &members {
                staged.insert_entity(member.clone())?;
                staged.update_entity_display_state(*id, display)?;
            }
            staged.stage_create_block(block_row.clone())?;
            staged.update_entity(retargeted.clone())?;
            staged.commit()?
        };

        // 7. Read every committed row back so the patches carry the exact stored
        //    value, never a re-derivation.
        let mut patches: Vec<DrawingPatch> = Vec::with_capacity(members.len() + 1);
        for (id, _, _) in &members {
            let after = candidate
                .entity(*id)
                .cloned()
                .ok_or_else(|| CadError::Invariant("make-unique member vanished".into()))?;
            patches.push(DrawingPatch {
                id: *id,
                before: None,
                after: Some(after),
                before_state: None,
                after_state: Some(candidate.entity_display_state(*id)),
            });
        }
        let committed_reference = candidate
            .entity(reference.entity)
            .cloned()
            .ok_or_else(|| CadError::Invariant("make-unique reference vanished".into()))?;
        patches.push(DrawingPatch {
            id: reference.entity,
            before: Some(source.clone()),
            after: Some(committed_reference),
            before_state: None,
            after_state: None,
        });
        let committed_row = BlockRow {
            definition: candidate.block(new_block).cloned().ok_or_else(|| {
                CadError::Invariant("make-unique block definition vanished".into())
            })?,
            metadata: candidate.block_metadata(new_block).cloned(),
        };
        let member_count = member_ids.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "make unique".into(),
                patches,
                block_patches: vec![BlockPatch {
                    id: new_block,
                    before: None,
                    after: Some(committed_row),
                }],
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        // 8. The reference keeps its id, so the session selection is untouched.
        Ok(CommandOutcome {
            objects: vec![ObjectId(reference.entity.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(reference.entity.0)),
                code: "drawing.makeunique".into(),
                message: format!(
                    "MAKEUNIQUE: cloned block {} '{}' into {} '{}' with {member_count} member(s) \
                     for reference {}",
                    source_block.0,
                    self.block_name(document_id, source_block),
                    new_block.0,
                    name,
                    reference.entity.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// The stored table name of `block`, or a neutral `"<unnamed>"` for a
    /// diagnostic. Never invents a name.
    fn block_name(&self, document: DocumentId, block: BlockId) -> String {
        self.workspace
            .documents
            .get(&document)
            .and_then(|document| document.drawing.block_name(block))
            .unwrap_or("<unnamed>")
            .to_string()
    }
}
