//! `LINKIFC <path.ifc>` / `LINKIFCMODEL <path.ifc>` /
//! `LINKREVIT <path.rvt|rte>` / `LINKREVITMODEL <path.rvt|rte>`: link one
//! external IFC or Revit model into the open document.
//!
//! The split mirrors the other user-named-file commands (`LOADFAMILY`,
//! `DESIGNTABLEIMPORT`):
//!
//! * the **session** owns the typed path grammar (one trimmed path with no
//!   control characters; `.ifc` for the two IFC selectors, `.rvt`/`.rte` for
//!   the two Revit selectors, all case-insensitive), the Work-mode
//!   authorization gate, the host file read through
//!   `HostResources::read_named_file` and the status/error channel; the session
//!   stays filesystem-free;
//! * the **command layer** parses the bytes and owns the link-table write
//!   (`cad_app::Application::link_ifc` / `link_revit`).
//!
//! Stable refusals: `link.path` (argument outside the grammar; missing, empty,
//! control characters or a wrong extension), `unsupported-runtime: link` (no
//! filesystem), `link.read: cannot read <path>: <reason>`. Success reports the
//! path on the shared status line as `<selector>: linked model from <path>`
//! and records the selector in the command log; a failure surfaces the command
//! layer's diagnostic on the shared status channel and in the session error.

use std::path::Path;

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// Stable selector for the whole-model IFC typed line (also the command-log name).
pub const LINKIFC_SELECTOR: &str = "LINKIFC";
/// Stable selector for the model-only IFC typed line (also the command-log name).
pub const LINKIFCMODEL_SELECTOR: &str = "LINKIFCMODEL";
/// Stable selector for the whole-model Revit typed line (also the command-log name).
pub const LINKREVIT_SELECTOR: &str = "LINKREVIT";
/// Stable selector for the model-only Revit typed line (also the command-log name).
pub const LINKREVITMODEL_SELECTOR: &str = "LINKREVITMODEL";

/// Which external-model family a selector links.
#[derive(Clone, Copy)]
enum LinkModelKind {
    Ifc,
    Revit,
}

fn has_ifc_extension(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ifc"))
}

fn has_revit_extension(path: &str) -> bool {
    let Some(extension) = Path::new(path).extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    extension.eq_ignore_ascii_case("rvt") || extension.eq_ignore_ascii_case("rte")
}

fn parse_link_model_argument(argument: &str, kind: LinkModelKind) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.chars().any(char::is_control) {
        return None;
    }
    let accepted = match kind {
        LinkModelKind::Ifc => has_ifc_extension(path),
        LinkModelKind::Revit => has_revit_extension(path),
    };
    accepted.then(|| path.to_string())
}

/// Parse `LINKIFC <path.ifc>`: the whole trimmed remainder is the path (it may
/// contain spaces).
pub fn parse_link_ifc_argument(argument: &str) -> Option<String> {
    parse_link_model_argument(argument, LinkModelKind::Ifc)
}

/// Parse `LINKIFCMODEL <path.ifc>`: the same single-path grammar as
/// `LINKIFC` (no second argument is split off).
pub fn parse_link_ifc_model_argument(argument: &str) -> Option<String> {
    parse_link_model_argument(argument, LinkModelKind::Ifc)
}

/// Parse `LINKREVIT <path.rvt|rte>`: the whole trimmed remainder is the path.
pub fn parse_link_revit_argument(argument: &str) -> Option<String> {
    parse_link_model_argument(argument, LinkModelKind::Revit)
}

/// Parse `LINKREVITMODEL <path.rvt|rte>`: the same single-path grammar as
/// `LINKREVIT`.
pub fn parse_link_revit_model_argument(argument: &str) -> Option<String> {
    parse_link_model_argument(argument, LinkModelKind::Revit)
}

/// The stable refusal for an argument outside the link path grammar.
pub fn link_path_reason(text: &str, selector: &str) -> String {
    let expected = if selector == LINKIFC_SELECTOR || selector == LINKIFCMODEL_SELECTOR {
        "`.ifc`"
    } else {
        "`.rvt` or `.rte`"
    };
    format!(
        "link.path: `{}` has no model path; {selector} needs one path ending in {expected} \
         with no control characters",
        text.trim()
    )
}

fn link_read_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => "\
unsupported-runtime: link (this host has no filesystem for a user-named file; \
LINKIFC/LINKIFCMODEL/LINKREVIT/LINKREVITMODEL link nothing)"
            .to_string(),
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("link.read: cannot read {path}: {reason}")
        }
    }
}

/// Resolve the selector to its extended command id and model family.
fn link_command(selector: &str) -> Option<(ExtendedCommandId, LinkModelKind)> {
    match selector {
        LINKIFC_SELECTOR => Some((ExtendedCommandId::LinkIfc, LinkModelKind::Ifc)),
        LINKIFCMODEL_SELECTOR => Some((ExtendedCommandId::LinkIfcModel, LinkModelKind::Ifc)),
        LINKREVIT_SELECTOR => Some((ExtendedCommandId::LinkRevit, LinkModelKind::Revit)),
        LINKREVITMODEL_SELECTOR => Some((ExtendedCommandId::LinkRevitModel, LinkModelKind::Revit)),
        _ => None,
    }
}

impl CadSession {
    /// Apply one typed `LINKIFC`/`LINKIFCMODEL`/`LINKREVIT`/`LINKREVITMODEL`
    /// line.
    pub(super) fn link_model_argument(
        &self,
        selector: &str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some((command_id, kind)) = link_command(selector) else {
            return self.refuse_link_model(link_path_reason(text, selector));
        };
        let parsed = match selector {
            LINKIFC_SELECTOR => parse_link_ifc_argument(argument),
            LINKIFCMODEL_SELECTOR => parse_link_ifc_model_argument(argument),
            LINKREVIT_SELECTOR => parse_link_revit_argument(argument),
            LINKREVITMODEL_SELECTOR => parse_link_revit_model_argument(argument),
            _ => None,
        };
        let Some(path) = parsed else {
            return self.refuse_link_model(link_path_reason(text, selector));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(command_id))
        {
            return self.refuse_link_model(cad_error_text(&error));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(&path)) {
            Ok(bytes) => bytes.to_vec(),
            Err(error) => return self.refuse_link_model(link_read_reason(&path, &error)),
        };
        let payload = match kind {
            LinkModelKind::Ifc => CommandPayload::LinkIfc(cad_app::LinkIfcCommand {
                path: path.clone(),
                bytes,
            }),
            LinkModelKind::Revit => CommandPayload::LinkRevit(cad_app::LinkRevitCommand {
                path: path.clone(),
                bytes,
            }),
        };
        self.core.record_command(selector);
        match self.core.command(CommandId::Extended(command_id), payload) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                let line = format!("{selector}: linked model from {path}");
                let _ = self.core.set_external_status(line);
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

    /// Refuse a link command and surface the reason on the shared status
    /// channel so a stale success notice cannot mask it.
    fn refuse_link_model(&self, reason: String) -> Result<(), String> {
        let _ = self.core.set_external_status(reason.clone());
        self.refuse_argument(reason)
    }
}
