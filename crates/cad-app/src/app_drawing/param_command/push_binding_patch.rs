#![allow(unused_imports, unused_macros)]
use super::*;

/// Normalise one binding patch: an empty result removes the block, and a patch
/// whose two sides are equal is dropped (no write, no undo row).
pub(crate) fn push_binding_patch(
    patches: &mut Vec<ParamBindingPatch>,
    drawing: &DrawingDatabase,
    id: EntityId,
    before: Option<ParamBindings>,
    after: ParamBindings,
) {
    let after = if after.is_empty() { None } else { Some(after) };
    if before == after {
        return;
    }
    // The side that `before` applied to is the geometry this element has now.
    // `after_geometry` is filled from the committed candidate after the write.
    let before_geometry = drawing.entity(id).map(|entity| entity.geometry.clone());
    patches.push(ParamBindingPatch {
        id,
        before,
        after,
        before_geometry,
        after_geometry: None,
    });
}
/// Refuse a delete whose target is still used by a binding or another row.
///
/// Nothing cascades: a parameter edit is one row, and dropping an edge another
/// expression depends on would silently change that expression's meaning.
pub(crate) fn refuse_if_referenced(drawing: &DrawingDatabase, seq: ParamSeq) -> CadResult<()> {
    for entity in drawing.entities() {
        let Some(bindings) = drawing.param_bindings(entity.id) else {
            continue;
        };
        for (slot, expr) in bindings.entries() {
            let mut references = std::collections::BTreeSet::new();
            expr.references(&mut references);
            if references.contains(&seq) {
                return Err(CadError::InvalidInput(format!(
                    "param.referenced: parameter {} is bound to {slot:?} on entity {}",
                    seq.0, entity.id.0
                )));
            }
        }
    }
    for row in drawing.parameters().rows() {
        if row.seq == seq {
            continue;
        }
        let mut references = std::collections::BTreeSet::new();
        row.expr.references(&mut references);
        if references.contains(&seq) {
            return Err(CadError::InvalidInput(format!(
                "param.referenced: parameter {} is referenced by parameter {}",
                seq.0, row.seq.0
            )));
        }
    }
    Ok(())
}
pub(crate) fn to_cad(error: param::ParamError) -> CadError {
    CadError::InvalidInput(format!("{}: {}", error.code(), error.detail()))
}
/// The one "nothing changed" outcome: no objects, no ChangeSet, no history.
pub(crate) fn unchanged_outcome(message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "param.unchanged".into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
