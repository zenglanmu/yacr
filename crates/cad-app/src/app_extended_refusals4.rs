//! Wave 4 **named refusals** for the extended command batch.
//!
//! Five of these AutoCAD 2026 names describe features this build has no model or
//! API for: block scaling/replacement and Region geometry. `SPLINEDIT`
//! graduated to real bounded NURBS edits (`crate::app_splinedit`); its bare
//! selector refuses with `splinedit.argument`,
//! `ELEVATE` elevates the degree exactly and the unimplemented `FIT` option
//! keeps `splinedit.unsupported`.
//! `WBLOCK` / `-WBLOCK` graduated to a
//! typed block-definition export (`crate::app_wblock`); their **bare** selector
//! keeps the published `wblock.unsupported` refusal because the interactive
//! Select objects / Whole drawing / Insertion base prompts are not implemented.
//! `BSAVE` / `BSAVEAS` graduated in Round 63 to real block-editor saves
//! (`crate::app_block_edit`): `BSAVE` writes the working set back into the
//! definition and keeps the session open; `BSAVEAS <new-name>` writes it as a
//! new named definition and switches the session. Both are Work-only and name
//! their `bsave.*` / `bsaveas.*` refusals.
//!
//! `MINSERT`, `ADDSELECTED` and `MLEDIT`/`-MLEDIT` graduated to real entity
//! writes (2026-11-12); the two-LINE multiline edit lives in
//! [`crate::app_drawing::mledit`] and is no longer part of this refusal table.
//! `CLIP` and `CLIPIT` graduated on 2026-11-15: both write the existing
//! `ImageClip`/`BlockClip` models through [`crate::app_drawing::clip_edit`]
//! instead of refusing. `CHSPACE` graduated on 2026-11-16: it moves entities
//! between model and paper space through the active viewport's resolved
//! transform (`crate::app_layout::chspace`), routed through
//! [`Application::extended_paper_write`] with the other paper-space writes.
//!
//! Each name is admitted by the vocabulary and then refused with
//! `CadError::Unsupported` carrying a **stable** reason string. A refusal writes
//! nothing, bumps no revision and records no `cad-history` entry, so every one
//! of these stays Viewer-legal. A caller payload is refused first with
//! `require_none_payload`, so a malformed request never reaches the
//! feature-specific reason.

use super::*;
use crate::app_utility::require_none_payload;

impl Application {
    /// Refuse one Wave 4 command with its stable reason string.
    pub(crate) fn extended_refusal4(
        &mut self,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        let name = ext.selector();
        require_none_payload(command, name)?;
        Err(CadError::Unsupported(reason(ext)))
    }
}

/// The stable refusal reason for one Wave 4 command.
///
/// These strings are contract-tested and published in
/// `docs/autocad-2026-command-coverage.md`; changing one is a behaviour change.
pub(crate) fn reason(ext: ExtendedCommandId) -> String {
    let text = match ext {
        ExtendedCommandId::BScale => {
            "bscale.unsupported: BSCALE needs a factor and an insertion reference; use SCALE on \
             the selected insert"
        }
        ExtendedCommandId::BlockReplace => {
            "blockreplace.unsupported: BLOCKREPLACE needs two block definitions; this build has \
             no block-replace editor"
        }
        ExtendedCommandId::BReplace => {
            "breplace.unsupported: BREPLACE needs two block definitions; this build has no \
             block-replace editor"
        }
        ExtendedCommandId::DashBReplace => {
            "-breplace.unsupported: BREPLACE needs two block definitions; this build has no \
             block-replace editor"
        }
        ExtendedCommandId::Region => "region.unsupported: this build has no Region geometry model",
        ExtendedCommandId::WBlock => {
            "wblock.unsupported: writing a block definition to a separate drawing file is not \
             implemented"
        }
        ExtendedCommandId::DashWBlock => {
            "-wblock.unsupported: writing a block definition to a separate drawing file is not \
             implemented"
        }
        other => {
            return format!(
                "{}: this command is not a Wave 4 refusal",
                other.selector().to_ascii_lowercase()
            )
        }
    };
    text.to_string()
}
