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

                construct_line: None,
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
