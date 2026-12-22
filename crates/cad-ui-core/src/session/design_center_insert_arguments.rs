//! The typed `ADCINSERT <path> <kind> <name> [REDEFINE]` line.
//!
//! `ADCINSERT` is a build extension command (not a vendor selector): the
//! grammar is quote-aware so a path or definition name with spaces is one token,
//! three tokens are required plus an optional fourth `REDEFINE` token
//! (case-insensitive), and every token must be non-empty with no control
//! character. `kind` is kept verbatim as typed: the application supports
//! `BLOCK`, `LAYER`, `LINETYPE` and `STYLE` (case-insensitive, plus the
//! `TEXTSTYLE`/`TEXT_STYLE` text-style aliases), refuses other kinds with
//! `adcinsert.kind_unsupported`, and refuses non-`BLOCK` kinds with the
//! trailing flag with `adcinsert.redefine_unsupported` — all zero writes. The
//! trailing `REDEFINE` is parsed here into the payload's `redefine` flag; the
//! application still requires the target block to exist for that form and
//! refuses a missing target with zero writes. The session itself never touches
//! the filesystem: the host strategy
//! (`cad_host::HostResources::design_center_insert_source`) supplies the bounded
//! source reader and a carrier without one answers `None`, which becomes
//! `adcinsert.no-file-access` in the application.

use cad_app::{CommandId, CommandPayload, DesignCenterInsertCommand, ExtendedCommandId};

use super::commands::split_quoted_tokens;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// The typed `ADCINSERT` selector.
pub const ADCINSERT_SELECTOR: &str = "ADCINSERT";

/// One parsed `ADCINSERT <path> <kind> <name> [REDEFINE]` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignCenterInsertSpec {
    pub path: String,
    pub kind: String,
    pub name: String,
    /// Whether the optional trailing `REDEFINE` token was present.
    pub redefine: bool,
}

/// Parse `ADCINSERT <path> <kind> <name> [REDEFINE]` (quote-aware, three tokens
/// plus an optional trailing `REDEFINE`).
///
/// Returns `None` for an unbalanced quote, a missing/extra token, an empty
/// token, a fourth token other than `REDEFINE`, or a control character.
/// Semantics (drawing format, supported kind, existing/missing block, source
/// read and extraction) stay in the application layer.
pub fn parse_design_center_insert_argument(argument: &str) -> Option<DesignCenterInsertSpec> {
    let tokens = split_quoted_tokens(argument.trim())?;
    let redefine = match tokens.len() {
        3 => false,
        4 => {
            let flag = tokens[3].trim();
            if flag.is_empty()
                || flag.chars().any(char::is_control)
                || !flag.eq_ignore_ascii_case("REDEFINE")
            {
                return None;
            }
            true
        }
        _ => return None,
    };
    let mut parts = Vec::with_capacity(3);
    for token in &tokens[..3] {
        let trimmed = token.trim();
        if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
            return None;
        }
        parts.push(trimmed.to_string());
    }
    let mut parts = parts.into_iter();
    Some(DesignCenterInsertSpec {
        path: parts.next()?,
        kind: parts.next()?,
        name: parts.next()?,
        redefine,
    })
}

/// The stable refusal for an `ADCINSERT` argument outside the grammar.
pub fn invalid_design_center_insert_argument_reason(text: &str) -> String {
    format!(
        "adcinsert.invalid_argument: ADCINSERT takes <path> <kind> <name> with an optional \
         trailing REDEFINE as three or four non-empty tokens (quote a path or name containing \
         spaces); got `{}`. Nothing was changed.",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `ADCINSERT <path> <kind> <name> [REDEFINE]` line.
    pub(super) fn design_center_insert_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(spec) = parse_design_center_insert_argument(argument) else {
            return self.refuse_argument(invalid_design_center_insert_argument_reason(text));
        };
        let source = self.core.resources.design_center_insert_source();
        let payload = CommandPayload::DesignCenterInsert(DesignCenterInsertCommand {
            path: spec.path,
            kind: spec.kind,
            name: spec.name,
            redefine: spec.redefine,
            source,
        });
        self.core.record_command(ADCINSERT_SELECTOR);
        match self
            .core
            .command(CommandId::Extended(ExtendedCommandId::AdcInsert), payload)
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adcinsert_parses_quoted_path_kind_and_name() {
        let spec = parse_design_center_insert_argument(
            r#""/work/My Drawings/plan.dwg" BLOCK "TITLE BLOCK""#,
        )
        .expect("valid line");
        assert_eq!(spec.path, "/work/My Drawings/plan.dwg");
        assert_eq!(spec.kind, "BLOCK");
        assert_eq!(spec.name, "TITLE BLOCK");
        assert!(!spec.redefine, "three tokens keep the insert form");
    }

    #[test]
    fn adcinsert_parses_the_optional_redefine_token() {
        let spec = parse_design_center_insert_argument(
            r#""/work/My Drawings/plan.dwg" BLOCK "TITLE BLOCK" REDEFINE"#,
        )
        .expect("valid redefine line");
        assert_eq!(spec.path, "/work/My Drawings/plan.dwg");
        assert_eq!(spec.kind, "BLOCK");
        assert_eq!(spec.name, "TITLE BLOCK");
        assert!(spec.redefine);

        // The flag is recognised case-insensitively and a block actually named
        // `REDEFINE` still works in the three-token insert form.
        let lower = parse_design_center_insert_argument("/work/plan.dwg BLOCK TITLE redefine")
            .expect("lower-case flag");
        assert!(lower.redefine);
        assert_eq!(lower.name, "TITLE");
        let named = parse_design_center_insert_argument("/work/plan.dwg BLOCK REDEFINE")
            .expect("block named REDEFINE");
        assert!(!named.redefine, "three tokens are the insert form");
        assert_eq!(named.name, "REDEFINE");
    }

    #[test]
    fn adcinsert_refuses_a_fourth_token_that_is_not_redefine() {
        for line in [
            "/work/plan.dwg BLOCK TITLE EXTRA",
            "/work/plan.dwg BLOCK TITLE REDEFINED",
            "/work/plan.dwg BLOCK TITLE REDEFINE EXTRA",
            "/work/plan.dwg BLOCK TITLE REDEFINE REDEFINE",
            "/work/plan.dwg BLOCK TITLE \"REDEFINE\nX\"",
        ] {
            assert!(
                parse_design_center_insert_argument(line).is_none(),
                "{line:?} must be outside the grammar"
            );
        }
    }

    #[test]
    fn adcinsert_keeps_a_non_block_kind_token_verbatim() {
        let spec = parse_design_center_insert_argument("/work/plan.dwg layer WALLS")
            .expect("shape is valid and the kind token is kept verbatim");
        assert_eq!(spec.kind, "layer");
    }

    #[test]
    fn adcinsert_keeps_definition_kinds_and_the_redefine_flag_for_the_application() {
        for (line, kind, name, redefine) in [
            ("/work/plan.dwg LAYER WALLS", "LAYER", "WALLS", false),
            (
                "/work/plan.dwg LINETYPE \"DASHED LINE\"",
                "LINETYPE",
                "DASHED LINE",
                false,
            ),
            ("/work/plan.dwg STYLE NOTES", "STYLE", "NOTES", false),
            (
                "/work/plan.dwg TEXTSTYLE \"NOTE STYLE\"",
                "TEXTSTYLE",
                "NOTE STYLE",
                false,
            ),
            (
                "/work/plan.dwg STYLE NOTES REDEFINE",
                "STYLE",
                "NOTES",
                true,
            ),
        ] {
            let spec = parse_design_center_insert_argument(line)
                .unwrap_or_else(|| panic!("{line:?} is inside the grammar"));
            assert_eq!(spec.kind, kind, "{line}");
            assert_eq!(spec.name, name, "{line}");
            assert_eq!(spec.redefine, redefine, "{line}");
        }
    }

    #[test]
    fn adcinsert_refuses_wrong_token_counts_quotes_and_empty_tokens() {
        for line in [
            "",
            "/work/plan.dwg BLOCK",
            "/work/plan.dwg BLOCK TITLE EXTRA",
            "/work/plan.dwg BLOCK TITLE REDEFINE EXTRA",
            "/work/plan.dwg \"BLOCK TITLE",
            "/work/plan.dwg BLOCK \"\"",
            "/work/plan.dwg BLOCK \"bad\nname\"",
        ] {
            assert!(
                parse_design_center_insert_argument(line).is_none(),
                "{line:?} must be outside the grammar"
            );
        }
        let reason = invalid_design_center_insert_argument_reason("BLOCK");
        assert!(reason.starts_with("adcinsert.invalid_argument"), "{reason}");
    }

    #[test]
    fn adcinsert_is_a_routed_command_and_an_argument_selector() {
        use crate::session::commands::{admissible_names, ARGUMENT_SELECTORS, COMMAND_TABLE};
        let row = COMMAND_TABLE
            .iter()
            .find(|(name, _)| *name == ADCINSERT_SELECTOR)
            .expect("ADCINSERT is in the command table");
        assert_eq!(
            row.1,
            cad_app::CommandId::Extended(cad_app::ExtendedCommandId::AdcInsert)
        );
        assert!(ARGUMENT_SELECTORS.contains(&ADCINSERT_SELECTOR));
        assert!(admissible_names().contains(&ADCINSERT_SELECTOR));
        // The split action-recorder group keeps its old selectors and ids.
        for (selector, kind) in [
            ("ACTRECORD", cad_app::ActionRecorderCommandId::ActRecord),
            ("ACTSTOP", cad_app::ActionRecorderCommandId::ActStop),
            (
                "ACTUSERINPUT",
                cad_app::ActionRecorderCommandId::ActUserInput,
            ),
            (
                "ACTUSERMESSAGE",
                cad_app::ActionRecorderCommandId::ActUserMessage,
            ),
            ("ACTMANAGER", cad_app::ActionRecorderCommandId::ActManager),
        ] {
            assert_eq!(
                COMMAND_TABLE
                    .iter()
                    .find(|(name, _)| *name == selector)
                    .map(|(_, id)| *id),
                Some(cad_app::CommandId::Extended(
                    cad_app::ExtendedCommandId::ActionRecorder(kind)
                )),
                "{selector} still routes through the split action-recorder group"
            );
            assert_eq!(
                cad_app::ExtendedCommandId::ActionRecorder(kind).selector(),
                selector
            );
        }
    }
}
