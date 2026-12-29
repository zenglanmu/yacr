
/// The human-readable message of a refusal, without the `CadError` Debug
/// wrapper: every `ensure_*`/`resolve_unique` refusal starts with its stable
/// `code:` prefix, which the diagnostic message preserves verbatim.
fn refusal_text(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message.clone(),
        other => format!("{other:?}"),
    }
}

/// Refuse a text-style delete that would drop the session's current style.
///
/// The database predicate (`ensure_style_deletable`) owns the `Standard` and
/// in-use rules; the current-style guard is the command layer's, because the
/// current text style lives in the session.
fn ensure_text_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: cad_domain::StyleId,
    current: &str,
) -> CadResult<()> {
    drawing.ensure_style_deletable(id)?;
    let row = drawing.style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "style.unknown_id: this drawing has no text style with id {}",
            id.0
        ))
    })?;
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "style.current_undeletable: text style '{}' ({}) is the session's current text \
             style and cannot be deleted",
            row.name, id.0
        )));
    }
    Ok(())
}

/// Refuse a DIMSTYLE delete that would drop a protected default, the session's
/// current style or a referenced style, in that order (`Standard -> current ->
/// in-use`, matching the DIMSTYLE DELETE command path and the Manager UI).
///
/// The rules mirror `cad-db`'s `validate_dim_style_batch` delete checks
/// (`Standard` and a dimension snapshot naming the style); the current-style
/// guard is the command layer's, because the current style lives in the session.
fn ensure_dim_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: cad_domain::DimStyleId,
    current: &str,
) -> CadResult<()> {
    let row = drawing.dim_style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "dimstyle.unknown_id: this drawing has no dimension style with id {}",
            id.0
        ))
    })?;
    if row.name == DEFAULT_DIM_STYLE_NAME {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.standard_undeletable: dimension style '{DEFAULT_DIM_STYLE_NAME}' is the \
             style dimension creation resolves and cannot be deleted"
        )));
    }
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.current_undeletable: dimension style '{}' ({}) is the session's current \
             dimension style and cannot be deleted",
            row.name, id.0
        )));
    }
    let referencing = drawing
        .entities()
        .filter(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::Dimension(dimension) => {
                dimension.style_name().eq_ignore_ascii_case(row.name.trim())
            }
            _ => false,
        })
        .count();
    if referencing > 0 {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.in_use: dimension style '{}' ({}) is still referenced by {referencing} \
             dimension(s); retarget or delete them first",
            row.name, id.0
        )));
    }
    Ok(())
}

/// Refuse a MLEADERSTYLE delete that would drop a protected default, a
/// referenced style or the session's current style.
///
/// Mirrors `cad-db`'s `validate_mleader_style_batch` delete checks (`Standard`
/// and a multileader snapshot naming the style), plus the session current-style
/// guard.
fn ensure_mleader_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: cad_domain::MLeaderStyleId,
    current: &str,
) -> CadResult<()> {
    let row = drawing.mleader_style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "mleaderstyle.unknown_id: this drawing has no multileader style with id {}",
            id.0
        ))
    })?;
    if row.name == DEFAULT_DIM_STYLE_NAME {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.standard_undeletable: multileader style '{DEFAULT_DIM_STYLE_NAME}' is \
             the style MLEADER creation resolves and cannot be deleted"
        )));
    }
    let referencing = drawing
        .entities()
        .filter(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::MultiLeader(leader) => {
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
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.current_undeletable: multileader style '{}' ({}) is the session's \
             current multileader style and cannot be deleted",
            row.name, id.0
        )));
    }
    Ok(())
}

/// Refuse a material delete while any whole-entity or face paint names the row.
fn ensure_material_deletable(
    drawing: &cad_db::DrawingDatabase,
    seq: cad_domain::material::MaterialSeq,
) -> CadResult<()> {
    let materials = drawing.materials();
    let Some(row) = materials.get(seq) else {
        return Err(CadError::InvalidInput(format!(
            "material.unknown: this drawing has no material with sequence {}",
            seq.0
        )));
    };
    let entity_refs = materials
        .assignments()
        .values()
        .filter(|assigned| **assigned == seq)
        .count();
    let face_refs = materials
        .face_assignments()
        .values()
        .filter(|assigned| **assigned == seq)
        .count();
    if entity_refs + face_refs > 0 {
        return Err(CadError::InvalidInput(format!(
            "material.in_use: material '{}' ({}) is still painted on {entity_refs} object(s) \
             and {face_refs} face(s); unpaint them first",
            row.name, seq.0
        )));
    }
    Ok(())
}

/// Fold one more published change span into the command's outcome change set so
/// the host's dirty scope covers every table write of the invocation.
fn merge_changes(
    current: Option<Arc<ChangeSet>>,
    incoming: Option<Arc<ChangeSet>>,
) -> Option<Arc<ChangeSet>> {
    let Some(incoming) = incoming else {
        return current;
    };
    let Some(previous) = current else {
        return Some(incoming);
    };
    let mut merged = (*incoming).clone();
    merged.before = previous.before;
    let mut changes = previous.changes.clone();
    changes.append(&mut merged.changes);
    merged.changes = changes;
    merged.scope.merge(&previous.scope);
    Some(Arc::new(merged))
}

/// Deduplicate requested names by their trimmed spelling, preserving order.
fn unique_names(names: &[String]) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut unique = Vec::new();
    for name in names {
        if seen.insert(name.trim().to_string()) {
            unique.push(name.clone());
        }
    }
    unique
}

/// Resolve requested names against one table's `(id, stored name)` rows.
///
/// Unresolved names become per-object refusal diagnostics (with the resolver's
/// stable `code:` prefix); resolved names keep the stored spelling and table
/// order of the request. Resolved ids are returned in request order.
fn select_named_targets<K: Copy + Eq + std::fmt::Debug>(
    rows: &[(K, String)],
    key: &str,
    label: &str,
    names: &[String],
    refusal_code: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<(K, String)> {
    let mut selected = Vec::new();
    for name in unique_names(names) {
        match super::resolve_unique(key, label, &name, rows.to_vec()) {
            Ok(id) => {
                if let Some((_, stored)) = rows.iter().find(|(row_id, _)| *row_id == id) {
                    selected.push((id, stored.clone()));
                }
            }
            Err(error) => diagnostics.push(Diagnostic {
                object: None,
                code: refusal_code.to_string(),
                message: format!(
                    "PURGE: {label} '{name}' was not removed: {}",
                    refusal_text(&error)
                ),
            }),
        }
    }
    selected
}
