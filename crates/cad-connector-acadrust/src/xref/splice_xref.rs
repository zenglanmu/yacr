#![allow(unused_imports, unused_macros)]
use super::*;

impl<'a> ImporterBuilder<'a> {
    /// Merge one successfully parsed referenced database into the host builder.
    ///
    /// The caller has already charged the bytes and detected cycles. This method
    /// never reads the source again.
    pub(crate) fn splice_xref(
        &mut self,
        host_block: BlockId,
        info: &XrefBlock,
        drawing: &ImportedDrawing,
    ) -> CadResult<()> {
        let prefix = info.name.clone();
        // Mark the host attachment loaded before computing member statuses, so
        // nothing treats it as a pending/missing placeholder.
        self.xref_pending.remove(&host_block);
        self.xref_block_status
            .insert(host_block, ExternalReferenceStatus::Loaded);

        // ---- Layers -------------------------------------------------------
        // The host drawing's VISRETAIN header value decides whether an existing
        // host row for an xref-dependent layer keeps its overrides (1) or is
        // replaced by the referenced layer's attributes (0). The row id and
        // name always stay the host's, so existing host entity references and
        // viewport layer overrides are never invalidated.
        let visretain = self.acad.header.retain_xref_visibility;
        // `VISRETAINMODE` is a user preference carried by the open-time xref
        // policy: when `VISRETAIN` keeps overrides, each set bit reloads that
        // one property from the referenced layer (initial `0` keeps everything).
        let visretain_mode = self
            .request
            .xref
            .as_ref()
            .map_or(0, |options| options.visretain_mode);
        // `XREFOVERRIDE` is carried by the same open-time xref policy (initial
        // false). When true, every entity spliced from this referenced drawing
        // gets its visual properties treated as ByLayer below; the xref layer
        // rows themselves are untouched.
        let xref_override = self
            .request
            .xref
            .as_ref()
            .is_some_and(|options| options.xref_override);
        let mut layer_map: HashMap<LayerId, LayerId> = HashMap::new();
        for layer in drawing.database.layers() {
            let target = xref_layer_target_name(&prefix, &layer.name);
            let id = if let Some(id) = self.xref_layer_names.get(&target).copied() {
                if !visretain {
                    // VISRETAIN=0: replace the host xref-dependent row's
                    // attributes and visibility with the referenced layer's
                    // while keeping the row id and name.
                    let mut attributes = drawing.database.layer_attributes(layer.id);
                    attributes.xref_dependent = true;
                    self.builder.insert_layer(Layer {
                        id,
                        name: target.clone(),
                        visible: layer.visible,
                    })?;
                    self.builder.set_layer_attributes(id, attributes)?;
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.xref_layer_replaced".into(),
                        message: format!(
                            "xref '{prefix}' layer '{}': VISRETAIN is 0, so the referenced \
                             layer's attributes replace the host override on xref-dependent \
                             layer '{target}' (layer id {} is kept)",
                            layer.name, id.0
                        ),
                    });
                } else if visretain_mode != 0 {
                    // VISRETAIN=1 + selected VISRETAINMODE bits: reload only the
                    // selected properties, keep the rest of the host override,
                    // and preserve the host row id and name.
                    let Some(existing) = self.builder.layer(id).cloned() else {
                        return Err(CadError::Invariant(format!(
                            "xref '{prefix}' layer '{target}' ({id:?}) is recorded as a host \
                             xref-dependent row but is missing from the layer table"
                        )));
                    };
                    let host_attributes = self.builder.layer_attributes(id).unwrap_or_default();
                    let source_attributes = drawing.database.layer_attributes(layer.id);
                    let (attributes, visible) = cad_db::merge_xref_layer_attributes(
                        &host_attributes,
                        existing.visible,
                        &source_attributes,
                        visretain_mode,
                    );
                    if attributes != host_attributes || visible != existing.visible {
                        self.builder.insert_layer(Layer {
                            id,
                            name: target.clone(),
                            visible,
                        })?;
                        self.builder.set_layer_attributes(id, attributes)?;
                    }
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.xref_layer_reloaded".into(),
                        message: format!(
                            "xref '{prefix}' layer '{}': VISRETAIN is 1 and VISRETAINMODE is \
                             {visretain_mode}, so the selected properties are reloaded from the \
                             referenced layer while unselected properties keep the host values on \
                             xref-dependent layer '{target}' (layer id {} is kept)",
                            layer.name, id.0
                        ),
                    });
                } else {
                    // VISRETAIN=1 (or the default): keep the host row exactly
                    // as it is and only remap the referenced entity onto it.
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.xref_layer_collision".into(),
                        message: format!(
                            "xref '{prefix}' layer '{}' reuses the existing xref-dependent layer \
                             '{target}'; the host layer attributes win",
                            layer.name
                        ),
                    });
                }
                id
            } else if let Some(id) = self.layer_ids.get(&target).copied() {
                // A non-xref-dependent host row already owns the exact target
                // name. Reusing it is the only way to avoid two rows with one
                // name; the host attributes win, which is a declared override,
                // not a silent merge, so say so.
                self.xref_layer_names.insert(target.clone(), id);
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.xref_layer_collision".into(),
                    message: format!(
                        "xref '{prefix}' layer '{}' reuses the existing host layer \
                         '{target}'; the host layer attributes win",
                        layer.name
                    ),
                });
                id
            } else {
                let id = LayerId(self.next_layer);
                self.next_layer += 1;
                self.builder.insert_layer(Layer {
                    id,
                    name: target.clone(),
                    visible: layer.visible,
                })?;
                let mut attributes = drawing.database.layer_attributes(layer.id);
                attributes.xref_dependent = true;
                self.builder.set_layer_attributes(id, attributes)?;
                self.xref_layer_names.insert(target, id);
                id
            };
            layer_map.insert(layer.id, id);
        }

        // ---- Blocks -------------------------------------------------------
        // Namespace every referenced definition (including anonymous blocks)
        // and allocate fresh host ids. Nothing reuses a referenced id.
        let mut block_map: HashMap<BlockId, BlockId> = HashMap::new();
        let mut block_names: HashMap<BlockId, String> = HashMap::new();
        for block in drawing.database.blocks() {
            let name = source_block_name(&drawing.database, block.id);
            let target = xref_block_target_name(&prefix, &name);
            let id = BlockId(self.next_block);
            self.next_block += 1;
            block_map.insert(block.id, id);
            block_names.insert(id, target);
        }

        // Nested xref statuses: seed the status maps *before* member entities
        // are classified so an INSERT that reaches a missing nested reference
        // already inherits the loss.
        for reference in drawing.database.external_references() {
            let Some(old_block) = reference.block else {
                continue;
            };
            let Some(new_block) = block_map.get(&old_block).copied() else {
                continue;
            };
            if !reference.status.is_loaded() {
                self.xref_block_status.insert(new_block, reference.status);
                self.block_status
                    .insert(new_block, xref_support_status(reference.status));
                self.xref_causes.insert(
                    new_block,
                    XrefCause {
                        name: reference.name.clone(),
                        path: reference.raw_path.clone(),
                        status: reference.status,
                    },
                );
            }
            let name = block_names
                .get(&new_block)
                .cloned()
                .unwrap_or_else(|| xref_block_target_name(&prefix, &reference.name));
            self.record_spliced_reference(
                name,
                reference.raw_path.clone(),
                reference.resolved_path.clone(),
                new_block,
                reference.overlay,
                reference.depth as usize,
                reference.status,
                reference.reason.clone(),
            )?;
        }

        // ---- Entities -----------------------------------------------------
        let mut entity_map: HashMap<EntityId, EntityId> = HashMap::new();
        let mut members: HashMap<BlockId, Vec<EntityId>> = HashMap::new();
        let mut paper_skipped = 0usize;
        let mut block_member_dropped = 0usize;
        let mut unmapped_blocks: Vec<BlockId> = Vec::new();
        for entity in drawing.database.entities() {
            let target_block = match entity.space {
                SpaceId::Model => host_block,
                SpaceId::Block(old) => match block_map.get(&old).copied() {
                    Some(block) => block,
                    None => {
                        // No mapped definition; nothing may dangle into it, but
                        // the loss is counted instead of silently dropping it.
                        block_member_dropped += 1;
                        continue;
                    }
                },
                // An xref is model content: paper-space sheets are not merged.
                SpaceId::Paper(_) => {
                    paper_skipped += 1;
                    continue;
                }
            };
            // Referenced content is untrusted like the host drawing: it counts
            // against the same entity budget as source entities.
            if self.entity_total >= self.request.limits.max_entities {
                self.dropped += 1;
                continue;
            }
            let old_id = entity.id;
            let new_id = EntityId(self.next_entity);
            let new_object = ObjectId(self.next_object);
            self.next_entity += 1;
            self.next_object += 1;
            entity_map.insert(old_id, new_id);
            let layer = layer_map
                .get(&entity.layer)
                .copied()
                .unwrap_or_else(|| self.host_layer_zero());
            let geometry = remap_geometry(&entity.geometry, &block_map, &mut unmapped_blocks);
            let geometry_support = display_support(&geometry);
            let insert_blocks = referenced_blocks(&geometry);
            self.builder.insert_entity(DbEntity {
                object: DbObject {
                    id: new_object,
                    type_key: entity.object.type_key.clone(),
                    revision: entity.object.revision,
                    source_handle: entity.object.source_handle.clone(),
                },
                id: new_id,
                layer,
                space: SpaceId::Block(target_block),
                geometry,
                draw_order: entity.draw_order,
            })?;
            let mut attributes = drawing.database.entity_render_attributes(old_id);
            cad_db::apply_xref_override(&mut attributes, xref_override);
            self.builder
                .set_entity_render_attributes(new_id, attributes)?;
            let mut render = geometry_support.0;
            let mut pick = geometry_support.1;
            for block in &insert_blocks {
                let status = self
                    .block_status
                    .get(block)
                    .copied()
                    .unwrap_or(SupportStatus::Unverified);
                render = weaker(render, status);
                pick = weaker(pick, status);
            }
            self.block_members
                .entry(target_block)
                .or_default()
                .push(BlockMember {
                    render,
                    insert_blocks: insert_blocks.clone(),
                });
            // The reference list is kept in `block_members` for the status
            // fixpoint; spliced entities are not host entities, so no
            // report/capability row exists to reclassify here.
            members.entry(target_block).or_default().push(new_id);
            self.entity_total += 1;
        }
        if paper_skipped > 0 {
            self.push_xref_diagnostic(
                "import.xref_paper_skipped",
                info,
                &format!(
                    "{paper_skipped} paper-space entities were not merged (an xref is model content)"
                ),
            );
        }
        if block_member_dropped > 0 {
            self.push_xref_diagnostic(
                "import.xref_block_member_dropped",
                info,
                &format!(
                    "{block_member_dropped} block-space entities had no mapped block definition and were dropped"
                ),
            );
        }
        for old in unmapped_blocks {
            let name = source_block_name(&drawing.database, old);
            self.push_xref_diagnostic(
                "import.xref_block_unmapped",
                info,
                &format!(
                    "referenced block '{name}' ({old:?}) has no host mapping; replaced with the unmapped sentinel"
                ),
            );
        }

        // ---- Block definitions -------------------------------------------
        for (old_block, new_block) in &block_map {
            let block_members = members.remove(new_block).unwrap_or_default();
            let visibility = drawing
                .database
                .block_dynamic_visibility(*old_block)
                .map(|visibility| remap_visibility(visibility, &entity_map));
            self.builder.insert_block(BlockDefinition {
                id: *new_block,
                entities: block_members.clone(),
                dynamic_visibility: visibility,
            })?;
            self.block_entities.insert(*new_block, block_members);
            // An empty referenced block still gets a status entry so a nested
            // INSERT that reaches it is not silently considered unknown.
            self.block_members.entry(*new_block).or_default();
            if let Some(name) = block_names.get(new_block) {
                let base = drawing
                    .database
                    .block_base_point(*old_block)
                    .unwrap_or_default();
                self.builder.set_block_metadata(*new_block, name, base)?;
            }
        }

        // The host xref block keeps its own name/base metadata and receives
        // the merged member list. Existing members (normally none for a source
        // xref block) are preserved rather than dropped.
        let mut merged = self.block_entities.remove(&host_block).unwrap_or_default();
        merged.extend(members.remove(&host_block).unwrap_or_default());
        self.builder.insert_block(BlockDefinition {
            id: host_block,
            entities: merged.clone(),
            dynamic_visibility: None,
        })?;
        self.block_entities.insert(host_block, merged);

        // Propagate stable xref diagnostics from the nested import. Object ids
        // are from another database, so they are deliberately dropped rather
        // than remapped into a misleading host id.
        for diagnostic in &drawing.report.diagnostics {
            if diagnostic.code.starts_with("import.xref") {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: diagnostic.code.clone(),
                    message: diagnostic.message.clone(),
                });
            }
        }

        Ok(())
    }

    /// Apply the final block-status fixpoint to every INSERT-bearing entity.
    ///
    /// Entity classification (and the pre-fixpoint capability/render snapshot)
    /// runs before [`ImporterBuilder::resolve_xrefs`]. A pending xref therefore
    /// looks like an ordinary empty block at that point. This pass folds the
    /// terminal status into the report, capabilities and model render chain:
    ///
    /// * every recorded entity whose block chain reaches a non-loaded xref is
    ///   weakened by both the cause's support status and the resolved block
    ///   status (so a nested unresolved reference weakens its host INSERT);
    /// * the entity's capability row is weakened (never left `Verified`);
    /// * model-space losses weaken `model_render` and enter its type list;
    /// * one stable `import.xref_insert_missing` names the xref, status and path.
    pub(crate) fn reclassify_xref_inserts(&mut self) {
        // Host xref blocks: their terminal status is now known. Nested causes
        // were registered by `splice_xref`; `or_insert` keeps the first cause.
        let host_causes: Vec<(BlockId, XrefCause)> = self
            .xref_blocks
            .iter()
            .filter_map(|(id, info)| {
                let status = self.xref_block_status.get(id).copied()?;
                (!status.is_loaded()).then(|| {
                    (
                        *id,
                        XrefCause {
                            name: info.name.clone(),
                            path: info.raw_path.clone(),
                            status,
                        },
                    )
                })
            })
            .collect();
        for (id, cause) in host_causes {
            self.xref_causes.entry(id).or_insert(cause);
        }

        let chains = std::mem::take(&mut self.insert_chains);
        for chain in chains {
            let mut status = SupportStatus::Verified;
            let mut cause = None;
            for block in &chain.insert_blocks {
                status = weaker(
                    status,
                    self.block_status
                        .get(block)
                        .copied()
                        .unwrap_or(SupportStatus::Unverified),
                );
                if cause.is_none() {
                    cause = self.xref_cause_for_block(*block, &mut BTreeSet::new());
                }
            }
            let Some(cause) = cause else {
                continue;
            };
            let status = weaker(status, xref_support_status(cause.status));
            if status == SupportStatus::Verified {
                continue;
            }
            if let Some(entry) = self.capabilities.get_mut(&chain.class_name) {
                entry.semantic = weaker(entry.semantic, status);
                entry.render = weaker(entry.render, status);
                entry.pick = weaker(entry.pick, status);
                entry.measure = weaker(entry.measure, status);
            }
            if matches!(chain.space, SpaceId::Model) {
                self.model_render = weaker(self.model_render, status);
                self.model_render_types.insert(chain.class_name.clone());
            }
            self.diagnostics.push(Diagnostic {
                object: Some(chain.object),
                code: "import.xref_insert_missing".into(),
                message: format!(
                    "INSERT reaches unresolved xref '{}' ({}): {}",
                    cause.name,
                    if cause.path.is_empty() {
                        "no path"
                    } else {
                        cause.path.as_str()
                    },
                    cause.status.as_str()
                ),
            });
        }
    }

    /// Find the first non-loaded xref reachable from `block`, following nested
    /// block members. Cycles terminate through `visited`.
    fn xref_cause_for_block(
        &self,
        block: BlockId,
        visited: &mut BTreeSet<BlockId>,
    ) -> Option<XrefCause> {
        if !visited.insert(block) {
            return None;
        }
        if let Some(cause) = self.xref_causes.get(&block) {
            return Some(cause.clone());
        }
        for member in self.block_members.get(&block).into_iter().flatten() {
            for child in &member.insert_blocks {
                if let Some(cause) = self.xref_cause_for_block(*child, visited) {
                    return Some(cause);
                }
            }
        }
        None
    }

    fn host_layer_zero(&self) -> LayerId {
        self.layer_ids.get("0").copied().unwrap_or(LayerId(0))
    }
}
