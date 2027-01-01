/// Extract one block bundle from an already-built source database (tests and the
/// byte entry share this core).
pub(crate) fn extract_block_from_database(
    db: &DrawingDatabase,
    block_name: &str,
) -> Result<DesignCenterBlockBundle, String> {
    let requested = block_name.trim();
    if requested.is_empty() {
        return Err("adcinsert.invalid_name: a block name is required".into());
    }
    if requested.contains(['\r', '\n']) {
        return Err("adcinsert.invalid_name: the block name must be a single line".into());
    }
    let top = db.block_by_name(requested).ok_or_else(|| {
        format!("{ADCINSERT_BLOCK_MISSING}: `{requested}` is not a block definition in the source drawing")
    })?;
    let top_id = top.id;

    let mut block_queue: VecDeque<BlockId> = VecDeque::new();
    let mut layer_queue: VecDeque<LayerId> = VecDeque::new();
    let mut style_queue: VecDeque<StyleId> = VecDeque::new();
    let mut dim_style_queue: VecDeque<String> = VecDeque::new();
    let mut linetype_queue: VecDeque<String> = VecDeque::new();
    block_queue.push_back(top_id);

    let mut seen_blocks: BTreeSet<BlockId> = BTreeSet::new();
    let mut seen_layers: BTreeSet<LayerId> = BTreeSet::new();
    let mut seen_styles: BTreeSet<StyleId> = BTreeSet::new();
    let mut seen_dim_styles: BTreeSet<String> = BTreeSet::new();
    let mut seen_linetypes: BTreeSet<String> = BTreeSet::new();
    let mut blocks: Vec<DesignCenterBlockCopy> = Vec::new();
    let mut dependencies = DesignCenterBlockDependencies::default();
    let mut top_name: Option<String> = None;

    loop {
        let mut progressed = false;

        while let Some(block_id) = block_queue.pop_front() {
            progressed = true;
            if !seen_blocks.insert(block_id) {
                continue;
            }
            let metadata = block_metadata_checked(db, block_id)?;
            let block = db.block(block_id).ok_or_else(|| {
                format!("{ADCINSERT_BLOCK_UNSUPPORTED}: block {block_id:?} is missing")
            })?;
            if block_id == top_id {
                top_name = Some(metadata.name.clone());
            }
            let display_name = metadata.name.clone();
            let mut members = Vec::new();
            let mut display_states = Vec::new();
            let mut refs = PendingRefs::default();
            for member_id in &block.entities {
                let entity = db.entity(*member_id).ok_or_else(|| {
                    format!(
                        "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{display_name}' lists missing \
                         member entity {}",
                        member_id.0
                    )
                })?;
                if entity.space != SpaceId::Block(block_id) {
                    return Err(format!(
                        "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{display_name}' lists entity {} \
                         which lives in another space",
                        member_id.0
                    ));
                }
                if db.entity_hidden(*member_id) {
                    return Err(format!(
                        "{ADCINSERT_BLOCK_UNSUPPORTED}: block '{display_name}' has hidden member \
                         entity {} that cannot be copied faithfully",
                        member_id.0
                    ));
                }
                collect_geometry_refs(&entity.geometry, &mut refs, &display_name)?;
                refs.layers.push(entity.layer);
                let attributes = db.entity_render_attributes(*member_id);
                if let cad_domain::EntityLineType::Explicit { name, .. } = &attributes.linetype {
                    refs.linetypes.push(name.clone());
                }
                members.push(entity.clone());
                display_states.push((
                    *member_id,
                    EntityDisplayState {
                        attributes,
                        visibility: Default::default(),

                        construct_line: None,
                    },
                ));
            }
            blocks.push(DesignCenterBlockCopy {
                source_id: block_id,
                name: metadata.name.clone(),
                base_point: metadata.base_point,
                members,
                display_states,
            });
            for nested in refs.blocks {
                block_queue.push_back(nested);
            }
            for layer in refs.layers {
                layer_queue.push_back(layer);
            }
            for style in refs.styles {
                style_queue.push_back(style);
            }
            for dim_style in refs.dim_styles {
                dim_style_queue.push_back(dim_style);
            }
            for linetype in refs.linetypes {
                linetype_queue.push_back(linetype);
            }
        }

        while let Some(layer_id) = layer_queue.pop_front() {
            progressed = true;
            if !seen_layers.insert(layer_id) {
                continue;
            }
            let layer = db.layer(layer_id).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEPENDENCY_MISSING}: block references missing layer {}",
                    layer_id.0
                )
            })?;
            let attributes = db.layer_attributes(layer_id);
            if attributes.xref_dependent {
                return Err(format!(
                    "{ADCINSERT_BLOCK_UNSUPPORTED}: layer '{}' is xref-dependent and cannot be \
                     copied into the current drawing",
                    layer.name
                ));
            }
            if !attributes.linetype.trim().is_empty() {
                linetype_queue.push_back(attributes.linetype.clone());
            }
            dependencies.layers.push(LayerRow {
                layer: layer.clone(),
                attributes,
            });
        }

        while let Some(style_id) = style_queue.pop_front() {
            progressed = true;
            if !seen_styles.insert(style_id) {
                continue;
            }
            let style = db.style(style_id).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEPENDENCY_MISSING}: block references missing text style {}",
                    style_id.0
                )
            })?;
            dependencies.text_styles.push(DesignCenterTextStyleCopy {
                style: style.clone(),
                attributes: db.style_attributes_ref(style_id).cloned(),
            });
        }

        while let Some(name) = dim_style_queue.pop_front() {
            progressed = true;
            let key = name.trim().to_ascii_lowercase();
            if key.is_empty() || !seen_dim_styles.insert(key) {
                continue;
            }
            let dim_style = db.dim_style_by_name(&name).ok_or_else(|| {
                format!(
                    "{ADCINSERT_DEPENDENCY_MISSING}: block references missing dimension style '{name}'"
                )
            })?;
            let dim_style = dim_style.clone();
            if !dim_style.text_style_name.trim().is_empty() {
                let text_style = db
                    .style_by_name(&dim_style.text_style_name)
                    .ok_or_else(|| {
                        format!(
                        "{ADCINSERT_DEPENDENCY_MISSING}: dimension style '{}' references missing \
                         text style '{}'",
                        dim_style.name, dim_style.text_style_name
                    )
                    })?;
                style_queue.push_back(text_style.id);
            }
            if !dim_style.dim_line_linetype.trim().is_empty() {
                linetype_queue.push_back(dim_style.dim_line_linetype.clone());
            }
            for arrow in [
                &dim_style.arrow_block_1,
                &dim_style.arrow_block_2,
                &dim_style.leader_arrow_block,
            ] {
                let arrow = arrow.trim();
                if arrow.is_empty() {
                    continue;
                }
                // Built-in arrow tokens have no block row; only a real source
                // block row becomes a copied dependency.
                if let Some(block) = db.block_by_name(arrow) {
                    block_queue.push_back(block.id);
                }
            }
            dependencies.dim_styles.push(dim_style);
        }

        while let Some(name) = linetype_queue.pop_front() {
            progressed = true;
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_ascii_lowercase();
            if !seen_linetypes.insert(key) {
                continue;
            }
            let builtin = trimmed.eq_ignore_ascii_case("continuous")
                || trimmed.eq_ignore_ascii_case("bylayer")
                || trimmed.eq_ignore_ascii_case("byblock");
            let found = db
                .linetypes()
                .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(trimmed));
            match found {
                Some(linetype) => dependencies.linetypes.push(linetype.clone()),
                None if builtin => {}
                None => {
                    return Err(format!(
                        "{ADCINSERT_DEPENDENCY_MISSING}: block references missing linetype \
                         '{trimmed}'"
                    ))
                }
            }
        }

        if !progressed {
            break;
        }
    }

    let top_block = top_name.unwrap_or_else(|| requested.to_string());
    Ok(DesignCenterBlockBundle {
        top_block,
        blocks,
        dependencies,
    })
}
