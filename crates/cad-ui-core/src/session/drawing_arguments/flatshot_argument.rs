//! `FLATSHOT REPLACE` / `FLATSHOT EXPORT <path.dxf>` typed lines (Round 63).
//!
//! The grammar lives in `cad-app::parse_flatshot_argument` so the session and
//! the command authority cannot drift; this module only dispatches:
//!
//! * `REPLACE` runs the ordinary `CommandId::FlatShot` funnel with the
//!   `FlatShot { mode: Replace }` payload (Work-only: a Viewer session is
//!   refused by the command's own handler, zero write);
//! * `EXPORT <path.dxf>` runs the same funnel with the `Export { path }`
//!   payload (Viewer-legal like `EXPORTPDF`/`ATTOUT`: it writes no drawing
//!   state), takes the bounded DXF bytes from `Application::take_flatshot_output`
//!   and writes them through `HostResources::write_named_file`. A host without
//!   a writable filesystem answers the stable `unsupported-runtime: flatshot`
//!   marker; a failed atomic write is `flatshot.write_failed`; the drawing was
//!   never modified either way.
//!
//! A malformed line (`flatshot.argument`) or a bad destination
//! (`flatshot.path`) is refused before any command runs or any file is written.

use std::path::Path;

use cad_app::{CommandId, CommandPayload, FlatShotInput, FlatShotMode};
use cad_platform::NamedFileError;

use super::super::commands::FLATSHOT_SELECTOR;
use super::super::diagnostics::cad_error_text;

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: flatshot (this carrier has no writable filesystem); nothing \
             was written"
                .to_string()
        }
        other => format!("flatshot.write_failed: {path}: {other}; nothing was written"),
    }
}

impl super::super::CadSession {
    /// Apply one typed `FLATSHOT <option>` line (`REPLACE` or `EXPORT <path>`).
    pub(crate) fn flatshot_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let mode = match cad_app::parse_flatshot_argument(argument, text) {
            Ok(mode) => mode,
            Err(reason) => return self.refuse_argument(reason),
        };
        match mode {
            FlatShotMode::Replace => self.dispatch_typed_argument(
                FLATSHOT_SELECTOR,
                CommandId::FlatShot,
                CommandPayload::FlatShot(FlatShotInput { mode }),
            ),
            FlatShotMode::Export { .. } => self.flatshot_export_argument(mode),
            // The parser only returns Replace/Export; keep the match total
            // without inventing an Insert path (the bare name never reaches
            // this argument dispatch).
            FlatShotMode::Insert => Err(cad_app::flatshot_argument_reason(text)),
        }
    }

    /// `FLATSHOT EXPORT <path.dxf>`: compute the bounded ASCII DXF through the
    /// command funnel and write it through the host named-file channel.
    fn flatshot_export_argument(&self, mode: FlatShotMode) -> Result<(), String> {
        if !matches!(mode, FlatShotMode::Export { .. }) {
            return Err(cad_app::flatshot_argument_reason("EXPORT"));
        }
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::FlatShot)
        {
            return Err(cad_error_text(&error));
        }
        if let Err(error) = self.core.command(
            CommandId::FlatShot,
            CommandPayload::FlatShot(FlatShotInput { mode }),
        ) {
            let message = cad_error_text(&error);
            *self.error.borrow_mut() = Some(message.clone());
            return Err(message);
        }
        let output = {
            let mut controller = self.core.controller.borrow_mut();
            controller.application.take_flatshot_output()
        };
        let Some(output) = output else {
            let reason = "flatshot.export_failed: the FLATSHOT EXPORT command produced no export \
                          bytes; nothing was written"
                .to_string();
            *self.error.borrow_mut() = Some(reason.clone());
            return Err(reason);
        };
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&output.path), &output.bytes)
        {
            let reason = write_reason(&output.path, &error);
            *self.error.borrow_mut() = Some(reason.clone());
            return Err(reason);
        }
        self.core.record_command(FLATSHOT_SELECTOR);
        *self.error.borrow_mut() = None;
        let line = format!(
            "FLATSHOT EXPORT: wrote {} bytes of bounded ASCII DXF to {} ({} visible + {} hidden \
             member(s), {} exact curve(s)); the drawing was not modified",
            output.bytes.len(),
            output.path,
            output.visible,
            output.hidden,
            output.exact,
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }
}
