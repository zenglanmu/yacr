//! `ADCINSERT <path> <kind> <name> [REDEFINE]`: copy one source block and its
//! dependencies into the current drawing (or redefine an existing block in place
//! when the trailing `REDEFINE` token is present), or copy one source layer,
//! linetype or text style through `design_center_definition`.
//!
//! The typed line is parsed in `cad-ui-core`, which carries the host file source
//! in the payload (the session never touches the filesystem). This handler:
//!
//! 1. validates the typed shape and refuses an unsupported kind
//!    (`adcinsert.kind_unsupported`), `REDEFINE` on a non-`BLOCK` kind
//!    (`adcinsert.redefine_unsupported`), an insert name that already exists in the
//!    current drawing (`adcinsert.block_exists`), a missing redefine target
//!    (`adcinsert.block_missing`), an unsupported redefine target (dynamic,
//!    anonymous or xref-dependent; `adcinsert.block_unsupported`), a carrier
//!    without a file source (`adcinsert.no-file-access`) and
//!    unreadable/oversized source bytes with stable `adcinsert.*` codes — all
//!    before touching the drawing;
//! 2. reads the source bytes through the payload's [`DesignCenterFileSource`] and
//!    asks the connector for the neutral block bundle (block definitions, nested
//!    blocks, layers, linetypes, text styles and dimension styles);
//! 3. builds a candidate copy of the current database: same-name local table rows
//!    are reused (reported as `adcinsert.dependency_reused`), missing rows are
//!    created, every copied block gets a fresh id, every member entity gets a
//!    fresh entity id and every layer/style/block reference is remapped. For
//!    `REDEFINE`, the target block keeps its **BlockId** and stored name:
//!    its old members are deleted and the copied members are installed in its
//!    space, the base point becomes the source base point, and nested blocks that
//!    do not exist locally are created with fresh ids (a same-name nested block
//!    is refused with `adcinsert.block_exists` instead of silently reused);
//! 4. commits the whole candidate in **one combined write** (one revision, one
//!    `ChangeSet` whose scope covers the new/changed blocks/tables/entities, one
//!    undo step) and only then replaces the open document.
//!
//! Refusals after the first mutation attempt still write nothing: all candidate
//! work happens on a clone that is dropped on error. Dimension styles stay
//! unsupported, and `REDEFINE` remains block-only.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use cad_connector_acadrust::design_center_definition::DesignCenterDefinitionKind;
use cad_connector_acadrust::design_center_insert::{
    DesignCenterBlockBundle, DesignCenterBlockCopy,
};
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

/// The rows copied for one bundle's dependencies plus the maps that remap the
/// copied members onto them.
#[derive(Default)]
pub(crate) struct CopiedDependencies {
    pub(crate) layer_map: HashMap<LayerId, LayerId>,
    pub(crate) style_map: HashMap<StyleId, StyleId>,
    pub(crate) layer_changes: Vec<(LayerId, Option<LayerRow>)>,
    pub(crate) layer_patches: Vec<LayerPatch>,
    pub(crate) linetype_changes: Vec<(LinetypeId, Option<LineType>)>,
    pub(crate) linetype_patches: Vec<LinetypePatch>,
    pub(crate) style_changes: Vec<(StyleId, Option<Style>)>,
    pub(crate) style_attribute_changes: Vec<(StyleId, Option<StyleAttributes>)>,
    pub(crate) style_patches: Vec<StylePatch>,
    pub(crate) dim_style_changes: Vec<(DimStyleId, Option<DimStyle>)>,
    pub(crate) dim_style_patches: Vec<cad_db::DimStylePatch>,
}

/// Read one user-named source drawing through the payload's host file source,
/// enforcing the same bounded, no-filesystem and stable `adcinsert.*` refusals
/// for the block and non-block paths.
pub(crate) fn read_design_center_source(
    payload: &DesignCenterInsertCommand,
    path: &str,
) -> CadResult<Arc<[u8]>> {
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
                "adcinsert.no-file-access: this host has no filesystem for a user-named drawing \
                 file; the source file cannot be read"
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
    Ok(bytes)
}

impl Application {
    /// `ADCINSERT <path> <kind> <name> [REDEFINE]`: copy one ordinary block
    /// definition and its dependencies into the current drawing in one
    /// transaction, or redefine an existing block definition in place. The
    /// non-block kinds (`LAYER`, `LINETYPE`, `STYLE`) are dispatched to
    /// `design_center_definition`; `REDEFINE` stays block-only.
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
        let is_block = kind.eq_ignore_ascii_case("BLOCK");
        let definition_kind = if is_block {
            None
        } else if let Some(kind) = DesignCenterDefinitionKind::parse(kind) {
            Some(kind)
        } else {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.kind_unsupported: ADCINSERT copies BLOCK, LAYER, LINETYPE and STYLE \
                 definitions; `{kind}` is not supported"
            )));
        };
        let name = payload.name.trim();
        if name.is_empty() {
            return Err(CadError::InvalidInput(
                if is_block {
                    "adcinsert.invalid_name: ADCINSERT needs a non-empty block name".to_string()
                } else {
                    "adcinsert.invalid_name: ADCINSERT needs a non-empty definition name"
                        .to_string()
                },
            ));
        }
        if name.contains(['\r', '\n']) {
            return Err(CadError::InvalidInput(
                if is_block {
                    "adcinsert.invalid_name: the block name must be a single line".to_string()
                } else {
                    "adcinsert.invalid_name: the definition name must be a single line".to_string()
                },
            ));
        }
        let characters = name.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.invalid_name: ADCINSERT allows at most {MAX_TOOL_TEXT_CHARS} \
                 characters in the {} name, got {characters}",
                if is_block { "block" } else { "definition" }
            )));
        }
        if definition_kind.is_some() && payload.redefine {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.redefine_unsupported: REDEFINE only applies to BLOCK definitions; \
                 `{kind}` definitions cannot be redefined"
            )));
        }
        let drawing = document_drawing(self, command)?.as_ref().clone();
        if let Some(definition_kind) = definition_kind {
            if let Some((existing_name, id)) =
                crate::design_center_definition::design_center_definition_exists(
                    &drawing,
                    definition_kind,
                    name,
                )
            {
                return Err(crate::design_center_definition::design_center_item_exists_error(
                    definition_kind,
                    &existing_name,
                    id,
                ));
            }
            if definition_kind == DesignCenterDefinitionKind::Linetype
                && name.eq_ignore_ascii_case(cad_db::DEFAULT_LINETYPE_NAME)
            {
                return Err(CadError::InvalidInput(format!(
                    "adcinsert.definition_unsupported: linetype '{}' is the drawing's default \
                     linetype and cannot be inserted as a new table row",
                    cad_db::DEFAULT_LINETYPE_NAME
                )));
            }
            let bytes = read_design_center_source(payload, path)?;
            let bundle =
                cad_connector_acadrust::design_center_definition::extract_design_center_definition(
                    path,
                    &bytes,
                    definition_kind,
                    name,
                )
                .map_err(CadError::InvalidInput)?;
            return crate::design_center_definition::merge_design_center_definition(
                self, command, &drawing, &bundle, path,
            );
        }
        let redefine_target = if payload.redefine {
            let existing = drawing.block_by_name(name).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "adcinsert.block_missing: this drawing has no block named '{name}'; REDEFINE \
                     needs an existing block definition"
                ))
            })?;
            let target_id = existing.id;
            let target_name = validate_redefine_target(&drawing, target_id)?;
            Some((target_id, target_name))
        } else {
            if let Some(existing) = drawing.block_by_name(name) {
                let existing_name = drawing
                    .block_metadata(existing.id)
                    .map(|metadata| metadata.name.clone())
                    .unwrap_or_else(|| name.to_string());
                return Err(CadError::InvalidInput(format!(
                    "adcinsert.block_exists: this drawing already has a block named \
                     '{existing_name}' (id {}); use REDEFINE to update an existing block \
                     definition",
                    existing.id.0
                )));
            }
            None
        };
        let bytes = read_design_center_source(payload, path)?;
        let bundle = cad_connector_acadrust::design_center_insert::extract_design_center_block(
            path, &bytes, name,
        )
        .map_err(CadError::InvalidInput)?;
        match redefine_target {
            Some((target_id, target_name)) => self.merge_design_center_redefine(
                command,
                &drawing,
                &bundle,
                path,
                target_id,
                &target_name,
            ),
            None => self.merge_design_center_bundle(command, &drawing, &bundle, path),
        }
    }

    fn merge_design_center_bundle(
        &mut self,
        command: &Command,
        drawing: &DrawingDatabase,
        bundle: &DesignCenterBlockBundle,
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
                     {}); inserting does not replace an existing block definition",
                    block.name, existing.id.0
                )));
            }
        }

        let deps = merge_design_center_dependencies(&mut candidate, bundle, &mut diagnostics);
        let layer_count = deps.layer_changes.len();
        let linetype_count = deps.linetype_changes.len();
        let style_count = deps.style_changes.len();
        let dim_style_count = deps.dim_style_changes.len();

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

        for block in &bundle.blocks {
            let target_block = *block_map.get(&block.source_id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "adcinsert.internal: block {:?} has no target id",
                    block.source_id
                ))
            })?;
            let target_members = copy_design_center_block_members(
                &mut candidate,
                block,
                target_block,
                &deps,
                &block_map,
                &mut entity_changes,
                &mut display_changes,
                &mut entity_patches,
                &mut objects,
            )?;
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
        let copied_entity_count = objects.len();

        // ---- One combined write (one revision / ChangeSet / undo) --------
        let change_set = self.commit_design_center_write(
            command,
            candidate,
            block_changes,
            entity_changes,
            display_changes,
            entity_patches,
            block_patches,
            deps,
        )?;

        diagnostics.push(Diagnostic {
            object: None,
            code: "adcinsert.summary".into(),
            message: format!(
                "ADCINSERT: copied block '{}' from '{source_path}': {} block(s), \
                 {copied_entity_count} member entity row(s), {layer_count} layer(s), \
                 {linetype_count} linetype(s), {style_count} text style(s), \
                 {dim_style_count} dimension style(s) in one transaction (one revision and one \
                 ChangeSet); undo removes all copied rows in one step",
                bundle.top_block,
                bundle.blocks.len(),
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

    /// Replace one existing block definition's members and base point in place
    /// while keeping its `BlockId` and stored name (see `design_center_redefine`).
    fn merge_design_center_redefine(
        &mut self,
        command: &Command,
        drawing: &DrawingDatabase,
        bundle: &DesignCenterBlockBundle,
        source_path: &str,
        target_id: BlockId,
        target_name: &str,
    ) -> CadResult<CommandOutcome> {
        crate::design_center_redefine::merge_design_center_redefine(
            self,
            command,
            drawing,
            bundle,
            source_path,
            target_id,
            target_name,
        )
    }

    /// Commit one prepared DesignCenter batch (one revision, one ChangeSet, one
    /// undo step) and replace the open document's drawing with the candidate.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn commit_design_center_write(
        &mut self,
        command: &Command,
        mut candidate: DrawingDatabase,
        block_changes: Vec<(BlockId, Option<BlockRow>)>,
        entity_changes: Vec<(EntityId, Option<DbEntity>)>,
        display_changes: Vec<(EntityId, Option<EntityDisplayState>)>,
        entity_patches: Vec<DrawingPatch>,
        block_patches: Vec<BlockPatch>,
        deps: CopiedDependencies,
    ) -> CadResult<ChangeSet> {
        let label = "ADCINSERT";
        let transaction = next_transaction_id();
        let style_table = StyleTableChanges {
            styles: &deps.style_changes,
            style_attributes: &deps.style_attribute_changes,
            dim_styles: &deps.dim_style_changes,
            mleader_styles: &[],
        };
        let change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
                label,
                transaction,
                &block_changes,
                entity_changes,
                &display_changes,
                &deps.layer_changes,
                &[],
                style_table,
                &deps.linetype_changes,
            )?;
        let record = DrawingUndoRecord {
            transaction,
            label: label.to_string(),
            patches: entity_patches,
            block_patches,
            layer_patches: deps.layer_patches,
            layout_patches: Vec::new(),
            style_patches: deps.style_patches,
            dim_style_patches: deps.dim_style_patches,
            mleader_style_patches: Vec::new(),
            merge_key: None,
        };
        self.history
            .entry(command.document)
            .or_default()
            .record_drawing_with_linetypes(record, deps.linetype_patches)?;
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);
        Ok(change_set)
    }
}

/// Check that a redefine target can be updated in place. Dynamic, anonymous and
/// xref-dependent definitions stay unsupported (zero writes).
pub(crate) fn validate_redefine_target(
    drawing: &DrawingDatabase,
    target_id: BlockId,
) -> CadResult<String> {
    let block = drawing.block(target_id).ok_or_else(|| {
        CadError::Invariant(format!(
            "adcinsert.internal: redefine target block {} is missing",
            target_id.0
        ))
    })?;
    let metadata = drawing.block_metadata(target_id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "adcinsert.block_unsupported: block id {} has no name/base-point metadata",
            target_id.0
        ))
    })?;
    let name = metadata.name.trim();
    if name.is_empty() {
        return Err(CadError::InvalidInput(format!(
            "adcinsert.block_unsupported: block {} has an empty name",
            target_id.0
        )));
    }
    if name.starts_with('*') {
        return Err(CadError::InvalidInput(format!(
            "adcinsert.block_unsupported: block '{name}' is an anonymous/layout block; only \
             ordinary named blocks can be redefined"
        )));
    }
    if name.contains('|') {
        return Err(CadError::InvalidInput(format!(
            "adcinsert.block_unsupported: block '{name}' is an xref-dependent definition"
        )));
    }
    if block.dynamic_visibility.is_some() {
        return Err(CadError::InvalidInput(format!(
            "adcinsert.block_unsupported: block '{name}' is a dynamic block; dynamic \
             definitions cannot be redefined faithfully"
        )));
    }
    if drawing.external_references().any(|reference| {
        reference.block == Some(target_id) || reference.name.eq_ignore_ascii_case(name)
    }) {
        return Err(CadError::InvalidInput(format!(
            "adcinsert.block_unsupported: block '{name}' is an external reference"
        )));
    }
    Ok(name.to_string())
}

/// Merge the bundle's layer / linetype / text-style / dimension-style rows into
/// the candidate: reuse same-name local rows and copy missing ones with fresh
/// ids. Returns the remap maps and the reversible patch rows.
pub(crate) fn merge_design_center_dependencies(
    candidate: &mut DrawingDatabase,
    bundle: &DesignCenterBlockBundle,
    diagnostics: &mut Vec<Diagnostic>,
) -> CopiedDependencies {
    let mut deps = CopiedDependencies {
        layer_map: HashMap::new(),
        style_map: HashMap::new(),
        layer_changes: Vec::new(),
        layer_patches: Vec::new(),
        linetype_changes: Vec::new(),
        linetype_patches: Vec::new(),
        style_changes: Vec::new(),
        style_attribute_changes: Vec::new(),
        style_patches: Vec::new(),
        dim_style_changes: Vec::new(),
        dim_style_patches: Vec::new(),
    };

    // ---- Layers ---------------------------------------------------------
    let mut layers_by_name: HashMap<String, LayerId> = candidate
        .layers()
        .map(|layer| (layer.name.trim().to_lowercase(), layer.id))
        .collect();
    let mut next_layer = candidate.next_layer_id().0;
    for row in &bundle.dependencies.layers {
        let source_id = row.layer.id;
        let key = row.layer.name.trim().to_lowercase();
        if let Some(existing) = layers_by_name.get(&key).copied() {
            deps.layer_map.insert(source_id, existing);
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
            deps.layer_map.insert(source_id, id);
            layers_by_name.insert(key, id);
            deps.layer_changes.push((id, Some(new_row.clone())));
            deps.layer_patches.push(LayerPatch {
                id,
                before: None,
                after: Some(new_row),
            });
        }
    }

    // ---- Linetypes ------------------------------------------------------
    let mut linetypes_by_name: HashMap<String, LinetypeId> = candidate
        .linetypes()
        .map(|linetype| (linetype.name.trim().to_lowercase(), linetype.id))
        .collect();
    for row in &bundle.dependencies.linetypes {
        let key = row.name.trim().to_lowercase();
        if let std::collections::hash_map::Entry::Vacant(entry) = linetypes_by_name.entry(key) {
            let id = candidate.allocate_linetype_id();
            let mut new_row = row.clone();
            new_row.id = id;
            entry.insert(id);
            deps.linetype_changes.push((id, Some(new_row.clone())));
            deps.linetype_patches.push(LinetypePatch {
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

    // ---- Text styles ----------------------------------------------------
    let mut next_style = candidate.next_style_id().0;
    for copy in &bundle.dependencies.text_styles {
        let source_id = copy.style.id;
        if let Some(existing) = candidate.style_by_name(&copy.style.name) {
            deps.style_map.insert(source_id, existing.id);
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
            deps.style_map.insert(source_id, id);
            deps.style_changes.push((id, Some(new_style.clone())));
            if let Some(attributes) = &attributes {
                deps.style_attribute_changes
                    .push((id, Some(attributes.clone())));
            }
            deps.style_patches.push(StylePatch {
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

    // ---- Dimension styles -----------------------------------------------
    let mut next_dim_style = candidate.next_dim_style_id().0;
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
            deps.dim_style_changes.push((id, Some(new_row.clone())));
            deps.dim_style_patches.push(cad_db::DimStylePatch {
                id,
                before: None,
                after: Some(new_row),
            });
        }
    }

    deps
}

/// Copy one block's member entities into `target_block`'s space with fresh
/// entity ids and every layer/style/nested-block reference remapped. Returns the
/// member ids in the stored (draw-order, id) order and appends the reversible
/// entity/display rows for the combined write.
#[allow(clippy::too_many_arguments)]
pub(crate) fn copy_design_center_block_members(
    candidate: &mut DrawingDatabase,
    block: &DesignCenterBlockCopy,
    target_block: BlockId,
    deps: &CopiedDependencies,
    block_map: &HashMap<BlockId, BlockId>,
    entity_changes: &mut Vec<(EntityId, Option<DbEntity>)>,
    display_changes: &mut Vec<(EntityId, Option<EntityDisplayState>)>,
    entity_patches: &mut Vec<DrawingPatch>,
    objects: &mut Vec<ObjectId>,
) -> CadResult<Vec<EntityId>> {
    let source_states: BTreeMap<EntityId, EntityDisplayState> =
        block.display_states.iter().cloned().collect();
    let mut ordered: Vec<(&DbEntity, EntityId)> = Vec::with_capacity(block.members.len());
    for member in &block.members {
        ordered.push((member, candidate.allocate_entity_id()));
    }
    ordered.sort_by_key(|(member, target)| (member.draw_order, target.0));
    let mut target_members = Vec::with_capacity(ordered.len());
    for (member, target_id) in ordered {
        let layer = *deps.layer_map.get(&member.layer).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "adcinsert.dependency_missing: layer {} referenced by block '{}' was not copied",
                member.layer.0, block.name
            ))
        })?;
        let geometry = remap_copied_geometry(
            &member.geometry,
            block_map,
            &deps.style_map,
            &deps.layer_map,
        )?;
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
    }
    Ok(target_members)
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
