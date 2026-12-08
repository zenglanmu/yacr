#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the `DatabaseServices.database.symbolTables` answer.
///
/// Same argument rule as [`api_call_revision`] (`parameters.database` must be the
/// snapshot document's database id). The block table lists the database's named
/// block definitions (`isLayout` is always `false`: paper/model spaces are not
/// blocks in `cad-db`), the layer table lists the same rows `cad_layers` serves,
/// and `clayer` is the projection's active layer. A failed layer projection is
/// relayed as its own refusal rather than replaced by empty tables.
pub fn api_call_symbol_tables(
    snapshot: &CadApiSnapshot,
    parameters: Option<&Value>,
) -> CadApiOutcome {
    let Some(document) = snapshot.document.as_ref() else {
        return CadApiOutcome::refusal(API_CALL_NO_DOCUMENT);
    };
    if requested_database(parameters) != Some(document.database_id.as_str()) {
        return CadApiOutcome::refusal(API_CALL_INVALID_ARGUMENT_DATABASE);
    }
    match snapshot.symbol_tables.as_ref() {
        Some(Ok(tables)) => CadApiOutcome::value(symbol_tables_value(tables)),
        Some(Err(reason)) => CadApiOutcome::refusal(reason.clone()),
        None => CadApiOutcome::refusal(API_CALL_INCOMPLETE_SNAPSHOT),
    }
}
/// The frozen `symbolTables` JSON object.
pub(crate) fn symbol_tables_value(tables: &CadApiSymbolTables) -> Value {
    let blocks: Vec<Value> = tables
        .blocks
        .iter()
        .map(|record| {
            json!({
                "name": record.name,
                // `cad-db` spaces are not blocks: a metadata block is never a layout.
                "isLayout": false,
                "origin": record.origin,
            })
        })
        .collect();
    let layers: Vec<Value> = tables
        .layers
        .iter()
        .map(|record| {
            json!({
                "name": record.name,
                "color": { "aci": record.aci, "rgb": record.rgb },
                "visible": record.visible,
                "locked": record.locked,
                "frozen": record.frozen,
                "linetype": record.linetype,
            })
        })
        .collect();
    json!({
        "blockTable": { "name": "blocks", "records": blocks },
        "layerTable": { "name": "layers", "records": layers },
        "clayer": tables.clayer,
    })
}
/// The operations this build serves, resolved from `namespace.operation`.
pub(crate) enum ServedOperation {
    /// `ApplicationServices.documentManager.mdiActiveDocument`
    ActiveDocument,
    /// `ApplicationServices.documentManager.documents`
    Documents,
    /// `DatabaseServices.database.revision`
    Revision,
    /// `DatabaseServices.database.symbolTables`
    SymbolTables,
    /// `EditorInput.editor.currentSelection`
    CurrentSelection,
    /// `EditorInput.editor.camera`
    Camera,
}
/// Resolve a namespaced operation, or `None` when this build does not serve it.
pub(crate) fn served_operation(namespace: &str, operation: &str) -> Option<ServedOperation> {
    match (namespace, operation) {
        (API_CALL_NAMESPACE, API_CALL_MDI_ACTIVE_DOCUMENT) => Some(ServedOperation::ActiveDocument),
        (API_CALL_NAMESPACE, API_CALL_DOCUMENTS) => Some(ServedOperation::Documents),
        (API_CALL_DATABASE_NAMESPACE, API_CALL_REVISION) => Some(ServedOperation::Revision),
        (API_CALL_DATABASE_NAMESPACE, API_CALL_SYMBOL_TABLES) => {
            Some(ServedOperation::SymbolTables)
        }
        (API_CALL_EDITOR_NAMESPACE, API_CALL_CURRENT_SELECTION) => {
            Some(ServedOperation::CurrentSelection)
        }
        (API_CALL_EDITOR_NAMESPACE, super::api_call_camera::API_CALL_CAMERA) => {
            Some(ServedOperation::Camera)
        }
        _ => None,
    }
}
/// Serve one plugin-API call from an optional reflected snapshot.
///
/// `snapshot == None` means the host has **no snapshot yet** (the desktop mirror
/// before the first owner tick), so every served operation answers
/// [`CAD_WAITING`] — never a claim about the drawing. `Some(snapshot)` is
/// answered as a matter of fact, including `snapshot.document == None`:
/// `mdiActiveDocument` → `{ "document": null }`, `documents` →
/// `{ "documents": [] }`, and the document-scoped reads (`revision`,
/// `symbolTables`, `editor.currentSelection`) → [`API_CALL_NO_DOCUMENT`].
///
/// `parameters` carries the operation's arguments (the database reads require
/// `{ "database": "<id>" }`). The document and selection reads ignore them, so a
/// caller that sends none answers exactly as before.
///
/// An operation outside the served set is the stable `unsupported-runtime`
/// refusal **first** — before any snapshot or argument check — because "ask again
/// later" or "bad argument" would both be false promises about an operation this
/// build never performs.
pub fn dispatch_api_call(
    snapshot: Option<&CadApiSnapshot>,
    namespace: &str,
    operation: &str,
    parameters: Option<&Value>,
) -> CadApiOutcome {
    let Some(served) = served_operation(namespace, operation) else {
        return CadApiOutcome::refusal(api_call_unknown(namespace, operation));
    };
    let Some(snapshot) = snapshot else {
        return CadApiOutcome::refusal(CAD_WAITING);
    };
    match served {
        ServedOperation::ActiveDocument => api_call_document(snapshot.document.clone()),
        ServedOperation::Documents => api_call_documents(snapshot),
        ServedOperation::Revision => api_call_revision(snapshot, parameters),
        ServedOperation::SymbolTables => api_call_symbol_tables(snapshot, parameters),
        ServedOperation::CurrentSelection => api_call_selection(snapshot),
        ServedOperation::Camera => super::api_call_camera::api_call_camera(snapshot),
    }
}
impl super::super::CadSession {
    /// The reflected plugin-API snapshot of this session's document slot.
    ///
    /// Always answers: the session *is* the document manager, so the snapshot
    /// exists even when no document is open (`document: None`, a fact, not
    /// "waiting"). Only a host with no session at all has no snapshot. The value
    /// is a read-only projection of the host controller — this never opens a
    /// transaction and never touches `cad-db`'s authority.
    pub fn api_snapshot(&self) -> CadApiSnapshot {
        let (document, selection) = {
            let controller = self.core.controller.borrow();
            let document = controller.plugin_document().map(CadApiDocument::from);
            // One decimal entry per selected ref, in selection order. Instance and
            // sub-element identity stays behind: the read dedupes by entity id.
            let selection = controller
                .selection()
                .refs()
                .iter()
                .map(|reference| reference.entity.0.to_string())
                .collect();
            (document, selection)
        };
        // The two halves are built together: no document ⇒ no symbol tables, so
        // the `database.symbolTables` read can tell "nothing open" from "the
        // projection failed" (which is relayed, never replaced by empty tables).
        let symbol_tables = if document.is_some() {
            Some(self.api_symbol_tables())
        } else {
            None
        };
        // The camera is the render session's authoritative view. With no document
        // the renderer may still hold a default camera, but there is no view to
        // report, so the field is `None` and the read refuses by name.
        let camera = document.as_ref().map(|_| {
            super::CadApiCamera::from_camera(
                self.core.render.camera(),
                self.core.render.view_mode(),
            )
        });
        CadApiSnapshot {
            document,
            symbol_tables,
            selection,
            camera,
        }
    }

    /// The symbol-table projection of the open document (derived, read-only).
    ///
    /// Blocks come from the database's own named-block metadata (sorted by name),
    /// layers from the session's layer projection — the exact rows `cad_layers`
    /// serves — and `clayer` from that projection's active layer.
    fn api_symbol_tables(&self) -> Result<CadApiSymbolTables, String> {
        let blocks = {
            let controller = self.core.controller.borrow();
            let Some(drawing) = controller.drawing() else {
                return Err(API_CALL_NO_DOCUMENT.to_string());
            };
            let mut blocks: Vec<CadApiBlockRecord> = drawing
                .block_metadata_entries()
                .map(|(_, metadata)| CadApiBlockRecord {
                    name: metadata.name.clone(),
                    origin: [
                        metadata.base_point.x,
                        metadata.base_point.y,
                        metadata.base_point.z,
                    ],
                })
                .collect();
            // Stable table order for the caller; the database itself is keyed by id.
            blocks.sort_by(|a, b| a.name.cmp(&b.name));
            blocks
        };
        let layers = self.layers()?;
        Ok(CadApiSymbolTables {
            blocks,
            layers: layers
                .layers
                .into_iter()
                .map(|layer| CadApiLayerRecord {
                    name: layer.name,
                    aci: layer.color.aci,
                    rgb: layer.color.rgb,
                    visible: layer.visible,
                    locked: layer.locked,
                    frozen: layer.frozen,
                    linetype: layer.linetype,
                })
                .collect(),
            // The projection reports no active layer only for an empty projection;
            // then the honest `clayer` is the empty string, never a invented name.
            clayer: layers.active.unwrap_or_default(),
        })
    }
}
