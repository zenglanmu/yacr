//! Entity insertion into the database plus per-class capability accounting.
//!
//! Submodule of [`crate::entity`].

use super::*;

impl<'a> ImporterBuilder<'a> {
    pub(crate) fn push_entity(
        &mut self,
        entity: &EntityType,
        space: SpaceId,
        _layout: LayoutId,
    ) -> Option<EntityId> {
        if matches!(entity, EntityType::Block(_) | EntityType::BlockEnd(_)) {
            return None;
        }
        if self.entity_total >= self.request.limits.max_entities {
            self.dropped += 1;
            return None;
        }
        let common = entity.common();
        let class_name = entity_class_name(entity);
        let layer = self
            .layer_ids
            .get(&common.layer)
            .copied()
            .unwrap_or_else(|| self.layer_ids.get("0").copied().unwrap_or(LayerId(0)));

        let (geometry, mut completeness) = self.convert(entity, common);
        // An INSERT's `XCLIP` boundary lives in the OBJECTS-section
        // `ACAD_FILTER/SPATIAL_FILTER` chain, not in an entity group code, so it
        // is read here rather than in `convert`. A boundary that exists but
        // cannot be stored is refused by name and downgrades the entity to
        // `Partial`; the clip is never invented.
        let (clip, clip_gaps) = self.entity_clip(entity);
        // A TABLE cell names its FIELD object explicitly; the cached cell text
        // is kept as static text and the field content is reported here (the
        // table conversion itself is read-only and never evaluates a field).
        if let EntityType::Table(table) = entity {
            if let Some(field_completeness) = self.field_table_host(table) {
                completeness = completeness.combine(field_completeness);
            }
        }

        // Track the model-space extent as entities are imported so RAY/XLINE
        // construct lines can be clipped to it (a fixed viewport has no clip).
        if matches!(space, SpaceId::Model) {
            let mut accumulator = cad_geometry::BoundsAccumulator::new();
            if let Some((min, max)) = self.model_bounds {
                accumulator.union_point(min);
                accumulator.union_point(max);
            }
            accumulator.add_geometry(&geometry);
            if let Some(bounds) = accumulator.finish() {
                self.model_bounds = Some((bounds.min, bounds.max));
            }
        }

        // Render/pick are judged from the drawn result, not from parse success
        // (audit B20). An INSERT inherits the resolved status of its block; an
        // array INSERT is a Compound of Instances that all reference one block.
        let (mut render, mut pick) = display_support(&geometry);
        let insert_blocks = referenced_blocks(&geometry);
        for block in &insert_blocks {
            if let Some(status) = self.block_status.get(block) {
                render = weaker(render, *status);
                pick = weaker(pick, *status);
            } else {
                render = weaker(render, SupportStatus::Unverified);
                pick = weaker(pick, SupportStatus::Unverified);
            }
        }
        if let SpaceId::Block(block) = &space {
            self.block_members
                .entry(*block)
                .or_default()
                .push(BlockMember {
                    render,
                    insert_blocks: insert_blocks.clone(),
                });
        }
        if matches!(&space, SpaceId::Model) {
            self.model_render = weaker(self.model_render, render);
            if render == SupportStatus::Verified {
                self.model_drawable = true;
            } else {
                self.model_render_types.insert(class_name.clone());
            }
        }

        let entity_id = EntityId(self.next_entity);
        let object_id = ObjectId(self.next_object);
        self.next_entity += 1;
        self.next_object += 1;
        self.entity_total += 1;
        self.entity_by_handle
            .insert(common.handle.value(), entity_id);
        // A TEXT/MTEXT/ATTDEF field host drafted during `convert` now gets the
        // real entity id and is installed into the database's field table.
        if let Some((mut row, pending)) = self.pending_field_rows.remove(&common.handle.value()) {
            row.entity = entity_id;
            if row.validate_structure().is_ok() {
                self.install_field_row(row, pending);
            }
        }
        // A TABLE cell field row drafted in `field_table_host` gets the
        // imported table entity id; the row already names its cell.
        if let Some(rows) = self.pending_cell_field_rows.remove(&common.handle.value()) {
            for (mut row, pending) in rows {
                row.entity = entity_id;
                if row.validate_structure().is_ok() {
                    self.install_field_row(row, pending);
                }
            }
        }
        // An INSERT's ATTRIB fields were drafted against their source handles;
        // the row lives on the INSERT at the attribute's index. An array insert
        // shares one attribute list, so the first instance's index is the
        // address every instance cell carries.
        let attribute_sources: Vec<Option<String>> = match &geometry {
            SemanticGeometry::Insert { attributes, .. } => attributes
                .iter()
                .map(|attribute| attribute.source_handle.clone())
                .collect(),
            SemanticGeometry::Compound(parts) => parts
                .iter()
                .find_map(|part| match part {
                    SemanticGeometry::Insert { attributes, .. } => Some(
                        attributes
                            .iter()
                            .map(|attribute| attribute.source_handle.clone())
                            .collect(),
                    ),
                    _ => None,
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        for (index, source) in attribute_sources.iter().enumerate() {
            let Some(source) = source else { continue };
            let Ok(handle_value) = u64::from_str_radix(source, 16) else {
                continue;
            };
            if let Some((row, pending)) = self.pending_field_rows.remove(&handle_value) {
                let mut row = row.with_host(cad_domain::FieldHostKind::Attribute { index });
                row.entity = entity_id;
                if row.validate_structure().is_ok() {
                    self.install_field_row(row, pending);
                }
            }
        }

        if !insert_blocks.is_empty() {
            self.insert_chains.push(InsertChain {
                object: object_id,
                class_name: class_name.clone(),
                space: space.clone(),
                insert_blocks: insert_blocks.clone(),
            });
        }

        // Every clip gap is a real loss on this entity, so it downgrades the
        // verdict to `Partial`. The one model-wide gap (the source's clip mode)
        // is reported once per import instead of once per clipped reference.
        for (code, message) in clip_gaps {
            if code == xclip::xclip_reason::MODE && !self.reported_reasons.insert(message.clone()) {
                continue;
            }
            completeness = completeness
                .clone()
                .combine(Completeness::Partial(vec![message.clone()]));
            self.diagnostics.push(Diagnostic {
                object: Some(object_id),
                code: code.to_string(),
                message,
            });
        }

        self.note_capability(&class_name, &geometry, &completeness, render, pick);

        // Colour, lineweight, linetype and transparency are **not** resolved
        // here: `ByLayer` is preserved symbolically and the representation reads
        // the owning layer's row from the layer table at draw time, so editing a
        // layer's colour/lineweight/linetype/opacity takes effect on the next
        // expansion without touching an entity row. `ByBlock` stays symbolic for
        // INSERT expansion, and a concrete entity value stays `Explicit`
        // byte-identically (audit F14 / §2.1.3).
        // An explicit entity linetype is looked up in the drawing's table; a
        // missing name is reported, never silently turned into dashes. R13/R14
        // entities may carry only a handle, so fall back to the table's handle
        // index when the name is absent.
        let handle_name = common
            .linetype_handle
            .filter(|h| !h.is_null())
            .and_then(|h| self.linetype_names_by_handle.get(&h.value()).cloned());
        let source_linetype: String = if is_bylayer_linetype(&common.linetype) {
            match handle_name {
                Some(name) => name,
                None => common.linetype.clone(),
            }
        } else {
            common.linetype.clone()
        };
        let named_key = source_linetype.trim().to_ascii_lowercase();
        let named_pattern =
            if is_bylayer_linetype(&source_linetype) || is_byblock_linetype(&source_linetype) {
                None
            } else {
                self.linetype_patterns.get(&named_key).cloned()
            };
        if !named_key.is_empty()
            && !is_bylayer_linetype(&source_linetype)
            && !is_byblock_linetype(&source_linetype)
            && named_pattern.is_none()
        {
            self.diagnostics.push(Diagnostic {
                object: Some(object_id),
                code: "import.linetype_unknown".into(),
                message: format!(
                    "linetype '{}' is not in the drawing's linetype table; line drawn continuous",
                    source_linetype
                ),
            });
        }
        let resolved_linetype =
            resolve_entity_linetype(&source_linetype, common.linetype_scale, named_pattern);
        // A `ByLayer` entity whose layer names a non-continuous linetype that is
        // missing from the table cannot resolve; report rather than silently
        // drawing the layer solid (the representation then draws it continuous
        // and flags the fragment unresolved).
        if is_bylayer_linetype(&source_linetype) {
            if let Some(layer_name) = self.layer_linetypes.get(&layer) {
                let key = layer_name.trim().to_ascii_lowercase();
                if !key.is_empty()
                    && !is_continuous_linetype(layer_name)
                    && !self.linetype_patterns.contains_key(&key)
                {
                    self.diagnostics.push(Diagnostic {
                        object: Some(object_id),
                        code: "import.linetype_unknown".into(),
                        message: format!(
                            "layer linetype '{}' is not in the drawing's linetype table; line drawn continuous",
                            layer_name
                        ),
                    });
                }
            }
        }
        // A complex linetype still dashes by its segment lengths, but its
        // shape/text glyphs are not drawn; report the omission.
        let effective_key = if is_bylayer_linetype(&source_linetype) {
            self.layer_linetypes
                .get(&layer)
                .map(|n| n.trim().to_ascii_lowercase())
        } else if is_byblock_linetype(&source_linetype) {
            None
        } else {
            Some(named_key)
        };
        if let Some(key) = &effective_key {
            if self.complex_linetypes.contains(key) {
                self.diagnostics.push(Diagnostic {
                    object: Some(object_id),
                    code: "import.linetype_complex".into(),
                    message: format!(
                        "linetype '{key}' has shape/text elements; only its dash segments are drawn"
                    ),
                });
            }
        }
        let (annotative, annotative_reason) =
            annotative_attributes(self.acad, entity, &self.scale_names);
        if let Some(reason) = annotative_reason {
            self.diagnostics.push(Diagnostic {
                object: Some(object_id),
                code: "annotative.context_unsupported".into(),
                message: reason,
            });
        }
        let attributes = EntityRenderAttributes {
            clip,
            transparency: resolve_entity_transparency(common.transparency),
            color: resolve_entity_color(common.color),
            lineweight: resolve_entity_lineweight(common.line_weight),
            linetype: resolved_linetype,
            // The entity's own group `48` is stored for every provenance, so a
            // symbolic `ByLayer`/`ByBlock` keeps the factor an explicit variant
            // carries inside itself. Same sanitiser as the explicit path.
            linetype_scale: sanitize_linetype_scale(common.linetype_scale),
            geometry_source: if proxy_geometry_allowed(entity) {
                GeometrySource::ProxyCache
            } else {
                GeometrySource::Analytic
            },
            annotative,
            // AutoCAD has no soften model; an imported entity starts hard.
            soften: None,
            // AutoCAD construction geometry is not modelled on import.
            construction: false,
        };

        // The retained construct record belongs to the finite display `Line`
        // reduction only; a degenerate/outside-bounds construct line is already
        // an `Opaque` row with a named `Partial` reason and gets no record.
        let attach_construct = matches!(&geometry, SemanticGeometry::Line { .. });
        let record = DbEntity {
            object: DbObject {
                id: object_id,
                type_key: class_name.clone(),
                revision: Revision(0),
                source_handle: Some(format!("{:X}", common.handle.value())),
            },
            id: entity_id,
            layer,
            space,
            geometry,
            draw_order: self.entity_total as i64,
        };
        if let Err(e) = self.builder.insert_entity(record) {
            self.diagnostics.push(Diagnostic {
                object: Some(object_id),
                code: "import.insert_failed".into(),
                message: e.to_string(),
            });
            return None;
        }
        // Retained XLINE/RAY semantics: the finite clipped `Line` row is still
        // the display/pick/measure geometry, and the source base point, unit
        // direction and ray flag are stored beside it so the `.ymodel` (minor
        // 132) and the DXF/DWG export can write the construct line again.
        let construct = if attach_construct {
            crate::construct_line::source_construct_record(entity)
        } else {
            None
        };
        if let Some(construct) = construct {
            if let Err(e) = self.builder.set_entity_construct_line(entity_id, construct) {
                self.diagnostics.push(Diagnostic {
                    object: Some(object_id),
                    code: "import.construct_line_failed".into(),
                    message: e.to_string(),
                });
            }
        }
        if let Err(e) = self
            .builder
            .set_entity_render_attributes(entity_id, attributes)
        {
            // The entity was just inserted, so this cannot fail today; report
            // rather than pretend the transparency was recorded.
            self.diagnostics.push(Diagnostic {
                object: Some(object_id),
                code: "import.render_attributes_failed".into(),
                message: e.to_string(),
            });
        }
        Some(entity_id)
    }

    pub(crate) fn note_capability(
        &mut self,
        class_name: &str,
        geometry: &SemanticGeometry,
        completeness: &Completeness,
        render: SupportStatus,
        pick: SupportStatus,
    ) {
        let semantic = match completeness {
            Completeness::Complete => SupportStatus::Verified,
            Completeness::Partial(_) => SupportStatus::Partial,
            Completeness::Missing(_) => SupportStatus::Unsupported,
            Completeness::Unverified => SupportStatus::Unverified,
        };
        let measure = match geometry {
            SemanticGeometry::Mesh(_)
            | SemanticGeometry::Opaque { .. }
            | SemanticGeometry::Text { .. } => SupportStatus::Unsupported,
            // An attribute definition is an annotation, not a MEASURE target.
            SemanticGeometry::AttributeDefinition(_) => SupportStatus::Unsupported,
            // A 3D body is a derived display cache, not a MEASURE target: body
            // measurement is not implemented, so a drawable body must not claim
            // the completeness-derived status.
            SemanticGeometry::Body3d(_) => SupportStatus::Unsupported,
            // A dimension is not a MEASURE target (ADR 0017 A.8); reporting it
            // as measurable would be a silent over-claim.
            SemanticGeometry::Dimension(_) => SupportStatus::Unsupported,
            // A hatch has no MEASURE target either: area/loop measurement is not
            // implemented, so claiming the completeness-derived status would
            // over-claim (ADR 0018 E).
            SemanticGeometry::Hatch(_) => SupportStatus::Unsupported,
            // A multileader has no MEASURE target: it is an annotation, not a
            // measurable curve (ADR 0019 decision G).
            SemanticGeometry::MultiLeader(_) => SupportStatus::Unsupported,
            // A table has no MEASURE target: it is an annotation grid, not a
            // measurable curve.
            SemanticGeometry::Table(_) => SupportStatus::Unsupported,
            _ => semantic,
        };
        let entry = self
            .capabilities
            .entry(class_name.to_string())
            .or_insert(EntityCapability {
                type_key: class_name.to_string(),
                read: SupportStatus::Verified,
                semantic,
                render,
                pick,
                measure,
            });
        // Keep the weakest status observed for the class.
        entry.semantic = weaker(entry.semantic, semantic);
        entry.render = weaker(entry.render, render);
        entry.pick = weaker(entry.pick, pick);
        entry.measure = weaker(entry.measure, measure);
    }
}
