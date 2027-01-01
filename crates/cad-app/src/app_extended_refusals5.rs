//! Wave 5 **named refusals** over the attribute and xref surfaces.
//!
//! Twelve AutoCAD 2026 names remain after the block-attribute command family
//! graduated, the typed `ATTOUT <path.csv>` / `ATTIN <path.csv>` file lanes
//! graduated and the typed `ATTEXT` / `-EATTEXT` / `EATTEXT` extraction lanes
//! graduated: the command-line extraction spelling kept as a refusal
//! (`-ATTEXT`), entity XDATA, xref bind/insert, external-reference/underlay
//! attachment and an xref editing session. The in-drawing definition/value
//! commands live in `app_drawing::attribute_commands`, and the typed file lanes
//! live in `cad-ui-core`'s session (their legacy bare-selector answers below
//! are what a **bare** direct API caller sees; the typed lanes never reach
//! these fallbacks):
//!
//! * `ATTIN` — `attin.unsupported` (bare fallback; typed `ATTIN <path.csv>` is real);
//! * `ATTOUT` — `attout.unsupported` (bare fallback; typed `ATTOUT <path.csv>` is real);
//! * `ATTEXT` / `EATTEXT` / `-EATTEXT` — `attext.needs_path` /
//!   `eatttext.needs_path` / `-eatttext.needs_path` (bare fallback; the typed
//!   `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]` forms are real);
//! * `-ATTEXT` — `-attext.unsupported` (no typed lane in this build; use
//!   `ATTEXT` or `-EATTEXT`).
//!
//! (`CLASSICXREF` graduated out of this batch: it is a real read-only xref
//! report plus the chrome-local classic panel.)
//!
//! Each name is admitted by the vocabulary and then refused with
//! `CadError::Unsupported` carrying a **stable** reason string. A refusal writes
//! nothing, bumps no revision and records no `cad-history` entry, so every one of
//! these stays Viewer-legal. A caller payload is refused first with
//! `require_none_payload`, so a malformed request never reaches the
//! feature-specific reason.

use super::*;
use crate::app_utility::require_none_payload;

impl Application {
    /// Refuse one Wave 5 command with its stable reason string.
    pub(crate) fn extended_refusal5(
        &mut self,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        let name = ext.selector();
        require_none_payload(command, name)?;
        Err(CadError::Unsupported(reason(ext)))
    }
}

/// The stable refusal reason for one Wave 5 command.
///
/// These strings are contract-tested and published in
/// `docs/autocad-2026-command-coverage.md` and `docs/compatibility.md`; changing
/// one is a behaviour change.
pub(crate) fn reason(ext: ExtendedCommandId) -> String {
    let text = match ext {
        ExtendedCommandId::AttIn => {
            "attin.unsupported: importing attributes from an external file is not implemented"
        }
        ExtendedCommandId::AttOut => {
            "attout.unsupported: exporting attributes to an external file is not implemented"
        }
        ExtendedCommandId::AttExt => {
            "attext.needs_path: ATTEXT is a typed command-line extraction (`ATTEXT <path> \
             [CDF|SDF|DXF] [TEMPLATE <path>]`); an invocation without a destination path writes \
             nothing"
        }
        ExtendedCommandId::DashAttExt => {
            "-attext.unsupported: attribute extraction to a template/file is not implemented"
        }
        ExtendedCommandId::EAttExt => {
            "eatttext.needs_path: EATTEXT is a typed command-line extraction (`EATTEXT <path> \
             [CDF|SDF|DXF] [TEMPLATE <path>]`); an invocation without a destination path writes \
             nothing"
        }
        ExtendedCommandId::DashEAttExt => {
            "-eatttext.needs_path: -EATTEXT is a typed command-line extraction (`-EATTEXT <path> \
             [CDF|SDF|DXF] [TEMPLATE <path>]`); an invocation without a destination path writes \
             nothing"
        }
        ExtendedCommandId::XData => "xdata.unsupported: this database does not retain entity XDATA",
        ExtendedCommandId::XBind => "xbind.unsupported: this build has no xref bind/insert model",
        ExtendedCommandId::DashXBind => {
            "-xbind.unsupported: this build has no xref bind/insert model"
        }
        ExtendedCommandId::XAttach => {
            "xattach.unsupported: this build does not attach external drawings as xrefs"
        }
        ExtendedCommandId::Attach => {
            "attach.unsupported: this build does not attach external references or underlays"
        }
        ExtendedCommandId::DashAttach => {
            "-attach.unsupported: this build does not attach external references or underlays"
        }
        ExtendedCommandId::XOpen => "xopen.unsupported: this build has no xref editing session",
        other => {
            return format!(
                "{}: this command is not a Wave 5 refusal",
                other.selector().to_ascii_lowercase()
            )
        }
    };
    text.to_string()
}
