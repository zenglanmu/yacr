//! Read-only block-attribute projections for the chrome (`cad_status.blockAttributes`).
//!
//! Two facts are projected and nothing else:
//!
//! * **definition rows** — one row per block definition that owns at least one
//!   `ATTDEF` member (tag, prompt, stored default, `ATTDEF` order and the real
//!   flag bits), with the block's real reference counts so the Block Attribute
//!   Manager can print "found in drawing / current space" without guessing;
//! * **the selected INSERT's value rows** — tag, value and the definition-owned
//!   flags, plus the prompt resolved from the matching definition (a value does
//!   not store its own prompt; ADR-0055 stores it on the `ATTDEF`).
//!
//! The projection never mutates the database, never opens a transaction and
//! never invents a row: a value with no matching definition keeps its stored
//! value and reports `prompt: None`; a block or an `INSERT` that is not there is
//! simply absent. The **definition** is the edit authority (`EATTEDIT` refuses a
//! constant or locked-position definition), so a value row's flags are copied
//! from the matching definition when one exists and only fall back to the stored
//! value flags for a stale row.
//!
//! `multiple lines` is intentionally not projected: [`cad_domain::AttributeFlags`]
//! has no such bit in this build, so reporting one would be an invented mode.

use std::collections::HashMap;

use cad_db::DrawingDatabase;
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeValue, BlockId, DocumentId, SelectionRef,
    SemanticGeometry, SpaceId,
};

/// One `ATTDEF` row of a block definition.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockAttributeDefinitionRow {
    /// The definition tag (stored spelling).
    pub tag: String,
    /// The stored insertion prompt (`""` when the source left it empty).
    pub prompt: String,
    /// The stored default value.
    pub default_value: String,
    /// The definition's ordering key (`BATTMAN`/`BATTORDER` order).
    pub order: u32,
    /// The real flag bits.
    pub flags: AttributeFlags,
}

/// Every attribute definition of one block definition.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockAttributeBlockRow {
    /// The block's stored table name; `None` for a definition without metadata.
    pub name: Option<String>,
    /// The block id as a decimal string (stable identity in the chrome).
    pub block_id: String,
    /// Every real `INSERT` of this block in the drawing (any space, nested ones
    /// included) — the manager's "found in drawing" count.
    pub reference_count: u64,
    /// The subset of [`Self::reference_count`] whose entity lives in the
    /// requested space — the manager's "found in current space" count.
    pub current_space_reference_count: u64,
    /// The definitions in their declared order (stable for equal `order`).
    pub attributes: Vec<BlockAttributeDefinitionRow>,
}

/// One attribute value carried by the selected `INSERT`.
#[derive(Debug, Clone, PartialEq)]
pub struct InsertAttributeValueRow {
    /// The value's tag (stored spelling).
    pub tag: String,
    /// The matching definition's prompt, or `None` when the value has no
    /// current definition row (a stale value).
    pub prompt: Option<String>,
    /// The stored text value.
    pub value: String,
    /// The flags that decide editability: the matching **definition's** flags,
    /// or the value's own flags when no definition matches.
    pub flags: AttributeFlags,
}

/// The one selected top-level `INSERT` and its stored attribute values.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedInsertAttributes {
    /// The entity id as a decimal string.
    pub entity_id: String,
    /// The referenced block's stored name, or `None` for an unnamed block.
    pub block: Option<String>,
    /// The block id as a decimal string.
    pub block_id: String,
    /// The stored values in the order the `INSERT` carries them.
    pub attributes: Vec<InsertAttributeValueRow>,
}

/// Every block definition with at least one attribute definition.
///
/// Rows sort by stored name (unnamed blocks last, by id) so the manager's
/// dropdown order is stable; each block's definitions keep their declared order.
/// `space` only selects which real reference count is reported as the current
/// one; it never filters the block list.
pub fn block_attribute_blocks(
    drawing: &DrawingDatabase,
    space: SpaceId,
) -> Vec<BlockAttributeBlockRow> {
    // One pass over the drawing: the real reference counts per block, plus the
    // subset that lives in the requested space.
    let mut references: HashMap<u128, (u64, u64)> = HashMap::new();
    for entity in drawing.entities() {
        let SemanticGeometry::Insert { block, .. } = &entity.geometry else {
            continue;
        };
        let entry = references.entry(block.0).or_insert((0, 0));
        entry.0 += 1;
        if entity.space == space {
            entry.1 += 1;
        }
    }
    let mut blocks: Vec<BlockAttributeBlockRow> = drawing
        .blocks()
        .filter_map(|block| {
            let mut rows: Vec<(u32, BlockAttributeDefinitionRow)> = Vec::new();
            for member in &block.entities {
                let Some(entity) = drawing.entity(*member) else {
                    continue;
                };
                let SemanticGeometry::AttributeDefinition(definition) = &entity.geometry else {
                    continue;
                };
                rows.push((
                    definition.order,
                    BlockAttributeDefinitionRow {
                        tag: definition.tag.clone(),
                        prompt: definition.prompt.clone(),
                        default_value: definition.default_value.clone(),
                        order: definition.order,
                        flags: definition.flags,
                    },
                ));
            }
            if rows.is_empty() {
                return None;
            }
            // Equal orders keep the block's member order: a stable sort by the
            // declared key, exactly like `default_attribute_values`.
            rows.sort_by_key(|(order, _)| *order);
            let (reference_count, current_space_reference_count) =
                references.get(&block.id.0).copied().unwrap_or((0, 0));
            Some(BlockAttributeBlockRow {
                name: drawing.block_name(block.id).map(str::to_string),
                block_id: block.id.0.to_string(),
                reference_count,
                current_space_reference_count,
                attributes: rows.into_iter().map(|(_, row)| row).collect(),
            })
        })
        .collect();
    blocks.sort_by(|a, b| match (&a.name, &b.name) {
        (Some(left), Some(right)) => left
            .to_ascii_lowercase()
            .cmp(&right.to_ascii_lowercase())
            .then_with(|| left.cmp(right)),
        (Some(_), None) => core::cmp::Ordering::Less,
        (None, Some(_)) => core::cmp::Ordering::Greater,
        (None, None) => a.block_id.cmp(&b.block_id),
    });
    blocks
}

/// The one selected top-level `INSERT` and its attribute rows, or `None`.
///
/// Requirements (never relaxed): exactly one selection reference, it belongs to
/// `document`, it is a direct top-level entity (no instance path, no
/// sub-element), and that entity is a real `SemanticGeometry::Insert`. Anything
/// else — no selection, two references, a block-instance member, a non-`INSERT`
/// entity — projects `None` instead of guessing which reference was meant.
pub fn selected_insert_attributes(
    drawing: &DrawingDatabase,
    document: DocumentId,
    selection: &[SelectionRef],
) -> Option<SelectedInsertAttributes> {
    if selection.len() != 1 {
        return None;
    }
    let reference = &selection[0];
    if reference.document != document
        || !reference.instance.0.is_empty()
        || reference.sub_element.is_some()
    {
        return None;
    }
    let entity = drawing.entity(reference.entity)?;
    let SemanticGeometry::Insert {
        block, attributes, ..
    } = &entity.geometry
    else {
        return None;
    };
    let definitions = definitions_of(drawing, *block);
    let rows = attributes
        .iter()
        .map(|value| value_row(value, &definitions))
        .collect();
    Some(SelectedInsertAttributes {
        entity_id: entity.id.0.to_string(),
        block: drawing.block_name(*block).map(str::to_string),
        block_id: block.0.to_string(),
        attributes: rows,
    })
}

/// The block's attribute definitions in declared order.
///
/// Cloned on purpose: a projection row owns its data and the caller never holds
/// the database borrow beyond the snapshot.
fn definitions_of(drawing: &DrawingDatabase, block: BlockId) -> Vec<AttributeDefinition> {
    let Some(definition) = drawing.blocks().find(|row| row.id == block) else {
        return Vec::new();
    };
    let mut rows: Vec<(u32, AttributeDefinition)> = definition
        .entities
        .iter()
        .filter_map(|member| {
            let entity = drawing.entity(*member)?;
            let SemanticGeometry::AttributeDefinition(attribute) = &entity.geometry else {
                return None;
            };
            Some((attribute.order, attribute.as_ref().clone()))
        })
        .collect();
    rows.sort_by_key(|(order, _)| *order);
    rows.into_iter().map(|(_, definition)| definition).collect()
}

fn value_row(
    value: &AttributeValue,
    definitions: &[AttributeDefinition],
) -> InsertAttributeValueRow {
    let matching = definitions
        .iter()
        .find(|definition| tags_equal(&definition.tag, &value.tag));
    InsertAttributeValueRow {
        tag: value.tag.clone(),
        prompt: matching.map(|definition| definition.prompt.clone()),
        value: value.value.clone(),
        flags: matching.map_or(value.flags, |definition| definition.flags),
    }
}

/// The attribute-tag comparison the host's edit path uses (ASCII
/// case-insensitive).
fn tags_equal(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}
