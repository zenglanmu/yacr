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
//! `multiple lines` is the real minor-74 `AttributeFlags::multiple_lines` bit;
//! the row projects it as-is (no value is invented).

use std::collections::HashMap;

use cad_db::{DrawingDatabase, DynamicBlockParameter};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeValue, BlockId, DocumentId, EntityColor,
    EntityLineType, EntityLineWeight, SelectionRef, SemanticGeometry, SpaceId, TextAlignH,
    TextAlignV,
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
    /// The stored text placement and style, projected for the Enhanced
    /// Attribute Editor's Text Options tab (angles in degrees).
    pub text: InsertAttributeTextRow,
    /// The value's stored layer and appearance tokens.
    pub properties: InsertAttributePropertiesRow,
}

/// The text-option fields of one stored value (`EATTEDIT` Text Options).
#[derive(Debug, Clone, PartialEq)]
pub struct InsertAttributeTextRow {
    /// Glyph height in drawing units.
    pub height: f64,
    /// Rotation in degrees (the domain stores radians).
    pub rotation: f64,
    /// Resolved text-style name, or `None` when the style row is absent.
    pub style: Option<String>,
    /// Horizontal width scale.
    pub width_factor: f64,
    pub h_align: TextAlignH,
    pub v_align: TextAlignV,
    /// Linear wrap boundary, or `None` when unwrapped.
    pub wrap_width: Option<f64>,
    /// Oblique angle in degrees (the domain stores radians).
    pub oblique: f64,
    /// Whole-run X mirror (`Backwards`, DXF group 71 bit 2).
    pub backwards: bool,
    /// Whole-run Y mirror (`Upside down`, DXF group 71 bit 4).
    pub upside_down: bool,
}

/// The layer/appearance fields of one stored value (`EATTEDIT` Properties).
#[derive(Debug, Clone, PartialEq)]
pub struct InsertAttributePropertiesRow {
    /// Resolved layer name, or `None` when the layer row is absent.
    pub layer: Option<String>,
    /// Canonical colour token (`ByLayer`, `ByBlock`, `#RRGGBB`).
    pub color: String,
    /// Canonical linetype token (`ByLayer`, `ByBlock`, or a table name).
    pub linetype: String,
    /// Canonical lineweight token (`ByLayer`, `ByBlock`, `Default`, or mm).
    pub lineweight: String,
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
    /// The reference's read-only dynamic-block parameter values, in source
    /// order; empty for an ordinary block reference (or one whose source
    /// exposed no scalar dynamic property state).
    pub dynamic_parameters: Vec<DynamicBlockParameter>,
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
        .map(|value| value_row(drawing, value, &definitions))
        .collect();
    Some(SelectedInsertAttributes {
        entity_id: entity.id.0.to_string(),
        block: drawing.block_name(*block).map(str::to_string),
        block_id: block.0.to_string(),
        attributes: rows,
        dynamic_parameters: drawing
            .entity_dynamic_parameters(entity.id)
            .map(<[DynamicBlockParameter]>::to_vec)
            .unwrap_or_default(),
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
    drawing: &DrawingDatabase,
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
        text: InsertAttributeTextRow {
            height: value.text.height,
            rotation: value.text.rotation.to_degrees(),
            style: drawing
                .style(value.text.style)
                .map(|style| style.name.clone()),
            width_factor: value.text.width_factor,
            h_align: value.text.h_align,
            v_align: value.text.v_align,
            wrap_width: value.text.wrap_width,
            oblique: value.text.oblique.to_degrees(),
            backwards: value.text.backwards,
            upside_down: value.text.upside_down,
        },
        properties: InsertAttributePropertiesRow {
            layer: drawing.layer(value.layer).map(|layer| layer.name.clone()),
            color: attribute_color_token(value.appearance.color),
            linetype: attribute_linetype_token(&value.appearance.linetype),
            lineweight: attribute_lineweight_token(value.appearance.lineweight),
        },
    }
}

/// Canonical colour token matching the property grammar.
fn attribute_color_token(color: EntityColor) -> String {
    match color {
        EntityColor::ByLayer => "ByLayer".to_string(),
        EntityColor::ByBlock => "ByBlock".to_string(),
        EntityColor::Explicit([r, g, b]) => format!("#{r:02x}{g:02x}{b:02x}"),
    }
}

/// Canonical linetype token matching the property grammar.
fn attribute_linetype_token(linetype: &EntityLineType) -> String {
    match linetype {
        EntityLineType::ByLayer => "ByLayer".to_string(),
        EntityLineType::ByBlock => "ByBlock".to_string(),
        EntityLineType::Explicit { name, .. } => name.clone(),
    }
}

/// Canonical lineweight token matching the property grammar.
fn attribute_lineweight_token(lineweight: EntityLineWeight) -> String {
    match lineweight {
        EntityLineWeight::ByLayer => "ByLayer".to_string(),
        EntityLineWeight::ByBlock => "ByBlock".to_string(),
        EntityLineWeight::Default => "Default".to_string(),
        EntityLineWeight::Explicit(millimetres) => format!("{millimetres:.2}"),
    }
}

/// The attribute-tag comparison the host's edit path uses (ASCII
/// case-insensitive).
fn tags_equal(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}
