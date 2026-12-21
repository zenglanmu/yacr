//! Wave 13 command group: two real viewport-alignment writes and the named
//! refusals over plot styles, table block content, fields, remote text,
//! spelling, super-hatching and layer translation.
//!
//! `PSETUPIN`/`-PSETUPIN` are no longer refusals: they are page-setup writes in
//! the sibling report module and are therefore Work-only.
//!
//! `ALIGNSPACE` and `VPSYNC` graduated from refusals to real
//! `set_layout_viewports` writes (one layout patch, one revision, one undo
//! step); they live in `crate::app_layout::viewport_align` and are Work-only.
//! `TABLESTYLE` and `MATCHCELL` are no longer refusals: they are real table
//! writes in `crate::app_drawing::table_ops`, as is `TABLEDIT`'s merge form.
//! `TABLEEXPORT` is a typed command-line export (`crate::session::table_export`);
//! the bare IPC form has no destination path and refuses here by that name.
//! Every remaining name is refused with `CadError::Unsupported` carrying a stable
//! reason; a refusal writes nothing, bumps no revision and records no history.
//! All of them are Viewer-legal.

use super::*;
use crate::app_utility::require_none_payload;

impl Application {
    /// Handle one Wave 13 command: a real alignment write or its stable refusal.
    pub(crate) fn extended_w13_refusals(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        match ext {
            ExtendedCommandId::AlignSpace => self.align_space(session, command),
            ExtendedCommandId::VpSync => self.vp_sync(session, command),
            _ => {
                require_none_payload(command, ext.selector())?;
                Err(CadError::Unsupported(reason(ext)))
            }
        }
    }
}

fn reason(ext: ExtendedCommandId) -> String {
    let text = match ext {
        ExtendedCommandId::PlotStyleList => {
            "plotstyle.unsupported: named plot styles are not implemented (no CTB/STB table)"
        }
        ExtendedCommandId::DashPlotStyleList => {
            "-plotstyle.unsupported: named plot styles are not implemented (no CTB/STB table)"
        }
        ExtendedCommandId::ConvertPlotStyles => {
            "convertpstyles.unsupported: plot-style conversion is not implemented (no CTB/STB model)"
        }
        ExtendedCommandId::ConvertCtb => {
            "convertctb.unsupported: CTB conversion is not implemented (no CTB/STB model)"
        }
        ExtendedCommandId::ConvertGeneric => "convert.unsupported: generic object conversion is not implemented",
        ExtendedCommandId::TableExport => {
            "tableexport.needs_path: TABLEEXPORT is a typed command-line export \
(`TABLEEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing was written"
        }
        ExtendedCommandId::BimExport => {
            "bimexport.needs_path: BIMEXPORT is a typed command-line export \
(`BIMEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing was written"
        }
        ExtendedCommandId::DataExtraction => {
            "dataextraction.needs_path: DATAEXTRACTION is a typed command-line export \
(`DATAEXTRACTION <path.csv>`); an IPC invocation carries no destination path, so nothing was written"
        }
        ExtendedCommandId::TableInsert => {
            "tinsert.unsupported: no block-in-cell creation is implemented"
        }
        ExtendedCommandId::Field => {
            "field.unsupported: FIELD creation and the Field dialog are not modeled; fields are \
             imported from DXF/DWG TEXT/MTEXT hosts and updated manually with UPDATEFIELD \
             (automatic FIELDEVAL/FIELDDISPLAY is not modeled)"
        }
        ExtendedCommandId::RText => "rtext.unsupported: remote text is not implemented (no RTEXT model)",
        ExtendedCommandId::RTextEdit => {
            "rtedit.unsupported: remote text is not implemented (no RTEXT model)"
        }
        ExtendedCommandId::Spell => "spell.unsupported: no spell-check dictionary or model is implemented",
        ExtendedCommandId::SuperHatch => {
            "superhatch.unsupported: image/block-based super-hatching is not implemented"
        }
        // `ALIGNSPACE` and `VPSYNC` are dispatched above and never reach this
        // table; their old refusal strings are gone with the refusal.
        ExtendedCommandId::LayTrans => {
            "laytrans.unsupported: layer translation standards are not implemented"
        }
        other => {
            return format!(
                "{}: this command is not a Wave 13 refusal",
                other.selector().to_ascii_lowercase()
            )
        }
    };
    text.to_string()
}
