#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// Hydrate a new database from a snapshot.
    ///
    /// The revision is seeded from the snapshot (ADR-0037 D2) and the identifier
    /// counters are adopted verbatim (D5), so a delete-then-reopen-then-insert can
    /// never hand out a deleted id.
    pub fn from_snapshot(snapshot: &DocumentSnapshot) -> Result<DrawingDatabase, SnapshotError> {
        let mut builder = DrawingDatabaseBuilder::new(snapshot.header.database);
        builder.set_revision(snapshot.revision);
        builder.seed_identifiers(snapshot.header.next);
        builder.set_embed_resources(snapshot.header.embed_resources);
        builder.set_application_domain(snapshot.header.application_domain);
        let tables = tables::decode(&snapshot.tables)?;
        let resource_tables = resources::decode(&snapshot.tables)?;
        // The definition table is decoded and installed before the element loop,
        // so `set_entity_bim` never has to defer a reference. Its own strictness
        // (duplicate ids, budgets, kind prefixes) belongs to the codec.
        let bim_definitions = bim::decode_definitions(&snapshot.tables)?;
        if !bim_definitions.is_empty() {
            checked(
                builder.set_bim_definitions(bim_definitions),
                "tables/bim-definitions.json",
            )?;
        }
        // Relation rows have no dangling-reference rule (an endpoint may name a
        // product with no geometry row), so they are decoded and installed
        // before the element loop as well; the codec owns shape and budget.
        let bim_relations = relations::decode_relations(&snapshot.tables)?;
        if !bim_relations.is_empty() {
            checked(
                builder.set_bim_relations(bim_relations),
                table_entry(TableKind::BimRelations),
            )?;
        }
        // Parameter rows are decoded and installed before the element loop, so
        // `set_param_bindings` never has to defer a reference. The codec owns
        // row shape, duplicates, dangling references/cycles and the budgets; the
        // builder's `finish()` owns slot validity against the element's type.
        let parameters = parameters::decode_parameters(&snapshot.tables)?;
        // Configuration rows are validated against the decoded base table, so
        // they are decoded before the builder consumes it.
        let configs = configurations::decode_configurations(&snapshot.tables, &parameters)?;
        let features = features::decode_features(&snapshot.tables)?;
        let relations = relations_in_context::decode_relations_in_context(&snapshot.tables)?;
        // Group rows are decoded before the element loop; member existence is
        // checked by the builder's `finish()` gate, where every entity exists.
        let group_rows = groups::decode_groups(&snapshot.tables)?;
        let named_views = views::decode_views(&snapshot.tables)?;
        let source_surfaces =
            crate::snapshot::source_surfaces::decode_source_surfaces(&snapshot.tables)?;
        let materials = super::super::material::decode_materials(&snapshot.tables)?;
        let scenes = super::super::scene::decode_scenes(&snapshot.tables)?;
        let display = super::super::display::decode_display(&snapshot.tables)?;
        let section = super::super::section::decode_section(&snapshot.tables)?;
        let rebar_cover = super::super::rebar_cover::decode_rebar_cover(&snapshot.tables)?;
        let phasing = super::super::phasing::decode_phasing(&snapshot.tables)?;
        let color_scheme = super::super::color_scheme::decode_color_scheme(&snapshot.tables)?;
        let worksets = super::super::worksets::decode_worksets(&snapshot.tables)?;
        let view_templates = super::super::view_templates::decode_view_templates(&snapshot.tables)?;
        let design_options = super::super::design_options::decode_design_options(&snapshot.tables)?;
        let view_filters = super::super::view_filters::decode_view_filters(&snapshot.tables)?;
        let global_parameters =
            super::super::global_parameters::decode_global_parameters(&snapshot.tables)?;
        let keynote_library =
            super::super::keynote_library::decode_keynote_library(&snapshot.tables)?;
        let project_info = super::super::project_info::decode_project_info(&snapshot.tables)?;
        let georeference = super::super::georeference::decode_georeference(&snapshot.tables)?;
        let guides = super::super::guide::decode_guides(&snapshot.tables)?;
        if !parameters.is_empty() {
            checked(
                builder.set_parameters(parameters),
                table_entry(TableKind::Parameters),
            )?;
        }
        if !configs.is_empty() {
            checked(
                builder.set_param_configs(configs),
                table_entry(TableKind::Configurations),
            )?;
        }
        if !features.is_empty() {
            checked(
                builder.set_features(features),
                table_entry(TableKind::Features),
            )?;
        }
        if !relations.is_empty() {
            checked(
                builder.set_relations(relations),
                table_entry(TableKind::Relations),
            )?;
        }
        if !group_rows.is_empty() {
            checked(
                builder.set_groups(group_rows),
                table_entry(TableKind::Groups),
            )?;
        }
        if !named_views.is_empty() {
            checked(
                builder.set_named_views(named_views),
                table_entry(TableKind::Views),
            )?;
        }
        if !source_surfaces.is_empty() {
            checked(
                builder.set_source_surfaces(source_surfaces),
                table_entry(TableKind::SourceSurfaces),
            )?;
        }
        if !materials.is_empty() || !materials.assignments().is_empty() {
            checked(
                builder.set_materials(materials),
                table_entry(TableKind::Materials),
            )?;
        }
        if !scenes.is_empty() {
            checked(builder.set_scenes(scenes), table_entry(TableKind::Scenes))?;
        }
        if !display.is_default() {
            checked(
                builder.set_display_settings(display),
                table_entry(TableKind::Display),
            )?;
        }
        if !guides.is_empty() {
            checked(builder.set_guides(guides), table_entry(TableKind::Guides))?;
        }
        if let Some(plane) = section {
            checked(
                builder.set_section_plane(Some(plane)),
                table_entry(TableKind::Sections),
            )?;
        }
        if let Some(cover) = rebar_cover {
            checked(
                builder.set_rebar_cover(Some(cover)),
                table_entry(TableKind::RebarCover),
            )?;
        }
        if let Some(phasing) = phasing {
            checked(
                builder.set_phasing(Some(phasing)),
                table_entry(TableKind::Phasing),
            )?;
        }
        if let Some(color_scheme) = color_scheme {
            checked(
                builder.set_color_scheme(Some(color_scheme)),
                table_entry(TableKind::ColorScheme),
            )?;
        }
        if let Some(worksets) = worksets {
            checked(
                builder.set_worksets(Some(worksets)),
                table_entry(TableKind::Worksets),
            )?;
        }
        if let Some(view_templates) = view_templates {
            checked(
                builder.set_view_templates(Some(view_templates)),
                table_entry(TableKind::ViewTemplates),
            )?;
        }
        if let Some(design_options) = design_options {
            checked(
                builder.set_design_options(Some(design_options)),
                table_entry(TableKind::DesignOptions),
            )?;
        }
        if let Some(view_filters) = view_filters {
            checked(
                builder.set_view_filters(Some(view_filters)),
                table_entry(TableKind::ViewFilters),
            )?;
        }
        if let Some(global_parameters) = global_parameters {
            checked(
                builder.set_global_parameters(Some(global_parameters)),
                table_entry(TableKind::GlobalParameters),
            )?;
        }
        if let Some(keynote_library) = keynote_library {
            checked(
                builder.set_keynote_library(Some(keynote_library)),
                table_entry(TableKind::KeynoteLibrary),
            )?;
        }
        if let Some(project_info) = project_info {
            checked(
                builder.set_project_info(Some(project_info)),
                table_entry(TableKind::ProjectInfo),
            )?;
        }
        if let Some(georeference) = georeference {
            checked(
                builder.set_georeference(Some(georeference)),
                table_entry(TableKind::Georeference),
            )?;
        }
        for layer in tables.layers.values() {
            checked(
                builder.insert_layer(layer.clone()),
                format!("tables/layers.json layer {}", layer.id.0),
            )?;
        }
        for (id, attributes) in &tables.layer_attributes {
            checked(
                builder.set_layer_attributes(*id, attributes.clone()),
                format!("tables/layers.json layer {}", id.0),
            )?;
        }
        for block in tables.blocks.values() {
            checked(
                builder.insert_block(block.clone()),
                format!("tables/blocks.json block {}", block.id.0),
            )?;
        }
        for (id, parameters) in &tables.block_dynamic_parameters {
            checked(
                builder.set_block_dynamic_parameters(*id, parameters.clone()),
                format!("tables/blocks.json block {}", id.0),
            )?;
        }
        // The registration order is *state* (`block_by_name` takes the last
        // registered duplicate), so it is replayed in the persisted order.
        for (name, id) in &tables.block_name_order {
            let metadata = tables.block_metadata.get(id).ok_or_else(|| {
                SnapshotError::invalid(format!(
                    "tables/blocks.json: name registration {name:?} has no metadata row for \
                     block {}",
                    id.0
                ))
            })?;
            checked(
                builder.set_block_metadata(*id, &metadata.name, metadata.base_point),
                format!("tables/blocks.json block {}", id.0),
            )?;
        }
        for (handle, id) in &tables.block_source_handles {
            if *handle == 0 {
                return Err(SnapshotError::invalid(format!(
                    "tables/blocks.json: block {} carries the reserved source handle 0",
                    id.0
                )));
            }
            if !tables.blocks.contains_key(id) {
                return Err(SnapshotError::invalid(format!(
                    "tables/blocks.json: source handle {handle} points at unknown block {}",
                    id.0
                )));
            }
            builder.set_block_source_handle(*id, *handle);
        }
        for layout in tables.layouts.values() {
            checked(
                builder.insert_layout(layout.clone()),
                format!("tables/layouts.json layout {}", layout.id.0),
            )?;
        }
        for settings in tables.plot_settings.values() {
            checked(
                builder.set_plot_settings(settings.clone()),
                format!("tables/plot-settings.json layout {}", settings.layout.0),
            )?;
        }
        for style in tables.styles.values() {
            checked(
                builder.insert_style(style.clone()),
                format!("tables/styles.json style {}", style.id.0),
            )?;
        }
        // The extra text-style fields are dropped for a default row by the
        // builder, so an old archive (no attribute key at all) and a migrated one
        // end up in the same state.
        for (id, attributes) in &tables.style_attributes {
            checked(
                builder.set_style_attributes(*id, attributes.clone()),
                format!("tables/styles.json style {}", id.0),
            )?;
        }
        for style in tables.dim_styles.values() {
            checked(
                builder.insert_dim_style(style.clone()),
                format!("tables/dimstyles.json style {}", style.id.0),
            )?;
        }
        for style in tables.mleader_styles.values() {
            checked(
                builder.insert_mleader_style(style.clone()),
                format!("tables/mleaderstyles.json style {}", style.id.0),
            )?;
        }
        for linetype in tables.linetypes.values() {
            checked(
                builder.insert_linetype(linetype.clone()),
                format!("tables/linetypes.json linetype {}", linetype.id.0),
            )?;
        }
        for scale in tables.scales.values() {
            checked(
                builder.insert_scale(scale.clone()),
                format!("tables/scales.json scale {}", scale.id.0),
            )?;
        }
        for reference in tables.external_references.values() {
            checked(
                builder.insert_external_reference(reference.clone()),
                format!("tables/xrefs.json reference {:?}", reference.name),
            )?;
        }
        // Document-owned textures (ADR-0038 D3): the snapshot is the authority, so
        // every entry here is restored verbatim. `insert_texture` re-checks the key
        // form and the non-empty payload, which makes a corrupt archive entry an
        // `invalid_document` refusal rather than an unusable asset in memory.
        for (key, bytes) in &snapshot.textures {
            checked(
                builder.insert_texture(key.clone(), std::sync::Arc::clone(bytes)),
                format!("textures/{key}"),
            )?;
        }
        // Bundled external resources (ADR-0040 D5). On load the **table** is the
        // mapping authority and the snapshot's byte map is the payload authority,
        // so the two refusals below are the whole integrity rule: a listed name
        // with no bytes is a dangling reference, and bytes with no listed name
        // would be an asset nothing can reach (and would be dropped by the next
        // save). Neither is repaired by guessing.
        for ((kind, key), name) in &resource_tables.0 {
            let Some(bytes) = snapshot.resources.get(&(*kind, key.clone())) else {
                return Err(SnapshotError::invalid(format!(
                    "{}: {kind}/{key} has no resources/{kind}/{key} payload entry",
                    table_entry(TableKind::Resources)
                )));
            };
            checked(
                builder.insert_resource(*kind, key, name, std::sync::Arc::clone(bytes)),
                format!("resources/{kind}/{key}"),
            )?;
            let source = resource_tables
                .1
                .get(&(*kind, key.clone()))
                .cloned()
                .flatten();
            checked(
                builder.set_resource_source(*kind, key, source.as_deref()),
                format!("resources/{kind}/{key}"),
            )?;
        }
        for (kind, key) in snapshot.resources.keys() {
            if !resource_tables.0.contains_key(&(*kind, key.clone())) {
                return Err(SnapshotError::invalid(format!(
                    "resources/{kind}/{key} is not listed in {}",
                    table_entry(TableKind::Resources)
                )));
            }
        }
        let mut hidden = BTreeSet::new();
        for shard in &snapshot.shards {
            for element in &shard.elements {
                let elements::DecodedElement {
                    entity,
                    attributes,
                    invisible,
                    bim,
                    params,
                    dynamic_parameters,
                    construct_line,
                } = elements::decode(&element.payload)?;
                // The row id is the shard key; `decode` reads the copy inside the
                // payload. They must agree or one of the two writers is lying.
                if entity.id != element.id {
                    return Err(SnapshotError::invalid(format!(
                        "elements: shard row id {} does not match its payload id {}",
                        element.id.0, entity.id.0
                    )));
                }
                // `finish` checks paper-space targets; a block-space target is not
                // validated there, and a dangling one would be unreachable.
                if let SpaceId::Block(block) = &entity.space {
                    if !tables.blocks.contains_key(block) {
                        return Err(SnapshotError::invalid(format!(
                            "elements: entity {} is in block-space of unknown block {}",
                            entity.id.0, block.0
                        )));
                    }
                }
                let id = entity.id;
                checked(
                    builder.insert_entity(entity),
                    format!("elements: entity {}", id.0),
                )?;
                if let Some(attributes) = attributes {
                    checked(
                        builder.set_entity_render_attributes(id, attributes),
                        format!("elements: entity {}", id.0),
                    )?;
                }
                if invisible {
                    hidden.insert(id);
                }
                if let Some(bim) = bim {
                    checked(
                        builder.set_entity_bim(id, bim),
                        format!("elements: entity {}", id.0),
                    )?;
                }
                if let Some(params) = params {
                    checked(
                        builder.set_param_bindings(id, params),
                        format!("elements: entity {}", id.0),
                    )?;
                }
                if let Some(dynamic_parameters) = dynamic_parameters {
                    checked(
                        builder.set_entity_dynamic_parameters(id, dynamic_parameters),
                        format!("elements: entity {}", id.0),
                    )?;
                }
                if let Some(construct_line) = construct_line {
                    checked(
                        builder.set_entity_construct_line(id, construct_line),
                        format!("elements: entity {}", id.0),
                    )?;
                }
            }
        }
        checked(
            builder.set_hidden_entities(hidden),
            "elements: the baked-hidden set".to_string(),
        )?;

        let mut database = checked(builder.finish(), "snapshot rows")?;
        crate::snapshot::field::install_fields(&mut database, &snapshot.tables)?;
        variables::apply_to(&mut database, &snapshot.header.variables)?;
        // ADR-0043 D7: opening re-derives bound geometry from the table. A
        // failure here means the archive contradicted its own decoded rows; it
        // is surfaced as an invalid document, never as an empty success.
        crate::drawing::param::reconcile_loaded_parameters(&mut database)
            .map_err(|error| SnapshotError::invalid(format!("{error}")))?;
        Ok(database)
    }

    /// The model metadata list: model space, every stored layout, every block.
    pub(crate) fn model_records(&self) -> Vec<ModelRecord> {
        let mut models = vec![ModelRecord {
            key: ModelKey::ModelSpace,
            kind: ModelKind::ModelSpace,
            name: None,
            owner: None,
        }];
        for layout in self.layouts.values().filter(|layout| layout.id.0 != 0) {
            models.push(ModelRecord {
                key: ModelKey::Paper(layout.id),
                kind: ModelKind::PaperSpace,
                name: Some(layout.name.clone()),
                owner: Some(layout.id.persistent()),
            });
        }
        for block in self.blocks.values() {
            models.push(ModelRecord {
                key: ModelKey::Block(block.id),
                kind: ModelKind::Block,
                name: self
                    .block_metadata
                    .get(&block.id)
                    .map(|metadata| metadata.name.clone()),
                owner: Some(block.id.persistent()),
            });
        }
        models
    }

    /// Every entity, grouped by `(model, shard)` and sorted inside each group.
    ///
    /// The shard rule is `seq / 2048` inside one model (D11), and ids are never
    /// reused, so a group is stable across saves. `BTreeMap` iteration makes the
    /// shard list deterministic without a second sort.
    pub(crate) fn shard_snapshots(&self) -> Result<Vec<ShardSnapshot>, SnapshotError> {
        let mut grouped: BTreeMap<(ModelKey, Shard), Vec<ElementSnapshot>> = BTreeMap::new();
        for entity in self.entities.values() {
            let model = ModelKey::from_space(entity.space.clone());
            let payload = elements::encode(
                entity,
                self.render_attributes.get(&entity.id),
                self.hidden_entities.contains(&entity.id),
                self.bim_elements.get(&entity.id),
                self.param_bindings.get(&entity.id),
                self.entity_dynamic_parameters
                    .get(&entity.id)
                    .map(Vec::as_slice),
                self.entity_construct_lines.get(&entity.id),
            )?;
            grouped
                .entry((model, shard_of(entity.id.0)))
                .or_default()
                .push(ElementSnapshot {
                    id: entity.id,
                    payload,
                });
        }
        let mut shards = Vec::with_capacity(grouped.len());
        for ((model, shard), mut elements) in grouped {
            elements.sort_by_key(|element| element.id.0);
            shards.push(ShardSnapshot {
                model,
                shard,
                elements,
            });
        }
        Ok(shards)
    }
}
/// Name a builder refusal after the row that caused it.
pub(crate) fn checked<T>(
    result: CadResult<T>,
    context: impl std::fmt::Display,
) -> Result<T, SnapshotError> {
    result.map_err(|error| SnapshotError::invalid(format!("{context}: {error}")))
}
