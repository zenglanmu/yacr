
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{code}: {detail}"))
}

/// The editable mesh of a row: a `Mesh` row, or an imported display-only body.
pub(crate) fn mesh_geometry(entity: &DbEntity) -> Option<&cad_domain::Mesh> {
    match &entity.geometry {
        SemanticGeometry::Mesh(mesh) if !mesh.triangles.is_empty() => Some(mesh),
        SemanticGeometry::Body3d(body)
            if body.kind == BodyKind::Unknown
                && body.exact_brep().is_none()
                && !body.display.mesh.triangles.is_empty() =>
        {
            Some(&body.display.mesh)
        }
        _ => None,
    }
}

/// Resolve the session selection to unique editable mesh rows.
///
/// Returns each row with the face keys selected for it (`None` means the whole
/// mesh). A mixed whole/face selection on one row is refused rather than guessed.
fn resolve_mesh_targets(
    drawing: &DrawingDatabase,
    document: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<Vec<(DbEntity, Vec<String>)>> {
    if refs.is_empty() {
        return Err(invalid("mesh.edit_no_selection", "no mesh is selected"));
    }
    let mut targets: Vec<(DbEntity, Vec<String>)> = Vec::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "mesh.edit_other_document",
                "the selected mesh belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() {
            return Err(unsupported(
                "mesh.edit_instance_not_supported",
                "a mesh inside a block instance has no addressable edit identity; edit the block \
                 definition instead",
            ));
        }
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "mesh.edit_selection_changed",
                format!("entity {} no longer exists", reference.entity.0),
            )
        })?;
        if mesh_geometry(&entity).is_none() {
            return Err(unsupported(
                "mesh.edit_not_a_mesh",
                format!(
                    "entity {} is not a mesh body (only a Mesh row or a display-only imported \
                     body can be edited here)",
                    reference.entity.0
                ),
            ));
        }
        if let Some(existing) = targets.iter_mut().find(|(row, _)| row.id == entity.id) {
            if let Some(sub) = &reference.sub_element {
                if existing.1.is_empty() {
                    // The first ref was a whole-row ref: mixing is ambiguous.
                    return Err(invalid(
                        "mesh.edit_mixed_targets",
                        "a whole-mesh selection cannot be combined with a face selection on the \
                         same mesh",
                    ));
                }
                if !existing.1.contains(&sub.source_key) {
                    existing.1.push(sub.source_key.clone());
                }
            } else if !existing.1.is_empty() {
                return Err(invalid(
                    "mesh.edit_mixed_targets",
                    "a whole-mesh selection cannot be combined with a face selection on the same \
                     mesh",
                ));
            }
        } else {
            let keys = reference
                .sub_element
                .as_ref()
                .map(|sub| vec![sub.source_key.clone()])
                .unwrap_or_default();
            targets.push((entity, keys));
        }
    }
    Ok(targets)
}
