//! `LOADFAMILY <path.rfa>` / `LOADFAMILYTYPE <path.rfa> <type-name>`: load one
//! Revit family's `PartAtom` metadata into the open document's BIM definitions.
//!
//! The split mirrors `DESIGNTABLEIMPORT`:
//!
//! * the **session** owns the typed path grammar (one trimmed `.rfa`/`.rft`
//!   path with no control characters; `LOADFAMILYTYPE` splits the path at the
//!   first token ending in `.rfa`/`.rft` and keeps the rest as the exact type
//!   name), the Work-mode authorization gate, the host read through
//!   `HostResources::read_named_file` and the status/error channel; the session
//!   stays filesystem-free;
//! * the **command layer** parses the bytes with `cad-connector-rvt` (when the
//!   `formats-rvt` feature is compiled) and merges the type rows into
//!   `tables/bim-definitions.json` as one revision and one undo step
//!   (`cad_app::Application::load_family`).
//!
//! Stable refusals: `loadfamily.path` (argument outside the grammar),
//! `unsupported-runtime: loadfamily` (no filesystem), `loadfamily.read: cannot
//! read <path>: <reason>`, `loadfamily.parse` (not a readable family),
//! `loadfamily.empty` (no named/valid type), `loadfamily.type_missing` (the
//! requested type name is absent). Success reports the app diagnostic
//! `loadfamily.applied` (family name, added/updated/skipped counts and the type
//! names) and sets `LOADFAMILY: loaded family metadata from <path>` on the
//! shared status line.

use std::path::Path;

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// Stable selector for the whole-family typed line (also the command-log name).
pub const LOADFAMILY_SELECTOR: &str = "LOADFAMILY";
/// Stable selector for the one-type typed line (also the command-log name).
pub const LOADFAMILYTYPE_SELECTOR: &str = "LOADFAMILYTYPE";

fn has_family_extension(path: &str) -> bool {
    let Some(extension) = Path::new(path).extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    extension.eq_ignore_ascii_case("rfa") || extension.eq_ignore_ascii_case("rft")
}

/// Parse `LOADFAMILY <path.rfa>`: the whole trimmed remainder is the path (it
/// may contain spaces, like `DESIGNTABLEIMPORT`).
pub fn parse_load_family_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.chars().any(char::is_control) || !has_family_extension(path) {
        return None;
    }
    Some(path.to_string())
}

/// Parse `LOADFAMILYTYPE <path.rfa> <type-name>`.
///
/// The path may itself contain spaces, so the path ends at the first
/// whitespace boundary at which the preceding text ends in `.rfa`/`.rft`; the
/// trimmed remainder is the exact type name (spaces preserved inside it). Both
/// parts must be non-empty and the whole argument must contain no control
/// characters.
pub fn parse_load_family_type_argument(argument: &str) -> Option<(String, String)> {
    let text = argument.trim();
    if text.is_empty() || text.chars().any(char::is_control) {
        return None;
    }
    let split = text.char_indices().find_map(|(index, ch)| {
        if !ch.is_whitespace() {
            return None;
        }
        let path = text[..index].trim_end();
        has_family_extension(path).then_some(index)
    })?;
    let path = text[..split].trim();
    let type_name = text[split..].trim();
    if path.is_empty() || type_name.is_empty() || !has_family_extension(path) {
        return None;
    }
    Some((path.to_string(), type_name.to_string()))
}

/// The stable refusal for an argument outside the `LOADFAMILY` grammar.
pub fn load_family_path_reason(text: &str, selector: &str) -> String {
    if selector == LOADFAMILYTYPE_SELECTOR {
        format!(
            "loadfamily.path: `{}` has no family path and type name; LOADFAMILYTYPE needs \
             `<path.rfa|rft> <type-name>` with no control characters",
            text.trim()
        )
    } else {
        format!(
            "loadfamily.path: `{}` has no source path; LOADFAMILY needs one path ending in \
             `.rfa` or `.rft` with no control characters",
            text.trim()
        )
    }
}

fn load_family_read_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => "\
unsupported-runtime: loadfamily (this host has no filesystem for a user-named file; \
LOADFAMILY/LOADFAMILYTYPE import nothing)"
            .to_string(),
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("loadfamily.read: cannot read {path}: {reason}")
        }
    }
}

impl CadSession {
    /// Apply one typed `LOADFAMILY`/`LOADFAMILYTYPE` line.
    pub(super) fn load_family_argument(
        &self,
        selector: &str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let (path, type_name) = if selector == LOADFAMILYTYPE_SELECTOR {
            match parse_load_family_type_argument(argument) {
                Some((path, type_name)) => (path, Some(type_name)),
                None => return self.refuse_load_family(load_family_path_reason(text, selector)),
            }
        } else if selector == LOADFAMILY_SELECTOR {
            match parse_load_family_argument(argument) {
                Some(path) => (path, None),
                None => return self.refuse_load_family(load_family_path_reason(text, selector)),
            }
        } else {
            return self.refuse_load_family(load_family_path_reason(text, selector));
        };
        let command_id = if type_name.is_some() {
            CommandId::Extended(ExtendedCommandId::LoadFamilyType)
        } else {
            CommandId::Extended(ExtendedCommandId::LoadFamily)
        };
        if let Err(error) = self.core.controller.borrow().session.authorize(command_id) {
            return self.refuse_load_family(cad_error_text(&error));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(&path)) {
            Ok(bytes) => bytes.to_vec(),
            Err(error) => return self.refuse_load_family(load_family_read_reason(&path, &error)),
        };
        self.core.record_command(selector);
        match self.core.command(
            command_id,
            CommandPayload::LoadFamily(cad_app::LoadFamilyCommand {
                path: path.clone(),
                bytes,
                type_name,
            }),
        ) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                let line = format!("{selector}: loaded family metadata from {path}");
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

    /// Refuse a family load and surface the reason on the shared status channel
    /// so a stale success notice cannot mask it.
    fn refuse_load_family(&self, reason: String) -> Result<(), String> {
        let _ = self.core.set_external_status(reason.clone());
        self.refuse_argument(reason)
    }
}
