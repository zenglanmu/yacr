//! The plugin-API **call** surface: reflected reads, served on both carriers.
//!
//! # What this is
//!
//! [`API_CALL_COMMAND`] (`cad_api_call`) is the plugin API *performing*, not
//! merely advertising. This wave serves five reflected reads from one snapshot:
//!
//! | namespace.operation | answer |
//! |---|---|
//! | `ApplicationServices.documentManager.mdiActiveDocument` | `{ "document": … or null }` |
//! | `ApplicationServices.documentManager.documents` | `{ "documents": [ … ] }` (0 or 1) |
//! | `DatabaseServices.database.revision` (`{ "database": "<id>" }`) | `{ "revision": <number> }` |
//! | `DatabaseServices.database.symbolTables` (`{ "database": "<id>" }`) | `{ "blockTable": …, "layerTable": …, "clayer": … }` |
//! | `EditorInput.editor.currentSelection` | `{ "objectIds": [ "<EntityId>", … ] }` |
//!
//! Every read is **derived**: the authoritative document stays `cad-db`'s, and
//! each answer is a projection of the host controller's own fields
//! ([`cad_app::PluginDocument`], its `SelectionSet`). Nothing here opens a
//! transaction, mutates the drawing or writes the mirror back.
//!
//! `editor.currentSelection` has no parameters. Its `objectIds` are the current
//! selection's `EntityId`s in selection order, as decimal strings. A selection
//! ref also carries an `InstancePath` and an optional `SubElementId`, but this
//! read can only name the entity: every selected ref is included (never dropped
//! silently) and repeated ids are deduplicated, first occurrence first. Instance
//! and sub-element identity is therefore **not representable** in this read yet —
//! the list is the distinct `EntityId`s, not the distinct refs.
//!
//! The descriptor rows in `api/plugin-api.json` list these five reads as
//! `supported` (the same JSON is what `cad_api_status` serves); the
//! interactive prompts and the write lane are served by `cad_api_submit` /
//! `cad_api_poll`, not here.
//!
//! # Refusals are explicit
//!
//! * an unknown/unimplemented operation is
//!   `unsupported-runtime: cad_api.<namespace>.<operation>` — the same
//!   machine-readable marker shape the rest of the wire uses for "this carrier
//!   does not perform that". It is checked **first**, before any snapshot or
//!   argument check;
//! * **no snapshot yet** (the desktop owner-tick mirror has not been populated)
//!   is [`CAD_WAITING`], the shared "ask again after a tick" word. A snapshot
//!   that exists but holds no document is *not* waiting: the document reads
//!   answer their real "nothing open" value (`{ "document": null }`,
//!   `{ "documents": [] }`) and the document-scoped reads (`revision`,
//!   `symbolTables`, `editor.currentSelection`) refuse
//!   [`API_CALL_NO_DOCUMENT`];
//! * a database request (`revision`, `symbolTables`) whose `parameters.database`
//!   is missing, not a string, or not the snapshot's database id is
//!   [`API_CALL_INVALID_ARGUMENT_DATABASE`].
//!
//! An empty namespace or operation is simply an operation that is not served, so
//! it takes the first refusal. It is **never** answered as an empty success.
//!
//! # The wire shapes
//!
//! ```json
//! { "document": { "id": "<DocumentId>", "name": "<label>", "isReadOnly": false,
//!                 "database": { "id": "<DatabaseId>", "version": "<revision>" } } }
//! { "documents": [ <the same descriptor> ] }
//! { "revision": <number> }
//! { "blockTable": { "name": "blocks", "records": [ { "name": "…", "isLayout": false,
//!                    "origin": [x, y, z] } ] },
//!   "layerTable": { "name": "layers", "records": [ { "name": "0",
//!                    "color": { "aci": 7, "rgb": "#ffffff" }, "visible": true,
//!                    "locked": false, "frozen": false, "linetype": "Continuous" } ] },
//!   "clayer": "0" }
//! { "objectIds": [ "12", "13" ] }
//! ```
//!
//! `mdiActiveDocument` is `{ "document": null }` when the document manager exists
//! but holds no document; `documents` is then `{ "documents": [] }`. An empty
//! selection is `{ "objectIds": [] }` — a fact, not a refusal. The reply
//! envelope is [`CadApiOutcome`]: `ok` plus exactly one of `value`/`error` (the
//! absent half is omitted, never `null`).

#![allow(unused_imports, unused_macros)]
use serde::Serialize;
use serde_json::{json, Value};

use super::wire::CAD_WAITING;

mod api_call_camera;
mod api_call_command;
mod api_call_symbol_tables;
#[cfg(test)]
mod tests;
pub use api_call_camera::{
    api_call_camera, CadApiCamera, CadApiProjection, API_CALL_CAMERA, API_CALL_CAPTURE,
    API_CALL_SET_CAMERA,
};
pub use api_call_command::{
    api_call_document, api_call_documents, api_call_error, api_call_invalid_argument,
    api_call_revision, api_call_selection, api_call_unknown, api_call_unknown_object,
    api_call_unsupported_variant, validate_request_id, CadApiBlockRecord, CadApiDocument,
    CadApiLayerRecord, CadApiOutcome, CadApiResults, CadApiSnapshot, CadApiSubmission,
    CadApiSymbolTables, API_CALL_COMMAND, API_CALL_CURRENT_SELECTION, API_CALL_DATABASE_NAMESPACE,
    API_CALL_DOCUMENTS, API_CALL_EDITOR_NAMESPACE, API_CALL_GET_OBJECT, API_CALL_GET_OBJECT_ID,
    API_CALL_INVALID_ARGUMENT_DATABASE, API_CALL_MDI_ACTIVE_DOCUMENT, API_CALL_NAMESPACE,
    API_CALL_NO_DOCUMENT, API_CALL_REVISION, API_CALL_REVISION_CONFLICT, API_CALL_SET_SELECTION,
    API_CALL_SYMBOL_TABLES, API_CALL_TRANSACTION_COMMIT, API_CALL_UNKNOWN, API_SUBMIT_DUPLICATE,
    API_SUBMIT_INVALID_REQUEST, API_SUBMIT_QUEUE_FULL, CAD_API_RESULT_CAP, CAD_API_SUBMIT_CAP,
};
pub(crate) use api_call_command::{
    requested_database, API_CALL_INCOMPLETE_SNAPSHOT, API_CALL_INVALID_SNAPSHOT, REQUEST_ID_MAX_LEN,
};
pub use api_call_symbol_tables::{api_call_symbol_tables, dispatch_api_call};
pub(crate) use api_call_symbol_tables::{served_operation, symbol_tables_value, ServedOperation};
