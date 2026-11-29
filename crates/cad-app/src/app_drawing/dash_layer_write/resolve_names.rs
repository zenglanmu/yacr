#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve one comma-separated name list against the authoritative drawing.
///
/// A repeated name resolves to the same row and is dropped: one row may appear in
/// at most one [`cad_db::LayerPatch`] (the history record refuses duplicate ids),
/// and a duplicate patch could not mean anything else. Names are resolved with
/// the one [`layer_edit::resolve_layer`] rule; an unknown or ambiguous name is a
/// refusal and nothing is published.
pub(crate) fn resolve_names(
    database: &DrawingDatabase,
    names: &[String],
) -> CadResult<Vec<(LayerId, String)>> {
    let mut resolved: Vec<(LayerId, String)> = Vec::new();
    for name in names {
        let id = layer_edit::resolve_layer(database, name)?;
        if resolved.iter().any(|(existing, _)| *existing == id) {
            continue;
        }
        resolved.push((id, stored_name(database, id, name)));
    }
    Ok(resolved)
}
/// Create one layer on the candidate and return its id.
///
/// The name is **not** normalised here: the database trims it and refuses an
/// empty/illegal/duplicate name, so a blank entry fails explicitly instead of
/// creating something nameless.
pub(crate) fn create_layer_on(
    candidate: &mut DrawingDatabase,
    name: &str,
    transaction: TransactionId,
    scope: &mut ChangeScope,
) -> CadResult<LayerId> {
    let (id, changeset) = candidate.create_layer(name, transaction, "-LAYER new")?;
    scope.merge(&changeset.scope);
    Ok(id)
}
/// Write one already-parsed attribute value to every resolved layer.
///
/// Reads the **authoritative** attribute row for each layer (the line's rows are
/// distinct, so one pre-line read per row is the whole input), applies the value
/// to a clone and lets the database recompute `Layer::visible` for `off`/`frozen`
/// in the same mutation. A row the write did not change records no patch and a
/// `layer.unchanged` diagnostic; a changed row records exactly one patch.
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_attribute(
    candidate: &mut DrawingDatabase,
    source: &DrawingDatabase,
    layers: &[(LayerId, String)],
    parsed: LayerPropertyValue,
    label: String,
    option: &str,
    transaction: TransactionId,
    scope: &mut ChangeScope,
    patches: &mut Vec<cad_db::LayerPatch>,
    diagnostics: &mut Vec<Diagnostic>,
) -> CadResult<()> {
    for (id, name) in layers {
        let before = layer_row(source, *id);
        let mut attributes = source.layer_attributes(*id);
        crate::layer_property::apply(&mut attributes, parsed.clone());
        let changeset =
            candidate.set_layer_attributes(*id, attributes, transaction, "-LAYER write")?;
        scope.merge(&changeset.scope);
        if changeset.before != changeset.after {
            patches.push(cad_history::layer_patch(
                *id,
                before,
                layer_row(candidate, *id),
            ));
            diagnostics.push(diagnostic(
                "layer.property_changed",
                format!("-LAYER {option}: layer '{name}' {label}"),
            ));
        } else {
            diagnostics.push(diagnostic(
                "layer.unchanged",
                format!("-LAYER {option}: layer '{name}' already has {label}; no change"),
            ));
        }
    }
    Ok(())
}
/// The stored spelling of a layer row, or the typed name for a row that is not
/// (or no longer) there.
pub(crate) fn stored_name(database: &DrawingDatabase, id: LayerId, typed: &str) -> String {
    database
        .layer(id)
        .map(|row| row.name.clone())
        .unwrap_or_else(|| typed.to_string())
}
/// Build the report row with its stable code.
pub(crate) fn diagnostic(code: &str, message: String) -> Diagnostic {
    crate::app_reports_ext::diagnostic(code, message)
}
