impl crate::DrawingDatabase {
    /// Resolve one xref name for a runtime write (`detach`/`unload`): exact
    /// match first, then a unique ASCII case-insensitive match. Unknown and
    /// ambiguous names refuse by name with the operation's stable code prefix.
    pub fn resolve_xref_named(
        &self,
        name: &str,
        operation: &str,
    ) -> cad_domain::CadResult<ExternalReference> {
        if name.trim().is_empty() {
            return Err(cad_domain::CadError::InvalidInput(format!(
                "xref.{operation}_name_empty: -XREF {} needs at least one non-empty reference \
                 name",
                operation.to_ascii_uppercase()
            )));
        }
        if let Some(reference) = self.external_references.get(name) {
            return Ok(reference.clone());
        }
        let matches: Vec<&ExternalReference> = self
            .external_references
            .values()
            .filter(|reference| reference.name.eq_ignore_ascii_case(name))
            .collect();
        match matches.len() {
            0 => Err(cad_domain::CadError::InvalidInput(format!(
                "xref.{operation}_unknown: this drawing has no external reference named '{name}'"
            ))),
            1 => Ok(matches[0].clone()),
            count => Err(cad_domain::CadError::InvalidInput(format!(
                "xref.{operation}_ambiguous: {count} external references match '{name}' \
                 case-insensitively; spell the exact name"
            ))),
        }
    }

    /// Plan the full detach cascade for one external reference name.
    ///
    /// All refusals are computed before any mutation:
    ///
    /// | code | meaning |
    /// | --- | --- |
    /// | `xref.detach_name_empty` | empty name |
    /// | `xref.detach_unknown` | no reference with that name |
    /// | `xref.detach_ambiguous` | several case-insensitive matches |
    /// | `xref.detach_nested` | `depth > 0`, or the reference is inserted inside a block definition |
    /// | `xref.detach_in_use` | another reference owns the same block / a surviving entity references an owned block |
    /// | `xref.detach_locked` | the cascade would delete entities or a layer on a locked layer |
    pub fn plan_xref_detach(&self, name: &str) -> cad_domain::CadResult<XrefDetachPlan> {
        use cad_domain::CadError;
        let reference = self.resolve_xref_named(name, "detach")?;
        if reference.depth > 0 {
            return Err(CadError::InvalidInput(format!(
                "xref.detach_nested: external reference '{}' is nested (depth {}); only a \
                 directly attached reference can be detached here",
                reference.name, reference.depth
            )));
        }
        let Some(block_id) = reference.block else {
            return Ok(XrefDetachPlan {
                reference: reference.clone(),
                block_rows: Vec::new(),
                entity_rows: Vec::new(),
                layer_rows: Vec::new(),
                xref_rows: vec![(reference.name.clone(), reference)],
                instance_count: 0,
            });
        };
        if !self.blocks.contains_key(&block_id) {
            return Err(CadError::Invariant(format!(
                "xref.detach_unknown: external reference '{}' names missing block {}",
                reference.name, block_id.0
            )));
        }
        let block_name = self
            .block_metadata(block_id)
            .map(|metadata| metadata.name.clone())
            .unwrap_or_else(|| reference.name.clone());
        let prefixes: Vec<String> = {
            let mut prefixes = vec![block_name.clone()];
            if !prefixes.contains(&reference.name) {
                prefixes.push(reference.name.clone());
            }
            prefixes
        };
        // Every block this reference owns: the xref block itself plus each
        // namespaced definition the splice created (`<name>$0$<source name>`).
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
        // Xref metadata rows that disappear with this detach: the target plus
        // nested reference rows whose block lives inside the owned set. A second
        // direct reference claiming an owned block is malformed state: refuse.
        let mut xref_rows = vec![(reference.name.clone(), reference.clone())];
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
            if other.depth > 0 {
                xref_rows.push((other.name.clone(), other.clone()));
            } else {
                return Err(CadError::InvalidInput(format!(
                    "xref.detach_in_use: external reference '{}' also owns block {} of '{}'; \
                     two direct references share one block",
                    other.name, other_block.0, reference.name
                )));
            }
        }
        // Entities: every member of an owned block, plus every direct INSERT of
        // the target block in model/paper space. An INSERT of an owned block
        // inside another block definition means the xref is nested in a block
        // the host owns: refused. An INSERT of a *nested* owned block at top
        // level is not part of the direct attachment: refused as in use.
        let mut delete_entities: BTreeSet<EntityId> = BTreeSet::new();
        let mut instance_count = 0usize;
        for entity in self.entities.values() {
            let in_owned_block = matches!(
                &entity.space,
                SpaceId::Block(owner) if owned_blocks.contains(owner)
            );
            if in_owned_block {
                delete_entities.insert(entity.id);
                continue;
            }
            if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
                if !owned_blocks.contains(block) {
                    continue;
                }
                match &entity.space {
                    SpaceId::Block(_) => {
                        return Err(CadError::InvalidInput(format!(
                            "xref.detach_nested: external reference '{}' is inserted inside \
                             block definition space by entity {}; nested references are not \
                             detached from this drawing",
                            reference.name, entity.id.0
                        )));
                    }
                    _ => {
                        if *block == block_id {
                            delete_entities.insert(entity.id);
                            instance_count += 1;
                        } else {
                            return Err(CadError::InvalidInput(format!(
                                "xref.detach_in_use: entity {} references owned block {} outside \
                                 the detach cascade of '{}'",
                                entity.id.0, block.0, reference.name
                            )));
                        }
                    }
                }
            }
        }
        // A saved block member list is authoritative too: include any member the
        // space scan missed (the database invariant keeps them equal, so this is
        // a defensive union, never an invented delete).
        for id in &owned_blocks {
            if let Some(definition) = self.blocks.get(id) {
                for member in &definition.entities {
                    if self.entities.contains_key(member) {
                        delete_entities.insert(*member);
                    }
                }
            }
        }
        // Any entity that survives and references an owned block would dangle
        // after the block rows are deleted: refuse before touching anything.
        for entity in self.entities.values() {
            if delete_entities.contains(&entity.id) {
                continue;
            }
            if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
                if owned_blocks.contains(block) {
                    return Err(CadError::InvalidInput(format!(
                        "xref.detach_in_use: entity {} still references block {} owned by '{}'",
                        entity.id.0, block.0, reference.name
                    )));
                }
            }
        }
        // Locked layers refuse the whole detach (zero writes).
        for id in &delete_entities {
            if let Some(entity) = self.entities.get(id) {
                if self.layer_locked(entity.layer) {
                    let layer_name = self
                        .layers
                        .get(&entity.layer)
                        .map(|layer| layer.name.as_str())
                        .unwrap_or("<unknown>");
                    return Err(CadError::InvalidInput(format!(
                        "xref.detach_locked: detaching '{}' would delete entity {} on locked \
                         layer '{layer_name}'; unlock the layer first",
                        reference.name, entity.id.0
                    )));
                }
            }
        }
        // Xref-dependent layers owned by this reference: only rows whose name is
        // in this reference's namespace are candidates. A row still used by a
        // surviving entity or a layout viewport is shared and is kept. A locked
        // candidate refuses.
        let mut layer_rows = Vec::new();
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
            if attributes.locked {
                return Err(CadError::InvalidInput(format!(
                    "xref.detach_locked: detaching '{}' would delete the locked xref-dependent \
                     layer '{}'; unlock the layer first",
                    reference.name, layer.name
                )));
            }
            layer_rows.push((
                layer.id,
                LayerRow {
                    layer: layer.clone(),
                    attributes,
                },
            ));
        }
        let mut block_rows = Vec::new();
        for id in &owned_blocks {
            if let Some(row_definition) = self.blocks.get(id).cloned() {
                let metadata = self.block_metadata(*id).cloned();
                block_rows.push((
                    *id,
                    BlockRow {
                        definition: row_definition,
                        metadata,
                    },
                ));
            }
        }
        let mut entity_rows: Vec<(EntityId, DbEntity)> = delete_entities
            .iter()
            .filter_map(|id| self.entities.get(id).cloned().map(|entity| (*id, entity)))
            .collect();
        entity_rows.sort_by_key(|(id, _)| id.0);
        let mut xref_rows_sorted = xref_rows;
        xref_rows_sorted.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(XrefDetachPlan {
            reference,
            block_rows,
            entity_rows,
            layer_rows,
            xref_rows: xref_rows_sorted,
            instance_count,
        })
    }

    /// Plan one `-XREF UNLOAD <name>` without mutating the database.
    ///
    /// Unload keeps the reference row, every block it owns (`<name>` plus the
    /// namespaced `<name>$0$...` definitions), every xref-dependent layer and
    /// every member entity. Only the row status changes to `Unloaded`; the
    /// top-level `INSERT` instances that target the reference block become
    /// effectively hidden because a non-loaded reference is not displayed.
    ///
    /// All refusals are decided before any write:
    ///
    /// | code | meaning |
    /// | --- | --- |
    /// | `xref.unload_name_empty` | empty name |
    /// | `xref.unload_unknown` | no reference with that name |
    /// | `xref.unload_ambiguous` | several case-insensitive matches |
    /// | `xref.unload_already` | the reference is already `Unloaded` |
    /// | `xref.unload_nested` | `depth > 0`, or the reference is inserted inside a block definition / an owned block escapes the target block |
    /// | `xref.unload_in_use` | another direct reference owns the same block (ambiguous provenance) |
    /// | `xref.unload_locked` | the reference would hide content on a locked layer |
    pub fn plan_xref_unload(&self, name: &str) -> cad_domain::CadResult<XrefUnloadPlan> {
        use cad_domain::CadError;
        let reference = self.resolve_xref_named(name, "unload")?;
        if reference.depth > 0 {
            return Err(CadError::InvalidInput(format!(
                "xref.unload_nested: external reference '{}' is nested (depth {}); only a \
                 directly attached reference can be unloaded here",
                reference.name, reference.depth
            )));
        }
        if reference.status == ExternalReferenceStatus::Unloaded {
            return Err(CadError::InvalidInput(format!(
                "xref.unload_already: external reference '{}' is already unloaded; nothing was \
                 changed",
                reference.name
            )));
        }
        let mut instance_entities = Vec::new();
        if let Some(block_id) = reference.block {
            if !self.blocks.contains_key(&block_id) {
                return Err(CadError::Invariant(format!(
                    "xref.unload_block_missing: external reference '{}' names missing block {}",
                    reference.name, block_id.0
                )));
            }
            let block_name = self
                .block_metadata(block_id)
                .map(|metadata| metadata.name.clone())
                .unwrap_or_else(|| reference.name.clone());
            let mut prefixes = vec![block_name.clone()];
            if !prefixes.contains(&reference.name) {
                prefixes.push(reference.name.clone());
            }
            // The blocks this reference owns: the reference block itself plus
            // every namespaced definition the import splice created.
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
            // Two direct references claiming one owned block would make the
            // status-derived display rule ambiguous (which row decides the
            // INSERT's visibility?): refuse instead of guessing, exactly like
            // detach's shared-block refusal.
            for other in self.external_references.values() {
                if other.name == reference.name {
                    continue;
                }
                let Some(other_block) = other.block else {
                    continue;
                };
                if owned_blocks.contains(&other_block) && other.depth == 0 {
                    return Err(CadError::InvalidInput(format!(
                        "xref.unload_in_use: external reference '{}' also owns block {} of '{}'; \
                         two direct references share one block",
                        other.name, other_block.0, reference.name
                    )));
                }
            }
            // Classify every reference to the owned blocks. Members inside the
            // owned blocks are xref content: they stay and are hidden with the
            // outer INSERT. A direct top-level INSERT of the reference block is
            // an unload instance. Any other placement means the reference is
            // nested (or an owned block escapes the target block): refuse.
            for entity in self.entities.values() {
                if matches!(
                    &entity.space,
                    SpaceId::Block(owner) if owned_blocks.contains(owner)
                ) {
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
                            "xref.unload_nested: external reference '{}' is inserted inside \
                             block definition space by entity {}; nested references are not \
                             unloaded from this drawing",
                            reference.name, entity.id.0
                        )));
                    }
                    _ => {
                        if *block == block_id {
                            instance_entities.push(entity.id);
                        } else {
                            return Err(CadError::InvalidInput(format!(
                                "xref.unload_nested: entity {} references owned block {} of '{}' \
                                 outside the target reference block; nested references are not \
                                 unloaded from this drawing",
                                entity.id.0, block.0, reference.name
                            )));
                        }
                    }
                }
            }
            // Locked layers refuse the unload with zero writes: the INSERT
            // instances to hide, the owned block members whose display follows
            // the reference, and any locked xref-dependent layer in this
            // reference's namespace.
            let mut checked_entities: BTreeSet<EntityId> =
                instance_entities.iter().copied().collect();
            for id in &owned_blocks {
                if let Some(definition) = self.blocks.get(id) {
                    checked_entities.extend(definition.entities.iter().copied());
                }
            }
            for id in &checked_entities {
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
                    "xref.unload_locked: unloading '{}' would hide entity {} on locked layer \
                     '{layer_name}'; unlock the layer first",
                    reference.name, entity.id.0
                )));
            }
            for layer in self.layers.values() {
                let attributes: LayerAttributes = self.layer_attributes(layer.id);
                if !attributes.xref_dependent || !attributes.locked {
                    continue;
                }
                if !prefixes
                    .iter()
                    .any(|prefix| layer.name.starts_with(&format!("{prefix}|")))
                {
                    continue;
                }
                return Err(CadError::InvalidInput(format!(
                    "xref.unload_locked: unloading '{}' would hide content on the locked \
                     xref-dependent layer '{}'; unlock the layer first",
                    reference.name, layer.name
                )));
            }
        }
        instance_entities.sort_by_key(|id| id.0);
        let unloaded = ExternalReference {
            status: ExternalReferenceStatus::Unloaded,
            reason: None,
            ..reference.clone()
        };
        Ok(XrefUnloadPlan {
            reference,
            unloaded,
            instance_entities,
        })
    }
}
