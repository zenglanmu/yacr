//! `ADCINSERT <path> <kind> <name>`: copy one source block and its dependencies
//! into the current drawing.
//!
//! The typed line is parsed in `cad-ui-core`, which carries the host file source
//! in the payload (the session never touches the filesystem). This handler:
//!
//! 1. validates the typed shape and refuses a non-`BLOCK` kind
//!    (`adcinsert.kind_unsupported`), a name that already exists in the current
//!    drawing (`adcinsert.block_exists`), a carrier without a file source
//!    (`adcinsert.no-file-access`) and unreadable/oversized source bytes with
//!    stable `adcinsert.*` codes — all before touching the drawing;
//! 2. reads the source bytes through the payload's [`DesignCenterFileSource`] and
//!    asks the connector for the neutral block bundle (block definitions, nested
//!    blocks, layers, linetypes, text styles and dimension styles);
//! 3. builds a candidate copy of the current database: same-name local table rows
//!    are reused (reported as `adcinsert.dependency_reused`), missing rows are
//!    created, every copied block gets a fresh id, every member entity gets a
//!    fresh entity id and every layer/style/block reference is remapped;
//! 4. commits the whole candidate in **one combined write** (one revision, one
//!    `ChangeSet` whose scope covers the new blocks/tables/entities, one undo
//!    step) and only then replaces the open document.
//!
//! Refusals after the first mutation attempt still write nothing: all candidate
//! work happens on a clone that is dropped on error. `Redefine` and non-`BLOCK`
//! kinds stay unsupported.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use crate::command_payload::DesignCenterInsertCommand;
use cad_db::{
    BlockDefinition, BlockMetadata, BlockPatch, BlockRow, DbEntity, DbObject, DimStyle,
    EntityDisplayState, LayerPatch, LayerRow, LineType, LinetypePatch, Style, StyleAttributes,
    StyleAttributesPatch, StylePatch, StyleTableChanges,
};
use cad_domain::{
    BlockId, DimStyleId, DimensionGeometry, EntityId, LayerId, LinetypeId, ObjectId,
    SemanticGeometry, SpaceId, StyleId,
};
use cad_history::{DrawingPatch, DrawingUndoRecord};

impl Application {
    /// `ADCINSERT <path> <kind> <name>`: copy one ordinary block definition and
    /// its dependencies into the current drawing in one transaction.
    pub(crate) fn design_center_insert(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::DesignCenterInsert(payload) = &command.payload else {
            return Err(CadError::InvalidInput(
                "adcinsert.payload: ADCINSERT needs a DesignCenterInsert payload".into(),
            ));
        };
        let path = payload.path.trim();
        if path.is_empty() {
            return Err(CadError::InvalidInput(
                "adcinsert.invalid_path: ADCINSERT needs a non-empty source drawing path".into(),
            ));
        }
        if path.chars().any(char::is_control) {
            return Err(CadError::InvalidInput(
                "adcinsert.invalid_path: the source drawing path contains a control character"
                    .into(),
            ));
        }
        if path.contains("://") {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.unsupported_path: `{path}` is a URL; only local drawing files are \
                 supported"
            )));
        }
        if path.starts_with("\\\\") || path.starts_with("//") {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.unsupported_path: `{path}` is a network path; UNC paths are not supported"
            )));
        }
        let is_drawing_name = {
            let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
            let lower = name.to_ascii_lowercase();
            lower.ends_with(".dxf") || lower.ends_with(".dwg")
        };
        if !is_drawing_name {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.unsupported_format: `{path}` is not a .dxf or .dwg drawing path"
            )));
        }
        let kind = payload.kind.trim();
        if !kind.eq_ignore_ascii_case("BLOCK") {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.kind_unsupported: ADCINSERT copies BLOCK definitions only; `{}` is \
                 not supported",
                kind
            )));
        }
        let name = payload.name.trim();
        if name.is_empty() {
            return Err(CadError::InvalidInput(
                "adcinsert.invalid_name: ADCINSERT needs a non-empty block name".into(),
            ));
        }
        if name.contains(['\r', '\n']) {
            return Err(CadError::InvalidInput(
                "adcinsert.invalid_name: the block name must be a single line".into(),
            ));
        }
        let characters = name.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.invalid_name: ADCINSERT allows at most {MAX_TOOL_TEXT_CHARS} \
                 characters in the block name, got {characters}"
            )));
        }
        let drawing = document_drawing(self, command)?.as_ref().clone();
        if let Some(existing) = drawing.block_by_name(name) {
            let existing_name = drawing
                .block_metadata(existing.id)
                .map(|metadata| metadata.name.clone())
                .unwrap_or_else(|| name.to_string());
            return Err(CadError::InvalidInput(format!(
                "adcinsert.block_exists: this drawing already has a block named '{existing_name}' \
                 (id {}); redefine is not supported in this build",
                existing.id.0
            )));
        }
        let Some(source) = payload.source.as_ref() else {
            return Err(CadError::InvalidInput(
                "adcinsert.no-file-access: this host has no user-named drawing file source; the \
                 source file cannot be read"
                    .into(),
            ));
        };
        let bytes = match source.read(Path::new(path), DESIGN_CENTER_INSERT_MAX_BYTES) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                return Err(CadError::InvalidInput(
                    "adcinsert.no-file-access: this host has no filesystem for a user-named \
                     drawing file; the source file cannot be read"
                        .into(),
                ))
            }
            Err(DesignCenterFileError::Missing(reason)) => {
                return Err(CadError::InvalidInput(format!(
                    "adcinsert.path_missing: {path}: {reason}"
                )))
            }
            Err(DesignCenterFileError::Unreadable(reason)) => {
                return Err(CadError::InvalidInput(format!(
                    "adcinsert.unreadable: {path}: {reason}"
                )))
            }
            Err(DesignCenterFileError::TooLarge { size, limit }) => {
                return Err(CadError::InvalidInput(format!(
                    "adcinsert.too_large: {path} is {size} bytes; the limit is {limit} bytes"
                )))
            }
        };
        if bytes.len() as u64 > DESIGN_CENTER_INSERT_MAX_BYTES {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.too_large: {path} is {} bytes; the limit is \
                 {DESIGN_CENTER_INSERT_MAX_BYTES} bytes",
                bytes.len()
            )));
        }
        let bundle = cad_connector_acadrust::design_center_insert::extract_design_center_block(
            path, &bytes, name,
        )
        .map_err(CadError::InvalidInput)?;
        self.merge_design_center_bundle(command, &drawing, &bundle, path)
    }

    fn merge_design_center_bundle(
        &mut self,
        command: &Command,
        drawing: &DrawingDatabase,
        bundle: &cad_connector_acadrust::design_center_insert::DesignCenterBlockBundle,
        source_path: &str,
    ) -> CadResult<CommandOutcome> {
        let mut candidate = drawing.clone();
        let mut diagnostics: Vec<Diagnostic> = Vec::new();

        // Every copied block name must be free in the current drawing; a nested
        // block conflict is refused exactly like the top-level one.
        for block in &bundle.blocks {
            if let Some(existing) = candidate.block_by_name(&block.name) {
                return Err(CadError::InvalidInput(format!(
                    "adcinsert.block_exists: this drawing already has a block named '{}' (id \
                     {}); redefine is not supported in this build",
                    block.name, existing.id.0
                )));
            }
        }

        // ---- Layers -----------------------------------------------------
        let mut layer_map: HashMap<LayerId, LayerId> = HashMap::new();
        let mut layers_by_name: HashMap<String, LayerId> = candidate
            .layers()
            .map(|layer| (layer.name.trim().to_lowercase(), layer.id))
            .collect();
        let mut next_layer = candidate.next_layer_id().0;
        let mut layer_changes: Vec<(LayerId, Option<LayerRow>)> = Vec::new();
        let mut layer_patches: Vec<LayerPatch> = Vec::new();
        for row in &bundle.dependencies.layers {
            let source_id = row.layer.id;
            let key = row.layer.name.trim().to_lowercase();
            if let Some(existing) = layers_by_name.get(&key).copied() {
                layer_map.insert(source_id, existing);
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "adcinsert.dependency_reused".into(),
                    message: format!(
                        "ADCINSERT: layer '{}' already exists in the current drawing and was reused",
                        row.layer.name
                    ),
                });
            } else {
                let id = LayerId(next_layer);
                next_layer = next_layer.saturating_add(1);
                let mut new_row = row.clone();
                new_row.layer.id = id;
                new_row.layer.visible = !(new_row.attributes.off || new_row.attributes.frozen);
                layer_map.insert(source_id, id);
                layers_by_name.insert(key, id);
                layer_changes.push((id, Some(new_row.clone())));
                layer_patches.push(LayerPatch {
                    id,
                    before: None,
                    after: Some(new_row),
                });
            }
        }

        // ---- Linetypes --------------------------------------------------
        let mut linetypes_by_name: HashMap<String, LinetypeId> = candidate
            .linetypes()
            .map(|linetype| (linetype.name.trim().to_lowercase(), linetype.id))
            .collect();
        let mut linetype_changes: Vec<(LinetypeId, Option<LineType>)> = Vec::new();
        let mut linetype_patches: Vec<LinetypePatch> = Vec::new();
        for row in &bundle.dependencies.linetypes {
            let key = row.name.trim().to_lowercase();
            if let std::collections::hash_map::Entry::Vacant(entry) = linetypes_by_name.entry(key) {
                let id = candidate.allocate_linetype_id();
                let mut new_row = row.clone();
                new_row.id = id;
                entry.insert(id);
                linetype_changes.push((id, Some(new_row.clone())));
                linetype_patches.push(LinetypePatch {
                    id,
                    before: None,
                    after: Some(new_row),
                });
            } else {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "adcinsert.dependency_reused".into(),
                    message: format!(
                        "ADCINSERT: linetype '{}' already exists in the current drawing and was \
                         reused",
                        row.name
                    ),
                });
            }
        }

        // ---- Text styles ------------------------------------------------
        let mut style_map: HashMap<StyleId, StyleId> = HashMap::new();
        let mut next_style = candidate.next_style_id().0;
        let mut style_changes: Vec<(StyleId, Option<Style>)> = Vec::new();
        let mut style_attribute_changes: Vec<(StyleId, Option<StyleAttributes>)> = Vec::new();
        let mut style_patches: Vec<StylePatch> = Vec::new();
        for copy in &bundle.dependencies.text_styles {
            let source_id = copy.style.id;
            if let Some(existing) = candidate.style_by_name(&copy.style.name) {
                style_map.insert(source_id, existing.id);
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "adcinsert.dependency_reused".into(),
                    message: format!(
                        "ADCINSERT: text style '{}' already exists in the current drawing and was \
                         reused",
                        copy.style.name
                    ),
                });
            } else {
                let id = StyleId(next_style);
                next_style = next_style.saturating_add(1);
                let mut new_style = copy.style.clone();
                new_style.id = id;
                let attributes = copy.attributes.clone();
                style_map.insert(source_id, id);
                style_changes.push((id, Some(new_style.clone())));
                if let Some(attributes) = &attributes {
                    style_attribute_changes.push((id, Some(attributes.clone())));
                }
                style_patches.push(StylePatch {
                    id,
                    before: None,
                    after: Some(new_style),
                    attributes: StyleAttributesPatch {
                        before: None,
                        after: attributes,
                    },
                });
            }
        }

        // ---- Dimension styles -------------------------------------------
        let mut next_dim_style = candidate.next_dim_style_id().0;
        let mut dim_style_changes: Vec<(DimStyleId, Option<DimStyle>)> = Vec::new();
        let mut dim_style_patches: Vec<cad_db::DimStylePatch> = Vec::new();
        for row in &bundle.dependencies.dim_styles {
            if let Some(_existing) = candidate.dim_style_by_name(&row.name) {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "adcinsert.dependency_reused".into(),
                    message: format!(
                        "ADCINSERT: dimension style '{}' already exists in the current drawing and \
                         was reused",
                        row.name
                    ),
                });
            } else {
                let id = DimStyleId(next_dim_style);
                next_dim_style = next_dim_style.saturating_add(1);
                let mut new_row = row.clone();
                new_row.id = id;
                dim_style_changes.push((id, Some(new_row.clone())));
                dim_style_patches.push(cad_db::DimStylePatch {
                    id,
                    before: None,
                    after: Some(new_row),
                });
            }
        }

        // ---- Blocks and member entities ---------------------------------
        let mut block_map: HashMap<BlockId, BlockId> = HashMap::new();
        for block in &bundle.blocks {
            let target = candidate.allocate_block_id();
            block_map.insert(block.source_id, target);
        }
        let mut block_changes: Vec<(BlockId, Option<BlockRow>)> = Vec::new();
        let mut block_patches: Vec<BlockPatch> = Vec::new();
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut entity_patches: Vec<DrawingPatch> = Vec::new();
        let mut display_changes: Vec<(EntityId, Option<EntityDisplayState>)> = Vec::new();
        let mut objects: Vec<ObjectId> = Vec::new();
        let mut copied_entity_count = 0usize;

        for block in &bundle.blocks {
            let target_block = *block_map.get(&block.source_id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "adcinsert.internal: block {:?} has no target id",
                    block.source_id
                ))
            })?;
            let source_states: BTreeMap<EntityId, EntityDisplayState> =
                block.display_states.iter().cloned().collect();
            let mut ordered: Vec<(&DbEntity, EntityId)> = Vec::with_capacity(block.members.len());
            for member in &block.members {
                ordered.push((member, candidate.allocate_entity_id()));
            }
            ordered.sort_by_key(|(member, target)| (member.draw_order, target.0));
            let mut target_members = Vec::with_capacity(ordered.len());
            for (member, target_id) in ordered {
                let layer = *layer_map.get(&member.layer).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "adcinsert.dependency_missing: layer {} referenced by block '{}' was not \
                         copied",
                        member.layer.0, block.name
                    ))
                })?;
                let geometry =
                    remap_copied_geometry(&member.geometry, &block_map, &style_map, &layer_map)?;
                let new_entity = DbEntity {
                    object: DbObject {
                        id: ObjectId(target_id.0),
                        type_key: member.object.type_key.clone(),
                        revision: member.object.revision,
                        source_handle: member.object.source_handle.clone(),
                    },
                    id: target_id,
                    layer,
                    space: SpaceId::Block(target_block),
                    geometry,
                    draw_order: member.draw_order,
                };
                let state = source_states
                    .get(&member.id)
                    .map(|state| EntityDisplayState {
                        attributes: state.attributes.clone(),
                        visibility: Default::default(),
                    })
                    .unwrap_or_default();
                entity_changes.push((target_id, Some(new_entity.clone())));
                display_changes.push((target_id, Some(state.clone())));
                entity_patches.push(DrawingPatch {
                    id: target_id,
                    before: None,
                    after: Some(new_entity),
                    before_state: None,
                    after_state: Some(state),
                });
                target_members.push(target_id);
                objects.push(ObjectId(target_id.0));
                copied_entity_count += 1;
            }
            let row = BlockRow {
                definition: BlockDefinition {
                    id: target_block,
                    entities: target_members,
                    dynamic_visibility: None,
                },
                metadata: Some(BlockMetadata {
                    name: block.name.clone(),
                    base_point: block.base_point,
                }),
            };
            block_changes.push((target_block, Some(row.clone())));
            block_patches.push(BlockPatch {
                id: target_block,
                before: None,
                after: Some(row),
            });
        }

        // ---- One combined write (one revision / ChangeSet / undo) --------
        let label = "ADCINSERT";
        let transaction = next_transaction_id();
        let style_table = StyleTableChanges {
            styles: &style_changes,
            style_attributes: &style_attribute_changes,
            dim_styles: &dim_style_changes,
            mleader_styles: &[],
        };
        let change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
                label,
                transaction,
                &block_changes,
                entity_changes,
                &display_changes,
                &layer_changes,
                &[],
                style_table,
                &linetype_changes,
            )?;
        let record = DrawingUndoRecord {
            transaction,
            label: label.to_string(),
            patches: entity_patches,
            block_patches,
            layer_patches,
            layout_patches: Vec::new(),
            style_patches,
            dim_style_patches,
            mleader_style_patches: Vec::new(),
            merge_key: None,
        };
        self.history
            .entry(command.document)
            .or_default()
            .record_drawing_with_linetypes(record, linetype_patches)?;
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);

        diagnostics.push(Diagnostic {
            object: None,
            code: "adcinsert.summary".into(),
            message: format!(
                "ADCINSERT: copied block '{}' from '{source_path}': {} block(s), {copied_entity_count} \
                 member entity row(s), {} layer(s), {} linetype(s), {} text style(s), {} dimension \
                 style(s) in one transaction (one revision and one ChangeSet); undo removes all \
                 copied rows in one step",
                bundle.top_block,
                bundle.blocks.len(),
                layer_changes.len(),
                linetype_changes.len(),
                style_changes.len(),
                dim_style_changes.len(),
            ),
        });
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}

fn missing_style(style: StyleId, what: &str) -> CadError {
    CadError::InvalidInput(format!(
        "adcinsert.dependency_missing: {what} references text style {} which was not copied",
        style.0
    ))
}

/// Rewrite every copied identity inside one member entity's geometry: nested
/// block ids, text-style ids, attribute-value layer ids and dimension style
/// snapshots. Geometry kinds that embed ids this build cannot rewrite were
/// already refused by the extractor.
fn remap_copied_geometry(
    geometry: &SemanticGeometry,
    block_map: &HashMap<BlockId, BlockId>,
    style_map: &HashMap<StyleId, StyleId>,
    layer_map: &HashMap<LayerId, LayerId>,
) -> CadResult<SemanticGeometry> {
    match geometry {
        SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        } => {
            let target_block = block_map.get(block).copied().ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "adcinsert.block_unsupported: nested block reference {} has no copied \
                     definition",
                    block.0
                ))
            })?;
            let mut mapped_attributes = Vec::with_capacity(attributes.len());
            for attribute in attributes {
                let target_layer = layer_map.get(&attribute.layer).copied().ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "adcinsert.dependency_missing: attribute layer {} was not copied",
                        attribute.layer.0
                    ))
                })?;
                let mut mapped = attribute.clone();
                mapped.layer = target_layer;
                mapped_attributes.push(mapped);
            }
            Ok(SemanticGeometry::Insert {
                block: target_block,
                transform: *transform,
                attributes: mapped_attributes,
            })
        }
        SemanticGeometry::Text {
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            line_spacing,
            mirrored,
        } => {
            let target_style = style_map
                .get(style)
                .copied()
                .ok_or_else(|| missing_style(*style, "a Text member"))?;
            Ok(SemanticGeometry::Text {
                text: text.clone(),
                position: *position,
                style: target_style,
                height: *height,
                rotation: *rotation,
                font: font.clone(),
                h_align: *h_align,
                v_align: *v_align,
                wrap_width: *wrap_width,
                width_factor: *width_factor,
                line_spacing: *line_spacing,
                mirrored: *mirrored,
            })
        }
        SemanticGeometry::AttributeDefinition(definition) => {
            let target_style = style_map
                .get(&definition.text.style)
                .copied()
                .ok_or_else(|| missing_style(definition.text.style, "an ATTDEF member"))?;
            let mut mapped = (**definition).clone();
            mapped.text.style = target_style;
            Ok(SemanticGeometry::AttributeDefinition(Box::new(mapped)))
        }
        SemanticGeometry::Dimension(dimension) => {
            let style = dimension.style();
            let target_style = style_map
                .get(&style.text_style)
                .copied()
                .ok_or_else(|| missing_style(style.text_style, "a DIMENSION member"))?;
            let mut new_style = style.clone();
            new_style.text_style = target_style;
            let rebuilt = dimension
                .with_style(dimension.style_name().to_string(), new_style.clone())
                .map_err(|error| {
                    CadError::InvalidInput(format!(
                        "adcinsert.block_unsupported: dimension could not be rebuilt for the \
                         copied block: {error}"
                    ))
                })?;
            let display = rebuilt.display();
            let mut changed = false;
            let mut mapped_display = Vec::with_capacity(display.len());
            for child in display {
                let mapped = remap_copied_geometry(child, block_map, style_map, layer_map)?;
                if mapped != *child {
                    changed = true;
                }
                mapped_display.push(mapped);
            }
            if changed {
                let text_h_align = rebuilt.text_h_align();
                let rebuilt = DimensionGeometry::from_picture(
                    rebuilt.definition().clone(),
                    rebuilt.style_name().to_string(),
                    new_style,
                    rebuilt.text_override().map(str::to_string),
                    mapped_display,
                )
                .map_err(|error| {
                    CadError::InvalidInput(format!(
                        "adcinsert.block_unsupported: dimension could not be rebuilt for the \
                         copied block: {error}"
                    ))
                })?;
                Ok(SemanticGeometry::Dimension(Box::new(
                    rebuilt.with_text_h_align(text_h_align),
                )))
            } else {
                Ok(SemanticGeometry::Dimension(Box::new(rebuilt)))
            }
        }
        SemanticGeometry::Compound(children) => {
            let mut mapped = Vec::with_capacity(children.len());
            for child in children {
                mapped.push(remap_copied_geometry(
                    child, block_map, style_map, layer_map,
                )?);
            }
            Ok(SemanticGeometry::Compound(mapped))
        }
        other => Ok(other.clone()),
    }
}
