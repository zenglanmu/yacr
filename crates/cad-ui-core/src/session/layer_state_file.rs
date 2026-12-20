//! `LAYERSTATE EXPORT <name> <path.las>` and `LAYERSTATE IMPORT <path.las>
//! [REPLACE]`: the `.las` file half of the named layer-state store.
//!
//! The same split the other user-named-file commands use:
//!
//! * the **session** owns the typed grammar, the extension check, the
//!   authorization gate and the `.las` bytes/decoding; it stays
//!   filesystem-free and asks [`cad_host::HostResources`] for the file;
//! * the **host strategy** reads/writes through `cad_platform` (bounded and
//!   atomic on native hosts; a runtime without a filesystem answers
//!   `unsupported-runtime: layerstate-...`);
//! * the **command layer** validates every `.las` layer/linetype against the
//!   authoritative drawing and installs the state in one session-store upsert
//!   (`LAYERSTATE IMPORT`).
//!
//! `LAYERSTATE EXPORT` is read-only for the drawing: it resolves the selected
//! state, verifies the captured layer ids still exist, encodes only representable
//! attributes (the encoder refuses true-colour, non-opaque, xref-dependent and
//! missing-linetype rows by name), writes atomically and reports the actual
//! written byte count on the status line with the stable
//! `layerstate.exported: {...}` prefix the Layer States Manager reads back.
//!
//! `LAYERSTATE IMPORT` reads and strictly decodes the whole file **before**
//! dispatching the command. A successful import is one `LayerStates` write:
//! no layer-table row is touched, no revision is bumped and no undo step is
//! recorded (the same semantics as `LAYERSTATE SAVE`; the store is persisted
//! in the drawing's `.ymodel` header on the next save). A same-name conflict
//! without `REPLACE`, a full store, a missing drawing layer/linetype or a
//! malformed file refuse before that write.

use std::path::Path;

use cad_app::{
    decode_layer_state_las, encode_layer_state_las, CommandId, CommandPayload, LasLayerData,
    LayerStateCommand, LayerStateImportCommand,
};
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

fn has_las_extension(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("las"))
}

fn path_refusal(prefix: &str, text: &str) -> String {
    format!(
        "layerstate.path: `{}` is not a .las path; {prefix} needs one path ending in `.las`",
        text.trim()
    )
}

fn export_write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => "\
unsupported-runtime: layerstate-export (this host has no filesystem for a user-named file; \
LAYERSTATE EXPORT writes nothing)"
            .to_string(),
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("layerstate.export_write_failed: {path}: {reason}")
        }
    }
}

fn import_read_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => "\
unsupported-runtime: layerstate-import (this host has no filesystem for a user-named file; \
LAYERSTATE IMPORT imports nothing)"
            .to_string(),
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("layerstate.import_read_failed: {path}: {reason}")
        }
    }
}

impl CadSession {
    /// Apply the file half of one typed `LAYERSTATE EXPORT <name> <path.las>`.
    pub(super) fn layer_state_export(&self, name: &str, path: &str) -> Result<(), String> {
        if !has_las_extension(path) {
            return self.refuse_file(path_refusal("LAYERSTATE EXPORT", path));
        }
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::LayerState)
        {
            return self.refuse_file(cad_error_text(&error));
        }
        let snapshot = {
            let controller = self.core.controller.borrow();
            controller.session.layer_states.resolve(name).cloned()
        };
        let Some(snapshot) = snapshot else {
            return self.refuse_file(format!(
                "layerstate.unknown_name: no named layer state is called '{name}'"
            ));
        };
        let drawing = self.core.controller.borrow().drawing();
        let Some(drawing) = drawing else {
            return self.refuse_file(
                "layerstate.export_no_document: no drawing is open; nothing was written".into(),
            );
        };
        let active_layer = match drawing.layer(snapshot.active_layer) {
            Some(layer) => layer.name.clone(),
            None => {
                return self.refuse_file(format!(
                    "layerstate.dangling_active_layer: the state '{name}' names active layer {} \
                     which no longer exists; nothing was written",
                    snapshot.active_layer.0
                ))
            }
        };
        let mut layers = Vec::with_capacity(snapshot.attributes.len());
        for (id, attributes) in &snapshot.attributes {
            let Some(layer) = drawing.layer(*id) else {
                return self.refuse_file(format!(
                    "layerstate.dangling_layer: the state '{name}' names layer {} which no longer \
                     exists; nothing was written",
                    id.0
                ));
            };
            if !attributes
                .linetype
                .eq_ignore_ascii_case(cad_db::DEFAULT_LINETYPE_NAME)
                && !drawing
                    .linetypes()
                    .any(|entry| entry.name.eq_ignore_ascii_case(&attributes.linetype))
            {
                return self.refuse_file(format!(
                    "layerstate.export_missing_linetype: layer '{}' names linetype '{}' which \
                     this drawing does not define; nothing was written",
                    layer.name, attributes.linetype
                ));
            }
            layers.push(LasLayerData {
                name: layer.name.clone(),
                attributes: attributes.clone(),
            });
        }
        let bytes = match encode_layer_state_las(
            &snapshot.name,
            &snapshot.description,
            snapshot.restore_mask,
            snapshot.space_raw,
            &active_layer,
            &layers,
        ) {
            Ok(bytes) => bytes,
            Err(error) => {
                return self.refuse_file(format!(
                    "layerstate.export_refused: state '{name}' cannot be written as a single-state \
                     .las file: {error}"
                ))
            }
        };
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(path), bytes.as_slice())
        {
            return self.refuse_file(export_write_reason(path, &error));
        }
        self.core
            .record_command(super::commands::LAYERSTATE_SELECTOR);
        *self.error.borrow_mut() = None;
        let status = serde_json::json!({
            "name": snapshot.name,
            "path": path,
            "bytes": bytes.len(),
        });
        let _ = self
            .core
            .set_external_status(format!("layerstate.exported: {status}"));
        Ok(())
    }

    /// Apply the file half of one typed `LAYERSTATE IMPORT <path.las> [REPLACE]`.
    pub(super) fn layer_state_import(&self, path: &str, replace: bool) -> Result<(), String> {
        if !has_las_extension(path) {
            return self.refuse_file(path_refusal("LAYERSTATE IMPORT", path));
        }
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::LayerState)
        {
            return self.refuse_file(cad_error_text(&error));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(path)) {
            Ok(bytes) => bytes,
            Err(error) => return self.refuse_file(import_read_reason(path, &error)),
        };
        let state = match decode_layer_state_las(&bytes) {
            Ok(state) => state,
            Err(error) => {
                return self.refuse_file(format!("layerstate.import_invalid: {path}: {error}"))
            }
        };
        let name = state.name.clone();
        let payload =
            CommandPayload::LayerState(LayerStateCommand::Import(LayerStateImportCommand {
                state,
                replace,
            }));
        self.core
            .record_command(super::commands::LAYERSTATE_SELECTOR);
        match self.core.command(CommandId::LayerState, payload) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                let status = serde_json::json!({
                    "name": name,
                    "path": path,
                    "replace": replace,
                });
                let _ = self
                    .core
                    .set_external_status(format!("layerstate.imported: {status}"));
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                let _ = self.core.set_external_status(text.clone());
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Refuse a file command and also surface the reason as the host status, so
    /// a stale `layerstate.exported`/`imported` notice cannot mask a later
    /// refusal on the shared `cad_status.error` channel.
    fn refuse_file(&self, reason: String) -> Result<(), String> {
        let _ = self.core.set_external_status(reason.clone());
        self.refuse_argument(reason)
    }
}
