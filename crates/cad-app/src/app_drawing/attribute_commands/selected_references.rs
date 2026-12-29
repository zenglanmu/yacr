
/// Resolve the current selection to direct `INSERT`s of `block`.
fn selected_references(
    session: &SessionState,
    drawing: &DrawingDatabase,
    command: &Command,
    block: BlockId,
    selector: &str,
) -> CadResult<Vec<EntityId>> {
    let refs = session.selection.refs();
    if refs.is_empty() {
        return Err(refusal(
            "selection_empty",
            format!("{selector} needs a selected block reference"),
        ));
    }
    let mut out = Vec::new();
    for reference in refs {
        if reference.document != command.document {
            return Err(refusal(
                "target_missing",
                format!("entity {} belongs to another document", reference.entity.0),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(refusal(
                "not_addressable",
                format!(
                    "entity {} is a block-instance member or sub-element, not a direct reference",
                    reference.entity.0
                ),
            ));
        }
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            refusal(
                "target_missing",
                format!("entity {} does not exist", reference.entity.0),
            )
        })?;
        match &entity.geometry {
            SemanticGeometry::Insert {
                block: referenced, ..
            } if *referenced == block => {}
            SemanticGeometry::Insert { .. } => {
                return Err(refusal(
                    "block_mismatch",
                    format!(
                        "entity {} references another block, not '{}'",
                        reference.entity.0, block.0
                    ),
                ))
            }
            _ => {
                return Err(refusal(
                    "target_not_insert",
                    format!("entity {} is not a block reference", reference.entity.0),
                ))
            }
        }
        if !out.contains(&entity.id) {
            out.push(entity.id);
        }
    }
    Ok(out)
}
