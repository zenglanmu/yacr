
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
    let bytes =
        match source.read(Path::new(path), DESIGN_CENTER_INSERT_MAX_BYTES) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Err(CadError::InvalidInput(
                "adcinsert.no-file-access: this host has no filesystem for a user-named drawing \
                 file; the source file cannot be read"
                    .into(),
            )),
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
            return Err(CadError::InvalidInput(if is_block {
                "adcinsert.invalid_name: ADCINSERT needs a non-empty block name".to_string()
            } else {
                "adcinsert.invalid_name: ADCINSERT needs a non-empty definition name".to_string()
            }));
        }
        if name.contains(['\r', '\n']) {
            return Err(CadError::InvalidInput(if is_block {
                "adcinsert.invalid_name: the block name must be a single line".to_string()
            } else {
                "adcinsert.invalid_name: the definition name must be a single line".to_string()
            }));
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
                return Err(
                    crate::design_center_definition::design_center_item_exists_error(
                        definition_kind,
                        &existing_name,
                        id,
                    ),
                );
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
