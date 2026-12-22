//! Runtime replacement plan for `-XREF RELOAD` / `-XREF PATH`.
//!
//! Reload and Change Path both replace the materialized content of one directly
//! attached external reference by re-reading its source file. This module
//! computes, **before anything mutates**, exactly which rows of the existing
//! reference are replaced:
//!
//! * every member entity of the xref block and of its namespaced
//!   `<name>$0$...` blocks,
//! * every namespaced block definition the splice created (the xref block
//!   itself is kept and receives the new member list),
//! * every xref-dependent `<name>|...` layer that no surviving entity or layout
//!   viewport uses (shared rows are kept, never deleted),
//! * every nested external-reference row owned by the replaced blocks (the
//!   target row is kept and updated).
//!
//! The directly referencing top-level `INSERT` instances are **kept**: reload
//! must not move or drop the user's placement. A refusal leaves the drawing
//! untouched. The persisted xref row shape is unchanged.

use std::collections::BTreeSet;

use cad_domain::{BlockId, EntityId, LayerId, SemanticGeometry, SpaceId};

use crate::drawing::{BlockRow, LayerRow};
use crate::entity::DbEntity;
use crate::tables::LayerAttributes;
use crate::DrawingDatabase;

use crate::ExternalReference;

/// The removal half of one runtime xref replacement.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefReplacePlan {
    /// The target reference row before the replacement.
    pub reference: ExternalReference,
    /// Provenance block of the target reference (kept; only its members change).
    pub block_id: BlockId,
    /// The provenance block row before the replacement (for history patches).
    pub block_row: BlockRow,
    /// Namespaced `<name>$0$...` block rows owned by this reference (deleted or
    /// reused by the merge).
    pub owned_block_rows: Vec<(BlockId, BlockRow)>,
    /// Member entities to delete (the target block's old members and every
    /// owned namespaced block's members).
    pub member_entity_rows: Vec<(EntityId, DbEntity)>,
    /// Unshared, unlocked xref-dependent layer rows the replacement may
    /// delete. The connector merge reuses a row here instead when the reloaded
    /// source still defines a layer with the same namespaced name (keeping its
    /// id and, with `VISRETAIN`, its host overrides).
    pub layer_rows: Vec<(LayerId, LayerRow)>,
    /// Nested external-reference rows owned by the replaced blocks.
    pub nested_xref_rows: Vec<(String, ExternalReference)>,
    /// Top-level INSERT instances of the target block (kept; never rewritten).
    pub instance_entities: Vec<EntityId>,
}

impl DrawingDatabase {
    /// Plan the removal half of `-XREF RELOAD` (`operation = "reload"`) or
    /// `-XREF PATH` (`operation = "path"`) without mutating the database.
    ///
    /// All refusals are stable `xref.<operation>_*` codes:
    ///
    /// | code | meaning |
    /// | --- | --- |
    /// | `xref.<op>_name_empty` | empty name |
    /// | `xref.<op>_unknown` | no reference with that name |
    /// | `xref.<op>_ambiguous` | several case-insensitive matches |
    /// | `xref.<op>_nested` | `depth > 0`, or the reference is inserted inside a block definition / an owned block escapes the target block |
    /// | `xref.<op>_block_missing` | the row has no materialized provenance block |
    /// | `xref.<op>_in_use` | another reference or surviving entity owns/references an owned block |
    /// | `xref.<op>_locked` | replacement would touch content on a locked layer |
    pub fn plan_xref_replace(
        &self,
        name: &str,
        operation: &str,
    ) -> cad_domain::CadResult<XrefReplacePlan> {
        use cad_domain::CadError;
        let reference = self.resolve_xref_named(name, operation)?;
        if reference.depth > 0 {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_nested: external reference '{}' is nested (depth {}); only a \
                 directly attached reference can be reloaded or have its path changed here",
                reference.name, reference.depth
            )));
        }
        let Some(block_id) = reference.block else {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_block_missing: external reference '{}' has no materialized \
                 provenance block to merge into",
                reference.name
            )));
        };
        let Some(definition) = self.blocks.get(&block_id).cloned() else {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_block_missing: external reference '{}' names missing block {}",
                reference.name, block_id.0
            )));
        };
        let block_row = BlockRow {
            definition,
            metadata: self.block_metadata(block_id).cloned(),
        };
        let block_name = self
            .block_metadata(block_id)
            .map(|metadata| metadata.name.clone())
            .unwrap_or_else(|| reference.name.clone());
        let prefixes: Vec<String> = {
            let mut prefixes = vec![block_name];
            if !prefixes.contains(&reference.name) {
                prefixes.push(reference.name.clone());
            }
            prefixes
        };
        // Every block this reference owns: the provenance block itself plus
        // every namespaced definition the splice created.
        let mut owned_blocks: BTreeSet<BlockId> = BTreeSet::new();
        owned_blocks.insert(block_id);
        for (id, metadata) in self.block_metadata_entries() {
            if id == block_id {
                continue;
            }
            if prefixes
                .iter()
                .any(|prefix| metadata.name.starts_with(&format!("{prefix}$0$")))
            {
                owned_blocks.insert(id);
            }
        }
        let owned_other: Vec<BlockId> = owned_blocks
            .iter()
            .copied()
            .filter(|id| *id != block_id)
            .collect();
        // A second reference claiming an owned block would make the replacement
        // ambiguous: refuse instead of guessing which row owns the content.
        let mut nested_xref_rows: Vec<(String, ExternalReference)> = Vec::new();
        for other in self.external_references.values() {
            if other.name == reference.name {
                continue;
            }
            let Some(other_block) = other.block else {
                continue;
            };
            if !owned_blocks.contains(&other_block) {
                continue;
            }
            if other.depth == 0 {
                return Err(CadError::InvalidInput(format!(
                    "xref.{operation}_in_use: external reference '{}' also owns block {} of \
                     '{}'; two direct references share one block",
                    other.name, other_block.0, reference.name
                )));
            }
            nested_xref_rows.push((other.name.clone(), other.clone()));
        }
        // Every member entity of an owned block is replaced. Top-level INSERT
        // instances of the target block stay in place; any other placement of
        // an owned block is a nested/escaping reference.
        let mut delete_entities: BTreeSet<EntityId> = BTreeSet::new();
        let mut instance_entities: Vec<EntityId> = Vec::new();
        for entity in self.entities.values() {
            let in_owned_block = matches!(
                &entity.space,
                SpaceId::Block(owner) if owned_blocks.contains(owner)
            );
            if in_owned_block {
                delete_entities.insert(entity.id);
                continue;
            }
            let SemanticGeometry::Insert { block, .. } = &entity.geometry else {
                continue;
            };
            if !owned_blocks.contains(block) {
                continue;
            }
            match &entity.space {
                SpaceId::Block(_) => {
                    return Err(CadError::InvalidInput(format!(
                        "xref.{operation}_nested: external reference '{}' is inserted inside \
                         block definition space by entity {}; only a directly attached reference \
                         can be replaced here",
                        reference.name, entity.id.0
                    )));
                }
                _ => {
                    if *block == block_id {
                        instance_entities.push(entity.id);
                    } else {
                        return Err(CadError::InvalidInput(format!(
                            "xref.{operation}_in_use: entity {} references owned block {} of '{}' \
                             outside the target reference block",
                            entity.id.0, block.0, reference.name
                        )));
                    }
                }
            }
        }
        // The saved member list is authoritative too; include anything the
        // space scan missed (defensive union, never an invented delete).
        for id in &owned_blocks {
            if let Some(definition) = self.blocks.get(id) {
                for member in &definition.entities {
                    if self.entities.contains_key(member) {
                        delete_entities.insert(*member);
                    }
                }
            }
        }
        // A surviving entity that still references an owned block would dangle
        // once the block rows are replaced: refuse before touching anything.
        for entity in self.entities.values() {
            if delete_entities.contains(&entity.id) {
                continue;
            }
            if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
                if owned_blocks.contains(block) {
                    // The directly attached placement INSERT of the target
                    // block is kept: the target block id stays and only its
                    // member list is replaced, so this reference never dangles.
                    if *block == block_id && instance_entities.contains(&entity.id) {
                        continue;
                    }
                    return Err(CadError::InvalidInput(format!(
                        "xref.{operation}_in_use: entity {} still references block {} owned by \
                         '{}'",
                        entity.id.0, block.0, reference.name
                    )));
                }
            }
        }
        // Locked layers refuse the whole replacement (zero writes): deleted
        // members, the kept placement instances and any xref-dependent layer in
        // this reference's namespace.
        let mut locked_check: BTreeSet<EntityId> = delete_entities.clone();
        locked_check.extend(instance_entities.iter().copied());
        for id in &locked_check {
            let Some(entity) = self.entities.get(id) else {
                continue;
            };
            if !self.layer_locked(entity.layer) {
                continue;
            }
            let layer_name = self
                .layers
                .get(&entity.layer)
                .map(|layer| layer.name.as_str())
                .unwrap_or("<unknown>");
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_locked: replacing '{}' would touch entity {} on locked layer \
                 '{layer_name}'; unlock the layer first",
                reference.name, entity.id.0
            )));
        }
        let mut layer_rows: Vec<(LayerId, LayerRow)> = Vec::new();
        for layer in self.layers.values() {
            let attributes: LayerAttributes = self.layer_attributes(layer.id);
            if !attributes.xref_dependent {
                continue;
            }
            if !prefixes
                .iter()
                .any(|prefix| layer.name.starts_with(&format!("{prefix}|")))
            {
                continue;
            }
            if attributes.locked {
                return Err(CadError::InvalidInput(format!(
                    "xref.{operation}_locked: replacing '{}' would rewrite the locked \
                     xref-dependent layer '{}'; unlock the layer first",
                    reference.name, layer.name
                )));
            }
            let used_by_survivor = self
                .entities
                .values()
                .any(|entity| !delete_entities.contains(&entity.id) && entity.layer == layer.id);
            if used_by_survivor {
                continue;
            }
            let used_by_viewport = self.layouts.values().any(|layout| {
                layout
                    .viewports
                    .iter()
                    .any(|viewport| viewport.layer_overrides.contains_key(&layer.id))
            });
            if used_by_viewport {
                continue;
            }
            layer_rows.push((
                layer.id,
                LayerRow {
                    layer: layer.clone(),
                    attributes,
                },
            ));
        }
        let mut owned_block_rows: Vec<(BlockId, BlockRow)> = Vec::new();
        for id in owned_other {
            if let Some(definition) = self.blocks.get(&id).cloned() {
                owned_block_rows.push((
                    id,
                    BlockRow {
                        definition,
                        metadata: self.block_metadata(id).cloned(),
                    },
                ));
            }
        }
        let mut member_entity_rows: Vec<(EntityId, DbEntity)> = delete_entities
            .iter()
            .filter_map(|id| self.entities.get(id).cloned().map(|entity| (*id, entity)))
            .collect();
        member_entity_rows.sort_by_key(|(id, _)| id.0);
        nested_xref_rows.sort_by(|left, right| left.0.cmp(&right.0));
        instance_entities.sort_by_key(|id| id.0);
        instance_entities.dedup();
        Ok(XrefReplacePlan {
            reference,
            block_id,
            block_row,
            owned_block_rows,
            member_entity_rows,
            layer_rows,
            nested_xref_rows,
            instance_entities,
        })
    }
}
