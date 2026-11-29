#![allow(unused_imports, unused_macros)]
use super::*;

impl Mapper<'_> {
    pub(crate) fn resolve_style(
        &mut self,
        entity: &Entity,
        inherit: &Inherit,
    ) -> CadResult<Resolved> {
        let layer_name = entity.layer.clone().or_else(|| inherit.layer_name.clone());
        let layer = self.layer_id(layer_name.as_deref())?;
        let layer_name = self
            .layer_names
            .get(&layer)
            .cloned()
            .unwrap_or_else(|| "0".to_string());
        let color = match entity.color {
            KitColor::ByLayer => inherit.color,
            KitColor::ByBlock => EntityColor::ByBlock,
            // The DGN reader resolves its palette to `Rgb`; an ACI index here
            // has no ACI->sRGB table in this crate, so it stays symbolic
            // instead of inventing a colour.
            KitColor::Aci { .. } => EntityColor::ByLayer,
            KitColor::Rgb { r, g, b } => EntityColor::Explicit([r, g, b]),
        };
        let linetype = match &entity.linetype {
            None => inherit.linetype.clone(),
            Some(name) if name.eq_ignore_ascii_case("bylayer") => inherit.linetype.clone(),
            Some(name) if name.eq_ignore_ascii_case("byblock") => LinetypeChoice::ByBlock,
            Some(name) => LinetypeChoice::Named(name.clone()),
        };
        let lineweight = match entity.lineweight {
            KitLineweight::ByLayer => inherit.lineweight,
            KitLineweight::ByBlock => EntityLineWeight::ByBlock,
            KitLineweight::Default => EntityLineWeight::Default,
            KitLineweight::Millimeters(value) if value.is_finite() && value >= 0.0 => {
                EntityLineWeight::Explicit(value as f32)
            }
            KitLineweight::Millimeters(_) => EntityLineWeight::Default,
        };
        Ok(Resolved {
            layer,
            layer_name,
            color,
            linetype,
            lineweight,
            visible: entity.visible && inherit.visible,
        })
    }

    pub(crate) fn map_one(
        &mut self,
        entity: &Entity,
        space: &SpaceId,
        inherit: &Inherit,
    ) -> CadResult<Option<EntityId>> {
        if self.inserted >= self.max_entities {
            return Err(CadError::InvalidInput(format!(
                "{ENTITY_LIMIT}: the DGN file has more drawable entities than the {} entity \
                 import limit",
                self.max_entities
            )));
        }
        let object = ObjectId(self.next_object);
        self.next_object += 1;
        let resolved = self.resolve_style(entity, inherit)?;
        let Some(mapped) = self.geometry(entity, &resolved, object)? else {
            // No row exists, so the element's tags have nowhere to live.
            self.tags += entity.attributes.len();
            return Ok(None);
        };
        if let Err(error) = validate_geometry(&mapped.geometry) {
            self.rejected += 1;
            self.tags += entity.attributes.len();
            self.note(
                GEOMETRY_REJECTED,
                format!(
                    "{} was skipped: cad-db refused its geometry ({error})",
                    mapped.type_key
                ),
                Some(object),
            );
            return Ok(None);
        }

        // `ObjectId` and `EntityId` share the numeric value by contract.
        let id = EntityId(object.0);
        let linetype = self.render_linetype(&resolved.linetype);
        let attributes = EntityRenderAttributes {
            clip: None,
            color: resolved.color,
            lineweight: resolved.lineweight,
            linetype,
            linetype_scale: 1.0,
            ..Default::default()
        };
        let type_key = mapped.type_key;
        self.builder.insert_entity(DbEntity {
            object: DbObject {
                id: object,
                type_key: type_key.to_string(),
                revision: Revision(0),
                source_handle: entity.id.map(|id| format!("{id:X}")),
            },
            id,
            layer: resolved.layer,
            space: space.clone(),
            geometry: mapped.geometry,
            draw_order: self.draw_order,
        })?;
        self.builder.set_entity_render_attributes(id, attributes)?;
        // Tags only exist as BIM property sets in `cad-db` (ADR-0042 D9); the
        // row is inserted first because `set_entity_bim` requires it.
        self.attach_bim(entity, id)?;
        self.draw_order += 1;
        self.inserted += 1;
        if !resolved.visible {
            self.hidden.push(id);
        }
        let partial = self.kinds.entry(type_key).or_insert(false);
        *partial |= mapped.partial;
        Ok(Some(id))
    }

    fn render_linetype(&mut self, choice: &LinetypeChoice) -> EntityLineType {
        match choice {
            LinetypeChoice::ByLayer => EntityLineType::ByLayer,
            LinetypeChoice::ByBlock => EntityLineType::ByBlock,
            LinetypeChoice::Named(name) => {
                let key = name.to_ascii_lowercase();
                match self.linetype_patterns.get(&key) {
                    Some(pattern) => EntityLineType::Explicit {
                        name: name.clone(),
                        pattern: pattern.clone(),
                        scale: 1.0,
                    },
                    None => {
                        self.unknown_linetypes.insert(name.clone());
                        EntityLineType::Explicit {
                            name: name.clone(),
                            pattern: LinetypePattern::continuous(),
                            scale: 1.0,
                        }
                    }
                }
            }
        }
    }
}
