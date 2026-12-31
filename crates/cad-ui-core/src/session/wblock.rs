//! `WBLOCK` / `-WBLOCK`: write a standalone drawing file in one of three typed
//! modes:
//!
//! * `<block-name>` — one block definition (R55);
//! * `*` — the whole current drawing (written like Save-As/`EXPORT`);
//! * `SELECT` — the current model-space selection set.
//!
//! The typed form replaces the Wave 4 `wblock.unsupported` refusal for the
//! command-line shape only. AutoCAD's interactive prompts (Insertion base and
//! the dialog) are **not** implemented: a bare `WBLOCK` / `-WBLOCK` still
//! answers the published
//! `wblock.unsupported` / `-wblock.unsupported` refusal.
//!
//! Division of ownership matches `BOMEXPORT`:
//! * the **session** owns the typed line grammar, authorizes the selector,
//!   dispatches the typed payload through the one command funnel, consumes the
//!   export bytes and writes them through `HostResources::write_named_file`
//!   (a runtime without a filesystem answers `unsupported-runtime: wblock`);
//! * `cad-app` (`app_wblock`) owns the temporary block-only database and the
//!   connector export. The open drawing is never modified: no transaction, no
//!   revision bump, no history entry.
//!
//! Stable refusals before any write: `wblock.argument` (missing path / malformed
//! line), `wblock.block_name`, `wblock.path` (empty, control characters,
//! directory, no extension), `wblock.extension` (not `.dxf`/`.dwg`),
//! `wblock.unknown_block`, `wblock.unknown_nested_block`, `wblock.invalid_block`,
//! `wblock.selection_empty`, `wblock.foreign_document`,
//! `wblock.not_addressable`, `wblock.missing`, `wblock.selection_space`,
//! `wblock.export_failed`, `wblock.write_failed` and `unsupported-runtime:
//! wblock`. DWG is produced by the existing experimental lossy writer in every
//! mode.

use std::path::Path;

use cad_app::{
    CommandId, CommandPayload, ExtendedCommandId, WBlockCommand, WBlockFormat, WBlockMode,
};
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// The typed block-definition export selector.
pub const WBLOCK_SELECTOR: &str = "WBLOCK";
/// The command-line spelling of the same typed export.
pub const DASH_WBLOCK_SELECTOR: &str = "-WBLOCK";

/// One parsed typed `WBLOCK` / `-WBLOCK` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WBlockArguments {
    /// The mode selected by the first token.
    pub mode: WBlockMode,
    /// The block name for [`WBlockMode::Block`]; empty for the other modes.
    pub block: String,
    /// The destination path (trimmed; may contain spaces).
    pub path: String,
    /// The writer selected by the destination extension.
    pub format: WBlockFormat,
}

/// Parse `WBLOCK <block-name> <path.dxf|path.dwg>`, `WBLOCK * <path>` or
/// `WBLOCK SELECT <path>` (and their `-WBLOCK` spellings).
///
/// The first whitespace-delimited token selects the mode: `*` (whole drawing)
/// and `SELECT` (current selection, ASCII case-insensitive) are reserved mode
/// keywords; any other token is the block name (a name containing spaces is not
/// supported by this typed form). The whole trimmed remainder is the
/// destination path, which may contain spaces and follows the same rules in all
/// modes. The block-name and path grammars live in `cad-app`
/// (`wblock_block_name_reason` / `wblock_path_format`) so the session parser
/// and the command authority cannot drift.
pub fn parse_wblock_argument(argument: &str, text: &str) -> Result<WBlockArguments, String> {
    let trimmed = argument.trim();
    if trimmed.is_empty() {
        return Err(cad_app::wblock_argument_reason(text));
    }
    let Some(split) = trimmed.find(|character: char| character.is_whitespace()) else {
        return Err(cad_app::wblock_argument_reason(text));
    };
    let (block, rest) = trimmed.split_at(split);
    let path = rest.trim();
    if path.is_empty() {
        return Err(cad_app::wblock_argument_reason(text));
    }
    if block == "*" {
        let format = cad_app::wblock_path_format(path)?;
        return Ok(WBlockArguments {
            mode: WBlockMode::WholeDrawing,
            block: String::new(),
            path: path.to_string(),
            format,
        });
    }
    if block.eq_ignore_ascii_case("SELECT") {
        let format = cad_app::wblock_path_format(path)?;
        return Ok(WBlockArguments {
            mode: WBlockMode::Selection,
            block: String::new(),
            path: path.to_string(),
            format,
        });
    }
    if let Some(reason) = cad_app::wblock_block_name_reason(block) {
        return Err(reason);
    }
    let format = cad_app::wblock_path_format(path)?;
    Ok(WBlockArguments {
        mode: WBlockMode::Block,
        block: block.to_string(),
        path: path.to_string(),
        format,
    })
}

impl CadSession {
    /// Apply one typed `WBLOCK` / `-WBLOCK` line (block, `*` or `SELECT`).
    ///
    /// A malformed line is refused before IPC. A valid line dispatches the
    /// typed payload to `cad-app`; on success the returned bytes are written to
    /// the typed path through the host file channel. Only a successful write
    /// records the selector and reports the status line.
    pub(super) fn wblock_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let parsed = parse_wblock_argument(argument, text)?;
        let id = if selector == DASH_WBLOCK_SELECTOR {
            ExtendedCommandId::DashWBlock
        } else {
            ExtendedCommandId::WBlock
        };
        let options = {
            let controller = self.core.controller.borrow();
            if let Err(error) = controller.session.authorize(CommandId::Extended(id)) {
                return self.refuse_argument(cad_error_text(&error));
            }
            controller.export_options()
        };
        let payload = CommandPayload::WBlock(Box::new(WBlockCommand {
            mode: parsed.mode,
            block: parsed.block,
            path: parsed.path,
            options,
        }));
        if let Err(error) = self.core.command(CommandId::Extended(id), payload) {
            let message = cad_error_text(&error);
            *self.error.borrow_mut() = Some(message.clone());
            return Err(message);
        }
        let output = {
            let mut controller = self.core.controller.borrow_mut();
            controller.application.take_wblock_output()
        };
        let Some(output) = output else {
            let reason = "wblock.export_failed: the WBLOCK command produced no export bytes; \
                          nothing was written"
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
        self.core.record_command(selector);
        *self.error.borrow_mut() = None;
        let mut line = match output.mode {
            WBlockMode::Block => format!(
                "WBLOCK: wrote {} bytes of {} for block '{}' ({} block definition(s)) to {}; the \
                 drawing was not modified",
                output.bytes.len(),
                output.format.label(),
                output.block,
                output.block_count,
                output.path
            ),
            WBlockMode::WholeDrawing => format!(
                "WBLOCK: wrote {} bytes of {} for the whole drawing ({} model-space entities, {} \
                 block definition(s)) to {}; the drawing was not modified",
                output.bytes.len(),
                output.format.label(),
                output.entity_count,
                output.block_count,
                output.path
            ),
            WBlockMode::Selection => format!(
                "WBLOCK: wrote {} bytes of {} for {} selected entities ({} block definition(s)) \
                 to {}; the drawing was not modified",
                output.bytes.len(),
                output.format.label(),
                output.entity_count,
                output.block_count,
                output.path
            ),
        };
        if output.partial {
            line.push_str("; the export report is Partial (some content was converted or dropped)");
        }
        if output.experimental {
            line.push_str(
                "; DWG output is experimental and lossy and is NOT verified against any \
                 third-party CAD application",
            );
        }
        let _ = self.core.set_external_status(line);
        Ok(())
    }
}

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: wblock (this carrier has no writable filesystem); nothing was \
             written"
                .to_string()
        }
        other => format!("wblock.write_failed: {path}: {other}; nothing was written"),
    }
}
