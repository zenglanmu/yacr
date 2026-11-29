#![allow(unused_imports, unused_macros)]
use super::*;

/// Validate the whole layout batch; returns the staged (created/updated) ids.
///
/// `count_in_space` counts the entities that will sit in `SpaceId::Paper(id)`
/// **after** the batch. A caller with entity changes passes the post-batch view
/// (so a layout may be deleted in the same batch that moves/removes its last
/// entity); [`DrawingDatabase::apply_layout_changes`] passes the current table,
/// because it stages no entity rows.
///
/// Rules, all checked before any mutation: no id twice; a row's `layout.id`
/// equals its change key; names are trimmed, legal and unique
/// case-insensitively across the **final** set (a name freed by a delete is
/// available); `LayoutId(0)` may be updated but never created; a row carrying
/// `plot` keeps `plot.layout == id`; every delete names an existing non-reserved
/// layout with no surviving paper entity.
pub(crate) fn validate_layout_batch<F>(
    db: &DrawingDatabase,
    changes: &[(LayoutId, Option<LayoutRow>)],
    count_in_space: F,
) -> CadResult<BTreeSet<LayoutId>>
where
    F: Fn(LayoutId) -> usize,
{
    let mut seen = BTreeSet::new();
    let mut staged: BTreeMap<LayoutId, &LayoutRow> = BTreeMap::new();
    let mut deleted: Vec<LayoutId> = Vec::new();
    for (id, change) in changes {
        if !seen.insert(*id) {
            return Err(CadError::Invariant(format!(
                "transaction modifies layout {id:?} twice"
            )));
        }
        match change {
            Some(row) => {
                if row.layout.id != *id {
                    return Err(CadError::Invariant(format!(
                        "change key {id:?} does not match layout id {:?}",
                        row.layout.id
                    )));
                }
                if *id == LayoutId(0) && !db.layouts.contains_key(id) {
                    return Err(reserved_layout_id());
                }
                if let Some(plot) = &row.plot {
                    if plot.layout != *id {
                        return Err(CadError::Invariant(format!(
                            "layout.plot_mismatch: plot settings for layout {:?} are keyed to \
                             layout {:?}",
                            plot.layout, id
                        )));
                    }
                }
                validated_layout_name(&row.layout.name)?;
                staged.insert(*id, row);
            }
            None => deleted.push(*id),
        }
    }

    // Uniqueness is checked against the **final** set: a name freed by a delete
    // in the same batch is available, and a name taken by an upsert is not.
    let mut final_names: BTreeMap<String, (LayoutId, String)> = BTreeMap::new();
    for layout in db
        .layouts
        .values()
        .filter(|layout| !seen.contains(&layout.id))
    {
        final_names.insert(layout.name.to_lowercase(), (layout.id, layout.name.clone()));
    }
    for (id, row) in &staged {
        let name = row.layout.name.trim().to_string();
        if let Some((existing, existing_name)) =
            final_names.insert(name.to_lowercase(), (*id, name.clone()))
        {
            return Err(CadError::InvalidInput(format!(
                "layout.duplicate_name: this drawing already has a layout named \
                 '{existing_name}' ({}) and the batch also stages layout '{name}' ({id:?}); \
                 names are unique case-insensitively",
                existing.0
            )));
        }
    }

    for id in &deleted {
        if *id == LayoutId(0) {
            return Err(reserved_layout_id());
        }
        let layout = db.layouts.get(id).ok_or_else(|| {
            CadError::Invariant(format!(
                "layout.unknown_id: cannot delete layout {id:?}; it does not exist"
            ))
        })?;
        let referencing = count_in_space(*id);
        if referencing > 0 {
            return Err(in_use(*id, &layout.name, referencing));
        }
    }
    Ok(staged.into_keys().collect())
}
/// Trim and validate a layout name, returning the value that is stored.
///
/// Mirrors `cad_app::app_layout::validate_layout_name` exactly so both entry
/// points accept and store the same spelling.
pub(crate) fn validated_layout_name(name: &str) -> CadResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CadError::InvalidInput(
            "layout.invalid_name: a layout name must not be empty".into(),
        ));
    }
    if trimmed.contains('\r') || trimmed.contains('\n') {
        return Err(CadError::InvalidInput(
            "layout.invalid_name: a layout name must be a single line".into(),
        ));
    }
    if trimmed.chars().count() > MAX_LAYOUT_NAME_CHARS {
        return Err(CadError::InvalidInput(format!(
            "layout.invalid_name: a layout name is limited to {MAX_LAYOUT_NAME_CHARS} characters"
        )));
    }
    if let Some(illegal) = trimmed
        .chars()
        .find(|ch| ILLEGAL_LAYOUT_NAME_CHARS.contains(ch))
    {
        return Err(CadError::InvalidInput(format!(
            "layout.invalid_name: layout name {:?} contains an AutoCAD-illegal character '{illegal}'",
            trimmed
        )));
    }
    Ok(trimmed.to_string())
}
/// The stable refusal for an id that names no layout in this drawing.
pub(crate) fn unknown_layout(id: LayoutId) -> CadError {
    CadError::InvalidInput(format!(
        "layout.unknown_id: this drawing has no layout with id {}",
        id.0
    ))
}
/// The reserved synthetic model row (`LayoutId(0)`) cannot be created or deleted
/// through these writes.
pub(crate) fn reserved_layout_id() -> CadError {
    CadError::InvalidInput(
        "layout.model_undeletable: layout id 0 is the reserved synthetic model row and cannot be \
         created or deleted"
            .into(),
    )
}
/// The stable refusal for deleting a layout (directly or through a batch) that
/// entities still live in.
pub(crate) fn in_use(id: LayoutId, name: &str, referencing: usize) -> CadError {
    CadError::InvalidInput(format!(
        "layout.in_use: layout '{name}' ({}) is still referenced by {referencing} entit{}; move or \
         delete them first",
        id.0,
        if referencing == 1 { "y" } else { "ies" }
    ))
}
/// How many entities have `space == SpaceId::Paper(id)`.
pub(crate) fn paper_entity_count(db: &DrawingDatabase, id: LayoutId) -> usize {
    db.entities
        .values()
        .filter(|entity| entity.space == SpaceId::Paper(id))
        .count()
}
pub(crate) fn finite_point(point: &Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
pub(crate) fn finite_matrix(matrix: &[[f64; 4]; 4]) -> bool {
    matrix.iter().flatten().all(|value| value.is_finite())
}
