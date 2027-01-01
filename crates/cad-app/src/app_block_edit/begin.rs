//! `BEDIT` / `-BEDIT`: open one named block definition for editing.
//!
//! The definition's members are copied into model space (one transaction / one
//! undo step). The copies carry the members' geometry bit-for-bit (block
//! coordinates == model coordinates, identity placement), layer and render
//! attributes; they are the working copies the user edits until `BCLOSE`.

use super::*;
use crate::app_drawing::{class_name, next_transaction_id};
use cad_db::{DbEntity, DrawingDatabase, EntityRenderAttributes};
use cad_domain::{BlockId, EntityId, Revision, SpaceId};
use std::collections::{BTreeMap, BTreeSet};

impl Application {
    /// `BEDIT <block-name>` / `-BEDIT <block-name>`.
    pub(super) fn bedit_begin(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let raw_name = match &command.payload {
            CommandPayload::BEdit(name) => name.clone(),
            CommandPayload::None => {
                return Err(invalid(
                    "bedit",
                    "needs_block",
                    "BEDIT needs a block name (BEDIT <block-name>); this build has no block \
                     editor dialog and does not guess a block",
                ))
            }
            _ => {
                return Err(invalid(
                    "bedit",
                    "invalid_option",
                    "BEDIT takes one block name; no other payload is accepted",
                ))
            }
        };
        if session.block_edit.is_active() {
            return Err(invalid(
                "bedit",
                "already_editing",
                "a block edit is already active; finish it with BCLOSE SAVE|DISCARD",
            ));
        }
        if session.refedit.is_active() {
            return Err(invalid(
                "bedit",
                "refedit_active",
                "an in-place reference edit is active; finish it with REFCLOSE SAVE|DISCARD \
                 first",
            ));
        }
        let name = raw_name.trim();
        if name.is_empty() {
            return Err(invalid(
                "bedit",
                "needs_block",
                "BEDIT needs a non-empty block name",
            ));
        }
        if name.contains('\r') || name.contains('\n') {
            return Err(invalid(
                "bedit",
                "invalid_name",
                "BEDIT block name must be a single line",
            ));
        }
        let characters = name.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(invalid(
                "bedit",
                "invalid_name",
                format!("BEDIT allows at most {MAX_TOOL_TEXT_CHARS} characters, got {characters}"),
            ));
        }

        let document_id = command.document;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("bedit", "unknown_block", "document not open"))?
            .drawing
            .as_ref()
            .clone();

        let block = resolve_block_name(&candidate, name)?;
        let definition = candidate.block(block).cloned().ok_or_else(|| {
            invalid(
                "bedit",
                "unknown_block",
                format!("block {} is not in the database", block.0),
            )
        })?;
        let metadata = candidate.block_metadata(block).cloned();
        if candidate.is_xref_block(block) {
            let xref_name = candidate
                .external_reference_for_block(block)
                .map(|reference| reference.name.clone())
                .unwrap_or_else(|| "<unknown>".to_string());
            return Err(invalid(
                "bedit",
                "xref_block_unsupported",
                format!(
                    "block {} belongs to external reference '{xref_name}'; BEDIT cannot edit an \
                     xref definition because this build has no write-back to the referenced \
                     drawing (editing the local merged copy would silently diverge from it)",
                    block.0
                ),
            ));
        }

        // A self-referential definition is already malformed; opening it would
        // copy a reference to the block into its own working set, and saving
        // would move it straight back. Refuse before any write.
        for member in &definition.entities {
            let child = candidate.entity(*member).cloned().ok_or_else(|| {
                invalid(
                    "bedit",
                    "clone_failed",
                    format!("block member {} is not in the database", member.0),
                )
            })?;
            if let SemanticGeometry::Insert {
                block: referenced, ..
            } = &child.geometry
            {
                if *referenced == block {
                    return Err(invalid(
                        "bedit",
                        "self_reference",
                        format!(
                            "block {} contains a reference to itself (member {}); a block cannot \
                             contain an instance of itself",
                            block.0, member.0
                        ),
                    ));
                }
            }
        }

        // Every entity that exists before the copies are inserted (the begin
        // snapshot), plus the entity-id allocator watermark: every entity
        // created while the session is active gets an id at or above it (the
        // allocator is monotonic), which is what tells a newly drawn entity
        // from a pre-existing one.
        let preexisting: BTreeSet<EntityId> =
            candidate.entities().map(|entity| entity.id).collect();
        let next_entity_id = candidate.next_entity_id();

        // The copies take the model-space draw order above every existing
        // model-space entity, in member order.
        let base_order = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let mut clones: Vec<DbEntity> = Vec::with_capacity(definition.entities.len());
        let mut display: Vec<(EntityId, EntityRenderAttributes)> =
            Vec::with_capacity(definition.entities.len());
        let mut clone_of: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        let mut members: Vec<BlockEditMember> = Vec::with_capacity(definition.entities.len());
        for (index, member) in definition.entities.iter().enumerate() {
            let child = candidate.entity(*member).cloned().ok_or_else(|| {
                invalid(
                    "bedit",
                    "clone_failed",
                    format!("block member {} is not in the database", member.0),
                )
            })?;
            let draw_order = base_order.checked_add(index as i64).ok_or_else(|| {
                invalid(
                    "bedit",
                    "order_exhausted",
                    "the model draw order would overflow i64, so nothing was written",
                )
            })?;
            let new_id = candidate.allocate_entity_id();
            let attributes = candidate.entity_render_attributes(*member);
            let clone = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(new_id.0),
                    type_key: class_name(&child.geometry).to_string(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: child.layer,
                space: SpaceId::Model,
                // The working copy keeps the member's block coordinates: the
                // placement is the identity and `BCLOSE SAVE` writes the
                // geometry (and the unchanged nested placement) straight back.
                geometry: child.geometry.clone(),
                draw_order,
            };
            clone_of.insert(new_id, *member);
            members.push(BlockEditMember {
                original: *member,
                display: candidate.entity_display_state(*member),
            });
            display.push((new_id, attributes));
            clones.push(clone);
        }

        // One transaction for the working copies and their display attributes.
        // An empty block has nothing to copy and starts no transaction.
        let change_set = if clones.is_empty() {
            None
        } else {
            let transaction = next_transaction_id();
            let set = {
                let mut staged = candidate.begin_drawing_transaction("block edit", transaction)?;
                for clone in &clones {
                    staged.insert_entity(clone.clone())?;
                }
                for (id, attributes) in &display {
                    staged.update_entity_display(*id, attributes.clone())?;
                }
                staged.commit()?
            };
            Some(set)
        };

        let changes = match change_set {
            Some(change_set) => {
                let patches: Vec<cad_history::DrawingPatch> = clones
                    .iter()
                    .map(|clone| cad_history::DrawingPatch {
                        id: clone.id,
                        before: None,
                        after: Some(clone.clone()),
                        before_state: None,
                        after_state: Some(candidate.entity_display_state(clone.id)),
                    })
                    .collect();
                self.publish_candidate(
                    document_id,
                    candidate,
                    cad_history::DrawingUndoRecord {
                        transaction: change_set.transaction,
                        label: "block edit".into(),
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
                Some(Arc::new(change_set))
            }
            None => None,
        };

        let count = clones.len();
        session.selection = SelectionSet::from_refs(clones.iter().map(|clone| SelectionRef {
            document: document_id,
            entity: clone.id,
            instance: InstancePath::default(),
            sub_element: None,
        }));
        let object_ids: Vec<ObjectId> = clones.iter().map(|clone| ObjectId(clone.id.0)).collect();
        session.block_edit.begin(BlockEditActive {
            document: document_id,
            block,
            block_name: name.to_string(),
            definition,
            metadata,
            clone_of,
            preexisting,
            next_entity_id,
            members,
        });

        Ok(CommandOutcome {
            objects: object_ids,
            changes,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "bedit.begin".into(),
                message: format!(
                    "BEDIT: opened block {} '{}' with {count} working copy(ies) in model space; \
                     edit them and close with BCLOSE SAVE|DISCARD",
                    block.0, name
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// Resolve a block name: exact matches first, then ASCII-case-insensitive ones.
///
/// A phase with more than one match is refused by name instead of silently
/// picking the importer's last-wins duplicate; an empty database or an unknown
/// name is `bedit.unknown_block`.
fn resolve_block_name(drawing: &DrawingDatabase, name: &str) -> CadResult<BlockId> {
    let mut exact: Vec<BlockId> = Vec::new();
    let mut insensitive: Vec<BlockId> = Vec::new();
    for (id, metadata) in drawing.block_metadata_entries() {
        let registered = metadata.name.trim();
        if registered == name {
            exact.push(id);
        }
        if registered.eq_ignore_ascii_case(name) {
            insensitive.push(id);
        }
    }
    let matches = if exact.is_empty() { insensitive } else { exact };
    match matches.len() {
        0 => Err(invalid(
            "bedit",
            "unknown_block",
            format!(
                "no block named '{name}' exists in this drawing; BEDIT addresses a block \
                 definition by name"
            ),
        )),
        1 => Ok(matches[0]),
        count => Err(invalid(
            "bedit",
            "ambiguous_block",
            format!(
                "block name '{name}' matches {count} block definitions; names are meant to be \
                 unique, so use BCLOSE DISCARD and resolve the duplicate definitions first"
            ),
        )),
    }
}
