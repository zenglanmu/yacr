#![allow(unused_imports, unused_macros)]
use super::*;

/// Count entities that reference a style in the **post-batch** entity view.
///
/// `entity_changes` is the combined write's entity batch (`None` = deleted,
/// `Some` = inserted/replaced); a `None` context keeps the pre-batch view used
/// by table-only writes. One batch that deletes a copied block's members and the
/// style those members created must not report the style as still in use.
fn final_entity_count(
    db: &DrawingDatabase,
    entity_changes: Option<&[(cad_domain::EntityId, Option<crate::entity::DbEntity>)]>,
    predicate: impl Fn(&SemanticGeometry) -> bool,
) -> usize {
    let Some(changes) = entity_changes else {
        return db
            .entities
            .values()
            .filter(|entity| predicate(&entity.geometry))
            .count();
    };
    let changed: std::collections::BTreeSet<cad_domain::EntityId> =
        changes.iter().map(|(id, _)| *id).collect();
    let surviving = db
        .entities
        .values()
        .filter(|entity| !changed.contains(&entity.id) && predicate(&entity.geometry))
        .count();
    let staged = changes
        .iter()
        .filter_map(|(_, change)| change.as_ref())
        .filter(|entity| predicate(&entity.geometry))
        .count();
    surviving + staged
}

/// Drop the style-table patches that stage the stored row unchanged.
///
/// The comparison uses the **stored** normalisation (`id` forced to the patch
/// key, name trimmed), so re-staging the same row under a different spelling
/// (`"Standard"` vs `" standard "`) is an authoritative no-op rather than a
/// revision bump.
pub(crate) fn effective_style_changes(
    db: &DrawingDatabase,
    rows: &[(StyleId, Option<Style>)],
) -> Vec<(StyleId, Option<Style>)> {
    rows.iter()
        .filter(|(id, change)| match change {
            Some(row) => {
                let mut staged = row.clone();
                staged.id = *id;
                staged.name = staged.name.trim().to_string();
                db.styles.get(id) != Some(&staged)
            }
            None => true,
        })
        .cloned()
        .collect()
}
/// Drop the text-style attribute patches that stage the stored state unchanged.
///
/// An absent entry and [`StyleAttributes::default`] are the same state, so
/// staging the defaults over an absent entry (or over itself) writes nothing.
pub(crate) fn effective_style_attribute_changes(
    db: &DrawingDatabase,
    rows: &[(StyleId, Option<StyleAttributes>)],
) -> Vec<(StyleId, Option<StyleAttributes>)> {
    rows.iter()
        .filter(|(id, change)| {
            let stored = db.style_attributes.get(id).cloned().unwrap_or_default();
            let staged = change.clone().unwrap_or_default();
            stored != staged
        })
        .cloned()
        .collect()
}

/// Validate the attribute batch of a text-style write before any mutation.
///
/// The batch may only describe rows that exist after the same write (a created
/// row or an already stored one), each attribute set must be inside the ranges
/// this build writes ([`StyleAttributes::is_well_formed`]), and a row may appear
/// once. `None` (clear the attributes) is always shape-valid: clearing an absent
/// set is a no-op the effective filter drops.
pub(crate) fn validate_style_attribute_batch(
    db: &DrawingDatabase,
    styles: &[(StyleId, Option<Style>)],
    rows: &[(StyleId, Option<StyleAttributes>)],
) -> CadResult<()> {
    let mut seen = BTreeSet::new();
    for (id, change) in rows {
        if !seen.insert(*id) {
            return Err(CadError::Invariant(format!(
                "transaction modifies text-style attributes {id:?} twice"
            )));
        }
        let Some(attributes) = change else { continue };
        let staged_row = styles
            .iter()
            .any(|(staged_id, staged)| *staged_id == *id && staged.is_some());
        if !staged_row && !db.styles.contains_key(id) {
            return Err(CadError::Invariant(format!(
                "text-style attributes for unknown style {id:?}"
            )));
        }
        if !attributes.is_well_formed() {
            return Err(CadError::InvalidInput(
                "style.attributes_invalid: the staged text-style attributes are outside the \
                 supported ranges (non-negative height, positive width factor <= 100, oblique \
                 angle within +/-85 degrees, a big font only with a primary font, match \
                 orientation only on an annotative style)"
                    .into(),
            ));
        }
    }
    Ok(())
}

pub(crate) fn effective_dim_style_changes(
    db: &DrawingDatabase,
    rows: &[(DimStyleId, Option<DimStyle>)],
) -> Vec<(DimStyleId, Option<DimStyle>)> {
    rows.iter()
        .filter(|(id, change)| match change {
            Some(row) => {
                let mut staged = row.clone();
                staged.id = *id;
                staged.name = staged.name.trim().to_string();
                db.dim_styles.get(id) != Some(&staged)
            }
            None => true,
        })
        .cloned()
        .collect()
}
pub(crate) fn effective_mleader_style_changes(
    db: &DrawingDatabase,
    rows: &[(MLeaderStyleId, Option<MLeaderStyle>)],
) -> Vec<(MLeaderStyleId, Option<MLeaderStyle>)> {
    rows.iter()
        .filter(|(id, change)| match change {
            Some(row) => {
                let mut staged = row.clone();
                staged.id = *id;
                staged.name = staged.name.trim().to_string();
                db.mleader_styles.get(id) != Some(&staged)
            }
            None => true,
        })
        .cloned()
        .collect()
}
/// Trim and validate one style-table name.
///
/// `code_prefix` is the stable table key in the refusal (`style`, `dimstyle`,
/// `mleaderstyle`), so the caller can tell which table rejected the name.
pub(crate) fn validated_style_name(name: &str, code_prefix: &str) -> CadResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CadError::InvalidInput(format!(
            "{code_prefix}.name_empty: a {code_prefix} name must not be empty or \
             whitespace-only"
        )));
    }
    if let Some(illegal) = trimmed
        .chars()
        .find(|c| ILLEGAL_LAYER_NAME_CHARS.contains(c))
    {
        return Err(CadError::InvalidInput(format!(
            "{code_prefix}.name_illegal_char: a {code_prefix} name must not contain '{illegal}'"
        )));
    }
    Ok(trimmed.to_string())
}
/// Validate the patch shape shared by the three tables.
///
/// Returns the touched ids so the caller can build the final name set.
pub(crate) fn validate_patch_shape<K, T>(
    table: &str,
    rows: &[(K, Option<T>)],
    key_matches: impl Fn(&K, &T) -> bool,
) -> CadResult<BTreeSet<K>>
where
    K: Copy + Ord + std::fmt::Debug,
{
    let mut seen = BTreeSet::new();
    let mut staged = BTreeSet::new();
    for (id, change) in rows {
        if !seen.insert(*id) {
            return Err(CadError::Invariant(format!(
                "transaction modifies {table} {id:?} twice"
            )));
        }
        if let Some(row) = change {
            if !key_matches(id, row) {
                return Err(CadError::Invariant(format!(
                    "change key {id:?} does not match the {table} row id"
                )));
            }
            staged.insert(*id);
        }
    }
    Ok(staged)
}
/// Validate the final name set of one table.
///
/// `existing` is the untouched rows' stored names; `staged` is the batch's
/// trimmed new names. Names are unique case-insensitively inside a table.
pub(crate) fn validate_name_set(
    table: &str,
    existing: Vec<String>,
    staged: Vec<String>,
) -> CadResult<()> {
    let mut final_names: BTreeMap<String, String> = BTreeMap::new();
    for name in existing.into_iter().chain(staged) {
        let folded = name.to_lowercase();
        if let Some(previous) = final_names.insert(folded, name.clone()) {
            return Err(CadError::InvalidInput(format!(
                "{table}.duplicate_name: '{previous}' and '{name}' differ only by case; \
                 {table} names are unique case-insensitively"
            )));
        }
    }
    Ok(())
}
pub(crate) fn validate_style_batch(
    db: &DrawingDatabase,
    rows: &[(StyleId, Option<Style>)],
    dim_styles: &[(DimStyleId, Option<DimStyle>)],
    mleader_styles: &[(MLeaderStyleId, Option<MLeaderStyle>)],
    entity_changes: Option<&[(cad_domain::EntityId, Option<crate::entity::DbEntity>)]>,
) -> CadResult<()> {
    let staged_ids = validate_patch_shape("style", rows, |id, row: &Style| row.id == *id)?;
    let mut existing = Vec::new();
    for style in db.styles.values() {
        if !staged_ids.contains(&style.id) {
            existing.push(style.name.clone());
        }
    }
    let mut staged = Vec::new();
    for (id, change) in rows {
        if let Some(row) = change {
            let name = validated_style_name(&row.name, "style")?;
            if db
                .styles
                .values()
                .any(|other| other.id != *id && other.name.to_lowercase() == name.to_lowercase())
            {
                return Err(CadError::InvalidInput(format!(
                    "style.duplicate_name: this drawing already has a text style named '{}'; \
                     names are unique case-insensitively",
                    row.name
                )));
            }
            staged.push(name);
        }
    }
    validate_name_set("style", existing, staged)?;
    // Deletes: a surviving reference would dangle the moment the row disappears.
    for (id, change) in rows {
        if change.is_some() {
            continue;
        }
        let row = db.styles.get(id).ok_or_else(|| {
            CadError::Invariant(format!(
                "style.unknown_id: cannot delete text style {id:?}; it does not exist"
            ))
        })?;
        let entities = final_entity_count(db, entity_changes, |geometry| {
            entity_uses_text_style(geometry, *id)
        });
        if entities > 0 {
            return Err(CadError::InvalidInput(format!(
                "style.in_use: text style '{}' ({}) is still referenced by {entities} entit{}; \
                 retarget or delete them first",
                row.name,
                id.0,
                if entities == 1 { "y" } else { "ies" }
            )));
        }
        let style_name = row.name.trim();
        let mut named_dim = 0usize;
        for (dim_id, stored) in db.dim_styles.iter() {
            let final_row = match dim_styles
                .iter()
                .position(|(changed, _)| changed == dim_id)
            {
                Some(index) => dim_styles[index].1.as_ref(),
                None => Some(stored),
            };
            if final_row.is_some_and(|style| {
                style.text_style_name.eq_ignore_ascii_case(style_name)
            }) {
                named_dim += 1;
            }
        }
        let mut named_mleader = 0usize;
        for (leader_id, stored) in db.mleader_styles.iter() {
            let final_row = match mleader_styles
                .iter()
                .position(|(changed, _)| changed == leader_id)
            {
                Some(index) => mleader_styles[index].1.as_ref(),
                None => Some(stored),
            };
            if final_row.is_some_and(|style| {
                style.text_style_name.eq_ignore_ascii_case(style_name)
            }) {
                named_mleader += 1;
            }
        }
        let named = named_dim + named_mleader;
        if named > 0 {
            return Err(CadError::InvalidInput(format!(
                "style.in_use: text style '{}' ({}) is the DIMTXSTY/lead-style reference of \
                 {named} style row(s); retarget them first",
                row.name, id.0
            )));
        }
    }
    Ok(())
}
pub(crate) fn validate_dim_style_batch(
    db: &DrawingDatabase,
    rows: &[(DimStyleId, Option<DimStyle>)],
    entity_changes: Option<&[(cad_domain::EntityId, Option<crate::entity::DbEntity>)]>,
) -> CadResult<()> {
    let staged_ids = validate_patch_shape("dimstyle", rows, |id, row: &DimStyle| row.id == *id)?;
    let mut existing = Vec::new();
    for style in db.dim_styles.values() {
        if !staged_ids.contains(&style.id) {
            existing.push(style.name.clone());
        }
    }
    let mut staged = Vec::new();
    for (id, change) in rows {
        if let Some(row) = change {
            let name = validated_style_name(&row.name, "dimstyle")?;
            if db
                .dim_styles
                .values()
                .any(|other| other.id != *id && other.name.to_lowercase() == name.to_lowercase())
            {
                return Err(CadError::InvalidInput(format!(
                    "dimstyle.duplicate_name: this drawing already has a dimension style named \
                     '{}'; names are unique case-insensitively",
                    row.name
                )));
            }
            staged.push(name);
        }
    }
    validate_name_set("dimstyle", existing, staged)?;
    // A rename retargets the table name, not the stored dimensions: each
    // dimension keeps a **snapshot** that names the style it resolved
    // (ADR 0017), so renaming a referenced row would leave `style_name()`
    // dangling. Refuse it by name instead of writing a table no dimension can
    // be traced back to. The same check covers `MODIFY NAME`.
    for (id, change) in rows {
        let Some(row) = change else {
            continue;
        };
        let Some(stored) = db.dim_styles.get(id) else {
            continue;
        };
        if stored.name == row.name.trim() {
            continue;
        }
        let referencing = final_entity_count(db, entity_changes, |geometry| match geometry {
            SemanticGeometry::Dimension(dimension) => dimension
                .style_name()
                .eq_ignore_ascii_case(stored.name.trim()),
            _ => false,
        });
        if referencing > 0 {
            return Err(CadError::InvalidInput(format!(
                "dimstyle.in_use: dimension style '{}' ({}) is named by {referencing} \
                 dimension(s); renaming it would leave their stored style name dangling \
                 (each dimension keeps its resolved snapshot, ADR 0017)",
                stored.name, id.0
            )));
        }
    }
    for (id, change) in rows {
        if change.is_some() {
            continue;
        }
        let row = db.dim_styles.get(id).ok_or_else(|| {
            CadError::Invariant(format!(
                "dimstyle.unknown_id: cannot delete dimension style {id:?}; it does not exist"
            ))
        })?;
        if row.name == DEFAULT_DIM_STYLE_NAME {
            return Err(CadError::InvalidInput(format!(
                "dimstyle.standard_undeletable: dimension style '{DEFAULT_DIM_STYLE_NAME}' is \
                 the style dimension creation resolves and cannot be deleted"
            )));
        }
        let referencing = final_entity_count(db, entity_changes, |geometry| match geometry {
            SemanticGeometry::Dimension(dimension) => {
                dimension.style_name().eq_ignore_ascii_case(row.name.trim())
            }
            _ => false,
        });
        if referencing > 0 {
            return Err(CadError::InvalidInput(format!(
                "dimstyle.in_use: dimension style '{}' ({}) is still referenced by {referencing} \
                 dimension(s); retarget or delete them first",
                row.name, id.0
            )));
        }
    }
    Ok(())
}
pub(crate) fn validate_mleader_style_batch(
    db: &DrawingDatabase,
    rows: &[(MLeaderStyleId, Option<MLeaderStyle>)],
) -> CadResult<()> {
    let staged_ids =
        validate_patch_shape("mleaderstyle", rows, |id, row: &MLeaderStyle| row.id == *id)?;
    let mut existing = Vec::new();
    for style in db.mleader_styles.values() {
        if !staged_ids.contains(&style.id) {
            existing.push(style.name.clone());
        }
    }
    let mut staged = Vec::new();
    for (id, change) in rows {
        if let Some(row) = change {
            let name = validated_style_name(&row.name, "mleaderstyle")?;
            if db
                .mleader_styles
                .values()
                .any(|other| other.id != *id && other.name.to_lowercase() == name.to_lowercase())
            {
                return Err(CadError::InvalidInput(format!(
                    "mleaderstyle.duplicate_name: this drawing already has a multileader style \
                     named '{}'; names are unique case-insensitively",
                    row.name
                )));
            }
            staged.push(name);
        }
    }
    validate_name_set("mleaderstyle", existing, staged)?;
    for (id, change) in rows {
        if change.is_some() {
            continue;
        }
        let row = db.mleader_styles.get(id).ok_or_else(|| {
            CadError::Invariant(format!(
                "mleaderstyle.unknown_id: cannot delete multileader style {id:?}; it does not \
                 exist"
            ))
        })?;
        if row.name == DEFAULT_DIM_STYLE_NAME {
            return Err(CadError::InvalidInput(format!(
                "mleaderstyle.standard_undeletable: multileader style '{DEFAULT_DIM_STYLE_NAME}' \
                 is the style MLEADER creation resolves and cannot be deleted"
            )));
        }
        let referencing = db
            .entities
            .values()
            .filter(|entity| match &entity.geometry {
                SemanticGeometry::MultiLeader(leader) => {
                    leader.style_name().eq_ignore_ascii_case(row.name.trim())
                }
                _ => false,
            })
            .count();
        if referencing > 0 {
            return Err(CadError::InvalidInput(format!(
                "mleaderstyle.in_use: multileader style '{}' ({}) is still referenced by \
                 {referencing} multileader(s); retarget or delete them first",
                row.name, id.0
            )));
        }
    }
    Ok(())
}
/// Whether an entity's geometry carries this text-style identity.
pub(crate) fn entity_uses_text_style(geometry: &SemanticGeometry, id: StyleId) -> bool {
    match geometry {
        SemanticGeometry::Text { style, .. } => *style == id,
        SemanticGeometry::Dimension(dimension) => dimension.style().text_style == id,
        SemanticGeometry::MultiLeader(leader) => leader.style().text_style == id,
        _ => false,
    }
}
