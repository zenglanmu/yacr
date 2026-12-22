#![allow(unused_imports, unused_macros)]
use super::*;

/// Validate the whole linetype batch.
///
/// Returns the ids of the rows that stay in the table (creates/renames); a
/// `None` row is a delete and is validated against the same in-use rules
/// [`DrawingDatabase::ensure_linetype_deletable`] states for a caller. Every
/// refusal happens before the first mutation: the table, the layer rows, the
/// entity attributes and the revision are untouched.
pub(crate) fn validate_linetype_batch(
    db: &DrawingDatabase,
    rows: &[(LinetypeId, Option<LineType>)],
    layer_changes: &[(cad_domain::LayerId, Option<crate::drawing::LayerRow>)],
    entity_changes: &[(cad_domain::EntityId, Option<crate::entity::DbEntity>)],
) -> CadResult<BTreeSet<LinetypeId>> {
    let mut seen = BTreeSet::new();
    let mut staged = BTreeSet::new();
    let mut deleted = BTreeSet::new();
    for (id, change) in rows {
        if !seen.insert(*id) {
            return Err(CadError::Invariant(format!(
                "transaction modifies linetype {id:?} twice"
            )));
        }
        let Some(row) = change else {
            // Delete: the row must exist, must not be the drawing default and must
            // have no surviving name reference — the exact rules the public
            // `delete_linetype` predicate states for the user.
            let stored = db.linetypes.get(id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "linetype.unknown_id: cannot delete linetype {id:?}; it does not exist"
                ))
            })?;
            if stored
                .name
                .trim()
                .eq_ignore_ascii_case(DEFAULT_LINETYPE_NAME)
            {
                return Err(CadError::InvalidInput(format!(
                    "linetype.continuous_undeletable: linetype '{DEFAULT_LINETYPE_NAME}' is the \
                     drawing's default linetype and the implicit value of every layer row with no \
                     stored attributes, so it cannot be deleted"
                )));
            }
            // In-use is judged against the **post-batch** layer/entity view:
            // one disposed batch may delete a copied layer and member entities
            // together with the linetype they referenced, and undo must not be
            // refused because the pre-batch rows still name it.
            let mut layers = 0usize;
            for (layer_id, _) in db.layers.iter() {
                let linetype_name: Option<&str> = match layer_changes
                    .iter()
                    .find(|(changed, _)| changed == layer_id)
                {
                    Some((_, None)) => continue,
                    Some((_, Some(row))) => Some(row.attributes.linetype.as_str()),
                    None => db
                        .layer_attributes
                        .get(layer_id)
                        .map(|row| row.linetype.as_str()),
                };
                let linetype_name = linetype_name.unwrap_or("Continuous");
                if linetype_name.eq_ignore_ascii_case(stored.name.trim()) {
                    layers += 1;
                }
            }
            let removed_entities: BTreeSet<cad_domain::EntityId> = entity_changes
                .iter()
                .filter_map(|(id, change)| change.is_none().then_some(*id))
                .collect();
            let entities = db
                .render_attributes
                .iter()
                .filter(|(id, _)| !removed_entities.contains(id))
                .filter(|(_, attributes)| {
                    matches!(
                        &attributes.linetype,
                        EntityLineType::Explicit { name, .. }
                            if name.eq_ignore_ascii_case(stored.name.trim())
                    )
                })
                .count();
            if layers + entities > 0 {
                return Err(CadError::InvalidInput(format!(
                    "linetype.in_use: linetype '{}' ({}) is still referenced by {layers} layer \
                     row(s) and {entities} entity attribute(s); retarget them first",
                    stored.name, id.0
                )));
            }
            deleted.insert(*id);
            continue;
        };
        if row.id != *id {
            return Err(CadError::Invariant(format!(
                "change key {id:?} does not match the linetype row id {:?}",
                row.id
            )));
        }
        // A stored row is a **rename** and keeps its protections. A missing id is a
        // **create** (`LINETYPE CREATE`) or the history replay of a delete (undo
        // reinstalls the row it removed); neither may ever be the drawing default.
        match db.linetypes.get(id) {
            Some(stored) => {
                if stored
                    .name
                    .trim()
                    .eq_ignore_ascii_case(DEFAULT_LINETYPE_NAME)
                {
                    return Err(CadError::InvalidInput(format!(
                        "linetype.continuous_unrenameable: linetype '{DEFAULT_LINETYPE_NAME}' is \
                         the drawing's default linetype and the implicit value of every layer row \
                         with no stored attributes, so it cannot be renamed"
                    )));
                }
            }
            None => {
                if row.name.trim().eq_ignore_ascii_case(DEFAULT_LINETYPE_NAME) {
                    return Err(CadError::InvalidInput(format!(
                        "linetype.continuous_reserved: linetype '{DEFAULT_LINETYPE_NAME}' is the \
                         drawing's default linetype and cannot be created as a table row"
                    )));
                }
            }
        }
        validated_style_name(&row.name, "linetype")?;
        staged.insert(*id);
    }

    // Uniqueness is checked against the **final** name set, so a name freed by a
    // delete in the same batch is available to the same batch.
    let mut final_names: BTreeMap<String, String> = BTreeMap::new();
    for row in db
        .linetypes
        .values()
        .filter(|row| !staged.contains(&row.id) && !deleted.contains(&row.id))
    {
        final_names.insert(row.name.trim().to_lowercase(), row.name.clone());
    }
    for (id, change) in rows {
        let Some(row) = change else { continue };
        let name = row.name.trim().to_string();
        if let Some(previous) = final_names.insert(name.to_lowercase(), name.clone()) {
            return Err(CadError::InvalidInput(format!(
                "linetype.duplicate_name: this drawing already has a linetype named '{previous}' \
                 and the batch also stages '{name}' ({id:?}); names are unique \
                 case-insensitively"
            )));
        }
    }
    Ok(staged)
}
