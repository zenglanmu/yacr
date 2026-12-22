//! The typed `-XREF DETACH|UNLOAD|BIND|INSERT|RELOAD|PATH|ATTACH` line: the runtime
//! external-reference write grammar.
//!
//! `-XREF` stays the canonical selector; `DETACH`, `UNLOAD`, `BIND`, `INSERT`,
//! `RELOAD`, `PATH` and `ATTACH` are argument forms, never new commands. A bare `-XREF` keeps
//! its read-only report (it never reaches this module). The grammar is
//! quote-aware: `-XREF RELOAD "SITE PLAN" OTHER` yields the names `SITE PLAN`
//! and `OTHER`, `-XREF PATH "SITE PLAN" "refs\new.dwg"` yields the name and new
//! path, and `-XREF ATTACH "SITE PLAN" "refs\site plan.dwg" OVERLAY SCALE 2
//! ROTATE 30 INSERT 1 2` yields the typed new reference. `SCALE` also accepts
//! three per-axis values (`SCALE 2 3 4`), and `INSERT` accepts an optional
//! third coordinate (`INSERT 1 2 3`); the one-value and two-value spellings
//! stay the original uniform / `Z = 0` forms. Unbalanced quotes, a missing
//! option keyword, an unknown or duplicated option, an empty name/path, a
//! non-numeric/non-finite scale/rotation/insertion token, a two-value `SCALE`
//! (neither uniform nor per-axis) or extra tokens after a PATH pair are refused
//! before IPC with the stable
//! `xref.detach_invalid_argument` reason and write nothing. The keywords are
//! case-insensitive and may be abbreviated to their first letter (`D`, `U`, `R`,
//! `P`, `B`, `I`, `A`), like the classic command-line prompt. Every semantic refusal
//! (unknown/ambiguous/already/nested/locked/cycle/bad scale range/...) stays in
//! the application layer.
//!
//! `RELOAD`, `PATH` and `ATTACH` need the host's external-reference read policy
//! and the open drawing's own path; both come from the host strategy and travel
//! in the typed payload. The session never touches the filesystem.

use cad_app::{
    CommandId, CommandPayload, ExtendedCommandId, XrefAttachSpec, XrefRuntimeAction,
    XrefPathType, XrefRuntimeCommand,
};

use super::commands::split_quoted_tokens;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// The `-XREF ...` selector (an argument form of `-XREF`).
pub const DASH_XREF_SELECTOR: &str = "-XREF";

/// One parsed `-XREF` write argument.
#[derive(Debug, Clone, PartialEq)]
pub enum DashXrefArgument {
    /// `-XREF DETACH <name...>` (or the `D` abbreviation).
    Detach(Vec<String>),
    /// `-XREF BIND <name...>` (or the `B` abbreviation).
    Bind(Vec<String>),
    /// `-XREF INSERT <name...>` (or the `I` abbreviation).
    Insert(Vec<String>),
    /// `-XREF UNLOAD <name...>` (or the `U` abbreviation).
    Unload(Vec<String>),
    /// `-XREF RELOAD <name...>` (or the `R` abbreviation).
    Reload(Vec<String>),
    /// `-XREF PATH <name> <newpath> [PATHTYPE FULL|RELATIVE|NONE]` (or the `P`
    /// abbreviation).
    Path {
        name: String,
        path: String,
        path_type: Option<XrefPathType>,
    },
    /// `-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz]
    /// [ROTATE deg] [INSERT x y [z]] [PATHTYPE FULL|RELATIVE|NONE]` (or the `A`
    /// abbreviation).
    Attach {
        name: String,
        path: String,
        overlay: bool,
        scale: [f64; 3],
        rotation_degrees: f64,
        insertion: [f64; 3],
        path_type: Option<XrefPathType>,
    },
}

/// `FULL`, `RELATIVE` or `NONE` (case-insensitive); anything else is outside
/// the grammar.
fn parse_path_type_token(token: &str) -> Option<XrefPathType> {
    XrefPathType::parse(token)
}

/// Parse `-XREF DETACH|UNLOAD|BIND|RELOAD|PATH|ATTACH ...` (case-insensitive
/// keywords,
/// first-letter abbreviations included).
///
/// Returns the names in the order typed; duplicate names are kept and the
/// application applies each reference once. `None` means the argument is
/// outside the grammar.
pub fn parse_dash_xref_argument(argument: &str) -> Option<DashXrefArgument> {
    let tokens = split_quoted_tokens(argument.trim())?;
    let option = tokens.first()?.trim();
    let detach = option.eq_ignore_ascii_case("DETACH") || option.eq_ignore_ascii_case("D");
    let bind = option.eq_ignore_ascii_case("BIND") || option.eq_ignore_ascii_case("B");
    let insert = option.eq_ignore_ascii_case("INSERT") || option.eq_ignore_ascii_case("I");
    let unload = option.eq_ignore_ascii_case("UNLOAD") || option.eq_ignore_ascii_case("U");
    let reload = option.eq_ignore_ascii_case("RELOAD") || option.eq_ignore_ascii_case("R");
    let path = option.eq_ignore_ascii_case("PATH") || option.eq_ignore_ascii_case("P");
    let attach = option.eq_ignore_ascii_case("ATTACH") || option.eq_ignore_ascii_case("A");
    if !detach && !bind && !insert && !unload && !reload && !path && !attach {
        return None;
    }
    if attach {
        if tokens.len() < 3 {
            return None;
        }
        let name = tokens[1].trim();
        let path = tokens[2].trim();
        if name.is_empty() || path.is_empty() {
            return None;
        }
        let mut overlay = false;
        let mut scale = [1.0_f64, 1.0_f64, 1.0_f64];
        let mut rotation_degrees = 0.0_f64;
        let mut insertion = [0.0_f64, 0.0_f64, 0.0_f64];
        let mut path_type: Option<XrefPathType> = None;
        let mut type_seen = false;
        let mut scale_seen = false;
        let mut rotate_seen = false;
        let mut insert_seen = false;
        let mut path_type_seen = false;
        let mut index = 3;
        while index < tokens.len() {
            let keyword = tokens[index].trim();
            if keyword.eq_ignore_ascii_case("ATTACH") {
                if type_seen {
                    return None;
                }
                type_seen = true;
                overlay = false;
                index += 1;
            } else if keyword.eq_ignore_ascii_case("OVERLAY") {
                if type_seen {
                    return None;
                }
                type_seen = true;
                overlay = true;
                index += 1;
            } else if keyword.eq_ignore_ascii_case("SCALE") {
                if scale_seen || index + 1 >= tokens.len() {
                    return None;
                }
                let first: f64 = tokens[index + 1].trim().parse().ok()?;
                if !first.is_finite() {
                    return None;
                }
                // One value is the original uniform form; three values are the
                // per-axis form. Two values are neither and are refused.
                let mut values = 1;
                while values < 3 && index + 1 + values < tokens.len() {
                    match tokens[index + 1 + values].trim().parse::<f64>() {
                        Ok(value) if value.is_finite() => values += 1,
                        _ => break,
                    }
                }
                if values == 2 {
                    return None;
                }
                if values == 1 {
                    scale = [first, first, first];
                } else {
                    let second: f64 = tokens[index + 2].trim().parse().ok()?;
                    let third: f64 = tokens[index + 3].trim().parse().ok()?;
                    if !second.is_finite() || !third.is_finite() {
                        return None;
                    }
                    scale = [first, second, third];
                }
                scale_seen = true;
                index += 1 + values;
            } else if keyword.eq_ignore_ascii_case("ROTATE") {
                if rotate_seen || index + 1 >= tokens.len() {
                    return None;
                }
                let value: f64 = tokens[index + 1].trim().parse().ok()?;
                if !value.is_finite() {
                    return None;
                }
                rotation_degrees = value;
                rotate_seen = true;
                index += 2;
            } else if keyword.eq_ignore_ascii_case("INSERT") {
                if insert_seen || index + 2 >= tokens.len() {
                    return None;
                }
                let x: f64 = tokens[index + 1].trim().parse().ok()?;
                let y: f64 = tokens[index + 2].trim().parse().ok()?;
                if !x.is_finite() || !y.is_finite() {
                    return None;
                }
                // The optional third value is Z; the original two-value form
                // keeps `Z = 0`. A non-numeric token after the pair is the next
                // option keyword, not a Z value.
                let mut z = 0.0_f64;
                let mut consumed = 3;
                if let Some(token) = tokens.get(index + 3) {
                    if let Ok(value) = token.trim().parse::<f64>() {
                        if !value.is_finite() {
                            return None;
                        }
                        z = value;
                        consumed = 4;
                    }
                }
                insertion = [x, y, z];
                insert_seen = true;
                index += consumed;
            } else if keyword.eq_ignore_ascii_case("PATHTYPE") {
                if path_type_seen || index + 1 >= tokens.len() {
                    return None;
                }
                path_type = Some(parse_path_type_token(tokens[index + 1].trim())?);
                path_type_seen = true;
                index += 2;
            } else {
                return None;
            }
        }
        return Some(DashXrefArgument::Attach {
            name: name.to_string(),
            path: path.to_string(),
            overlay,
            scale,
            rotation_degrees,
            insertion,
            path_type,
        });
    }
    if path {
        if tokens.len() != 3 && tokens.len() != 5 {
            return None;
        }
        let name = tokens[1].trim();
        let new_path = tokens[2].trim();
        if name.is_empty() || new_path.is_empty() {
            return None;
        }
        let mut path_type = None;
        if tokens.len() == 5 {
            if !tokens[3].trim().eq_ignore_ascii_case("PATHTYPE") {
                return None;
            }
            path_type = Some(parse_path_type_token(tokens[4].trim())?);
        }
        return Some(DashXrefArgument::Path {
            name: name.to_string(),
            path: new_path.to_string(),
            path_type,
        });
    }
    let names: Vec<String> = tokens[1..].to_vec();
    if names.is_empty() || names.iter().any(|name| name.trim().is_empty()) {
        return None;
    }
    Some(if bind {
        DashXrefArgument::Bind(names)
    } else if insert {
        DashXrefArgument::Insert(names)
    } else if unload {
        DashXrefArgument::Unload(names)
    } else if reload {
        DashXrefArgument::Reload(names)
    } else {
        DashXrefArgument::Detach(names)
    })
}

/// The stable refusal for a `-XREF` argument outside the grammar.
pub fn invalid_dash_xref_argument_reason(text: &str) -> String {
    format!(
        "xref.detach_invalid_argument: -XREF takes DETACH <name...>, UNLOAD <name...>, BIND \
         <name...>, INSERT <name...>, RELOAD <name...>, PATH <name> <newpath> [PATHTYPE \
         FULL|RELATIVE|NONE] or ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz] \
         [ROTATE deg] [INSERT x y [z]] [PATHTYPE FULL|RELATIVE|NONE]; got `{}`. Nothing was \
         changed.",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `-XREF DETACH|UNLOAD|BIND|INSERT|RELOAD|PATH|ATTACH ...` line.
    pub(super) fn dash_xref_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let payload = match parse_dash_xref_argument(argument) {
            Some(DashXrefArgument::Detach(names)) => CommandPayload::XrefDetach(names),
            Some(DashXrefArgument::Bind(names)) => CommandPayload::XrefBind(names),
            Some(DashXrefArgument::Insert(names)) => CommandPayload::XrefInsert(names),
            Some(DashXrefArgument::Unload(names)) => CommandPayload::XrefUnload(names),
            Some(DashXrefArgument::Reload(names)) => CommandPayload::XrefRuntime(
                self.runtime_xref_payload(XrefRuntimeAction::Reload { names }),
            ),
            Some(DashXrefArgument::Path {
                name,
                path,
                path_type,
            }) => {
                CommandPayload::XrefRuntime(self.runtime_xref_payload(XrefRuntimeAction::Path {
                    name,
                    new_path: path,
                    path_type,
                }))
            }
            Some(DashXrefArgument::Attach {
                name,
                path,
                overlay,
                scale,
                rotation_degrees,
                insertion,
                path_type,
            }) => CommandPayload::XrefRuntime(self.runtime_xref_payload(
                XrefRuntimeAction::Attach(XrefAttachSpec {
                    name,
                    raw_path: path,
                    overlay,
                    scale,
                    rotation_degrees,
                    insertion,
                    path_type,
                }),
            )),
            None => return self.refuse_argument(invalid_dash_xref_argument_reason(text)),
        };
        self.core.record_command(DASH_XREF_SELECTOR);
        match self
            .core
            .command(CommandId::Extended(ExtendedCommandId::DashXRef), payload)
        {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Build the host-supplied runtime xref payload: the typed action plus the
    /// host's external-reference policy and the open drawing's own path.
    fn runtime_xref_payload(&self, action: XrefRuntimeAction) -> XrefRuntimeCommand {
        XrefRuntimeCommand {
            action,
            options: self.core.resources.xref_options(&self.core),
            host_path: self.core.opened_source_path(),
            default_path_type: self.core.ref_path_type(),
        }
    }
}
