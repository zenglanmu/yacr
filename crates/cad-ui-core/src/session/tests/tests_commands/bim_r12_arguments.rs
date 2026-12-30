//! Round-12/13 BIM typed line: `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` and
//! `VIEWTEMPLATE [LIST]`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, ViewTemplateInput};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE};
use crate::session::drawing_arguments::parse_view_template_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn refusal(result: Result<CommandPayload, String>, context: &str) -> String {
    match result {
        Err(reason) => reason,
        Ok(_) => panic!("expected a refusal for {context}"),
    }
}

fn input(action: &str, name: Option<&str>) -> ArchCommand {
    ArchCommand::ViewTemplate(ViewTemplateInput {
        action: action.to_string(),
        name: name.map(str::to_string),
    })
}

#[test]
fn viewtemplate_is_canonical_work_only_and_admitted_for_arguments() {
    assert_eq!(
        normalize_command("VIEWTEMPLATE"),
        Some(CommandId::ViewTemplate)
    );
    assert_eq!(canonical_command_name("VIEWTEMPLATE"), Some("VIEWTEMPLATE"));
    assert!(CommandId::ViewTemplate.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"VIEWTEMPLATE"));
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(name, mapped)| {
                *name == "VIEWTEMPLATE" && *mapped == CommandId::ViewTemplate
            })
            .count(),
        1,
        "one command-table row"
    );
    assert_eq!(
        typed_command_argument("VIEWTEMPLATE SAVE Plan A"),
        Some(("VIEWTEMPLATE", "SAVE Plan A"))
    );
    assert_eq!(
        typed_command_argument("viewtemplate list"),
        Some(("VIEWTEMPLATE", "list"))
    );
    // A bare name-only line keeps the name-only funnel; the session's
    // `bare_typed_argument` routes it to the LIST payload.
    assert!(typed_command_argument("VIEWTEMPLATE").is_none());
    assert!(typed_command_argument("viewtemplates").is_none());
}

#[test]
fn the_viewtemplate_parser_handles_actions_and_names_with_spaces() {
    for (argument, expected) in [
        ("", input("LIST", None)),
        ("   ", input("LIST", None)),
        ("LIST", input("LIST", None)),
        ("list", input("LIST", None)),
        ("SAVE Plan 1:100", input("SAVE", Some("Plan 1:100"))),
        ("save plan 1:100", input("SAVE", Some("plan 1:100"))),
        ("Apply  Door Plan ", input("APPLY", Some("Door Plan"))),
        ("delete Zeta", input("DELETE", Some("Zeta"))),
        ("SAVE   Two  Spaces ", input("SAVE", Some("Two  Spaces"))),
    ] {
        assert_eq!(
            architecture(
                parse_view_template_argument(argument, &format!("VIEWTEMPLATE {argument}"))
                    .expect("valid VIEWTEMPLATE argument")
            ),
            expected,
            "{argument:?}"
        );
    }
}

#[test]
fn the_viewtemplate_parser_refuses_bad_shapes_and_unknown_actions() {
    for argument in ["SAVE", "APPLY", "DELETE", "SAVE   ", "LIST Plan"] {
        let reason = refusal(
            parse_view_template_argument(argument, &format!("VIEWTEMPLATE {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("viewtemplate.payload"),
            "{argument:?}: {reason}"
        );
    }
    for argument in ["RENAME Plan", "SAVEX Plan", "PLAN"] {
        let reason = refusal(
            parse_view_template_argument(argument, &format!("VIEWTEMPLATE {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("viewtemplate.action"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn the_session_viewtemplate_method_routes_bare_and_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // The bare selector is routed to the LIST payload and succeeds read-only.
    session
        .view_template_argument("", "VIEWTEMPLATE")
        .expect("bare VIEWTEMPLATE lists");
    session
        .view_template_argument("LIST", "VIEWTEMPLATE LIST")
        .expect("VIEWTEMPLATE LIST lists");
    // Invalid argument shapes are refused locally with the stable markers.
    let error = session
        .view_template_argument("SAVE", "VIEWTEMPLATE SAVE")
        .expect_err("missing name is refused");
    assert!(error.starts_with("viewtemplate.payload"), "{error}");
    let error = session
        .view_template_argument("BOGUS Plan", "VIEWTEMPLATE BOGUS Plan")
        .expect_err("unknown action is refused");
    assert!(error.starts_with("viewtemplate.action"), "{error}");
}
