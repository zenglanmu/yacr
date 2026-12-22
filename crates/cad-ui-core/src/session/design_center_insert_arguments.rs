//! The typed `ADCINSERT <path> <kind> <name>` line.
//!
//! `ADCINSERT` is a build extension command (not a vendor selector): the
//! grammar is quote-aware so a path or block name with spaces is one token,
//! exactly three tokens are required, and every token must be non-empty with no
//! control character. `kind` is kept verbatim as typed so a non-`BLOCK` kind is
//! refused by the application with `adcinsert.kind_unsupported` and zero writes.
//! The session itself never touches the filesystem: the host strategy
//! (`cad_host::HostResources::design_center_insert_source`) supplies the bounded
//! source reader and a carrier without one answers `None`, which becomes
//! `adcinsert.no-file-access` in the application.

use cad_app::{CommandId, CommandPayload, DesignCenterInsertCommand, ExtendedCommandId};

use super::commands::split_quoted_tokens;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// The typed `ADCINSERT` selector.
pub const ADCINSERT_SELECTOR: &str = "ADCINSERT";

/// One parsed `ADCINSERT <path> <kind> <name>` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignCenterInsertSpec {
    pub path: String,
    pub kind: String,
    pub name: String,
}

/// Parse `ADCINSERT <path> <kind> <name>` (quote-aware, exactly three tokens).
///
/// Returns `None` for an unbalanced quote, a missing/extra token, an empty
/// token or a control character. Semantics (drawing format, supported kind,
/// existing block, source read and extraction) stay in the application layer.
pub fn parse_design_center_insert_argument(argument: &str) -> Option<DesignCenterInsertSpec> {
    let tokens = split_quoted_tokens(argument.trim())?;
    if tokens.len() != 3 {
        return None;
    }
    let mut parts = Vec::with_capacity(3);
    for token in &tokens {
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
    })
}

/// The stable refusal for an `ADCINSERT` argument outside the grammar.
pub fn invalid_design_center_insert_argument_reason(text: &str) -> String {
    format!(
        "adcinsert.invalid_argument: ADCINSERT takes <path> <kind> <name> as exactly three \
         non-empty tokens (quote a path or name containing spaces); got `{}`. Nothing was \
         changed.",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `ADCINSERT <path> <kind> <name>` line.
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
    }

    #[test]
    fn adcinsert_keeps_a_non_block_kind_for_the_application_refusal() {
        let spec = parse_design_center_insert_argument("/work/plan.dwg layer WALLS")
            .expect("shape is valid even when the kind is not modelled");
        assert_eq!(spec.kind, "layer");
    }

    #[test]
    fn adcinsert_refuses_wrong_token_counts_quotes_and_empty_tokens() {
        for line in [
            "",
            "/work/plan.dwg BLOCK",
            "/work/plan.dwg BLOCK TITLE EXTRA",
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
