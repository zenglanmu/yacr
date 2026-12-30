//! Round-14 BIM typed lines: `DESIGNOPTIONS <name> [ASSIGN]`,
//! `PROJECTBASEPOINT <x> <y> <z>`, `SURVEYPOINT <x> <y> <z>` and
//! `SCOPEBOX <x1> <y1> <x2> <y2> [name]`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, DatumPointInput, DesignOptionsInput, ScopeBoxInput,
};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE};
use crate::session::drawing_arguments::{
    parse_design_options_argument, parse_project_base_point_argument, parse_scope_box_argument,
    parse_survey_point_argument,
};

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

fn design_options(name: &str, assign: bool) -> ArchCommand {
    ArchCommand::DesignOptions(DesignOptionsInput {
        name: name.to_string(),
        assign,
    })
}

fn datum(x: f64, y: f64, z: f64) -> DatumPointInput {
    DatumPointInput { x, y, z }
}

#[test]
fn round14_selectors_are_canonical_work_only_and_admitted_for_arguments() {
    for (selector, id) in [
        ("DESIGNOPTIONS", CommandId::DesignOptions),
        ("PROJECTBASEPOINT", CommandId::ProjectBasePoint),
        ("SURVEYPOINT", CommandId::SurveyPoint),
        ("SCOPEBOX", CommandId::ScopeBox),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
        assert!(id.requires_work_mode(), "{selector}: Work-only");
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector}: selector is admitted for typed arguments"
        );
        assert_eq!(
            COMMAND_TABLE
                .iter()
                .filter(|(name, mapped)| *name == selector && *mapped == id)
                .count(),
            1,
            "{selector}: one command-table row"
        );
    }
    // The round-14 rows stay contiguous right before the later additions; take
    // them by explicit slice so a later round appends after `SCOPEBOX` instead
    // of shifting this contract.
    let round14 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 31..ARGUMENT_SELECTORS.len() - 27];
    assert_eq!(
        round14,
        &[
            "DESIGNOPTIONS",
            "PROJECTBASEPOINT",
            "SURVEYPOINT",
            "SCOPEBOX"
        ][..]
    );
    // The round-15 batch follows in its table order.
    let round15 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 27..ARGUMENT_SELECTORS.len() - 22];
    assert_eq!(
        round15,
        &[
            "VIEWFILTER",
            "ROOMSEPARATOR",
            "AREABOUNDARY",
            "PROPERTYLINE",
            "KEYNOTE"
        ][..]
    );
    // The tail is the round-16 batch, in its table order.
    let round16 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 22..ARGUMENT_SELECTORS.len() - 18];
    assert_eq!(
        round16,
        &["GLOBALPARAM", "SECTIONBOX", "SCOPECROP", "ROOMTAG"][..]
    );
}

#[test]
fn round14_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("DESIGNOPTIONS Option A"),
        Some(("DESIGNOPTIONS", "Option A"))
    );
    assert_eq!(
        typed_command_argument("designoptions Option A ASSIGN"),
        Some(("DESIGNOPTIONS", "Option A ASSIGN"))
    );
    assert_eq!(
        typed_command_argument("PROJECTBASEPOINT 1 2 3"),
        Some(("PROJECTBASEPOINT", "1 2 3"))
    );
    assert_eq!(
        typed_command_argument("surveypoint -1.5 +2 0.25"),
        Some(("SURVEYPOINT", "-1.5 +2 0.25"))
    );
    assert_eq!(
        typed_command_argument("SCOPEBOX 1 2 3 4 Box A"),
        Some(("SCOPEBOX", "1 2 3 4 Box A"))
    );
    assert!(typed_command_argument("DESIGNOPTIONS").is_none());
    assert!(typed_command_argument("PROJECTBASEPOINT").is_none());
    assert!(typed_command_argument("SURVEYPOINT").is_none());
    assert!(typed_command_argument("SCOPEBOX").is_none());
}

#[test]
fn designoptions_parser_handles_assign_case_and_names_with_spaces() {
    for (argument, expected) in [
        ("Option A", design_options("Option A", false)),
        ("  Option A  ", design_options("Option A", false)),
        ("mep", design_options("mep", false)),
        ("Two  Spaces", design_options("Two  Spaces", false)),
        ("myASSIGN", design_options("myASSIGN", false)),
        ("Option A ASSIGN", design_options("Option A", true)),
        ("Option A assign", design_options("Option A", true)),
        ("Option A Assign", design_options("Option A", true)),
        ("  Option A   aSsIgN  ", design_options("Option A", true)),
        ("Two  Spaces ASSIGN", design_options("Two Spaces", true)),
    ] {
        let text = format!("DESIGNOPTIONS {argument}");
        assert_eq!(
            architecture(
                parse_design_options_argument(argument, &text)
                    .expect("valid DESIGNOPTIONS argument")
            ),
            expected,
            "{argument:?}"
        );
    }
    for argument in ["", "   ", "ASSIGN", "assign", "  Assign  "] {
        let text = format!("DESIGNOPTIONS {argument}");
        let reason = refusal(parse_design_options_argument(argument, &text), argument);
        assert!(
            reason.starts_with("designoptions.name"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn datum_point_parsers_take_exactly_three_signed_decimals() {
    assert_eq!(
        architecture(
            parse_project_base_point_argument("1 2 3", "PROJECTBASEPOINT 1 2 3")
                .expect("valid project base point")
        ),
        ArchCommand::ProjectBasePoint(datum(1.0, 2.0, 3.0))
    );
    assert_eq!(
        architecture(
            parse_project_base_point_argument("-1.5 +2 0.25", "PROJECTBASEPOINT -1.5 +2 0.25")
                .expect("signed project base point")
        ),
        ArchCommand::ProjectBasePoint(datum(-1.5, 2.0, 0.25))
    );
    assert_eq!(
        architecture(
            parse_survey_point_argument("10 20 30", "SURVEYPOINT 10 20 30")
                .expect("valid survey point")
        ),
        ArchCommand::SurveyPoint(datum(10.0, 20.0, 30.0))
    );
    assert_eq!(
        architecture(
            parse_survey_point_argument("-0.5 2.5 3", "SURVEYPOINT -0.5 2.5 3")
                .expect("signed survey point")
        ),
        ArchCommand::SurveyPoint(datum(-0.5, 2.5, 3.0))
    );
    for argument in [
        "", "1 2", "1 2 3 4", "1 x 3", "1 2 3x", "NaN 2 3", "1 2 inf",
    ] {
        let text = format!("PROJECTBASEPOINT {argument}");
        let reason = refusal(parse_project_base_point_argument(argument, &text), argument);
        assert!(
            reason.starts_with("projectbasepoint.payload"),
            "PROJECTBASEPOINT {argument:?}: {reason}"
        );
        let text = format!("SURVEYPOINT {argument}");
        let reason = refusal(parse_survey_point_argument(argument, &text), argument);
        assert!(
            reason.starts_with("surveypoint.payload"),
            "SURVEYPOINT {argument:?}: {reason}"
        );
    }
}

#[test]
fn scoping_box_parser_takes_four_decimals_and_an_optional_name() {
    assert_eq!(
        architecture(
            parse_scope_box_argument("1 2 3 4", "SCOPEBOX 1 2 3 4").expect("four-number scope box")
        ),
        ArchCommand::ScopeBox(ScopeBoxInput {
            x1: 1.0,
            y1: 2.0,
            x2: 3.0,
            y2: 4.0,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_scope_box_argument("1 2 3 4 Box A", "SCOPEBOX 1 2 3 4 Box A")
                .expect("named scope box")
        ),
        ArchCommand::ScopeBox(ScopeBoxInput {
            x1: 1.0,
            y1: 2.0,
            x2: 3.0,
            y2: 4.0,
            name: Some("Box A".to_string()),
        })
    );
    assert_eq!(
        architecture(
            parse_scope_box_argument(
                "-1.5 +2 3.25 4   Two   Box",
                "SCOPEBOX -1.5 +2 3.25 4   Two   Box"
            )
            .expect("signed scope box")
        ),
        ArchCommand::ScopeBox(ScopeBoxInput {
            x1: -1.5,
            y1: 2.0,
            x2: 3.25,
            y2: 4.0,
            name: Some("Two Box".to_string()),
        })
    );
    for argument in ["", "1", "1 2 3", "1 2 x 4", "1 2 3 4x", "NaN 2 3 4"] {
        let text = format!("SCOPEBOX {argument}");
        let reason = refusal(parse_scope_box_argument(argument, &text), argument);
        assert!(
            reason.starts_with("scopebox.payload"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn the_session_round14_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // Valid lines reach the host: they never fail with the local parser marker.
    if let Err(error) = session.design_options_argument("Option A", "DESIGNOPTIONS Option A") {
        assert!(!error.starts_with("designoptions.name"), "{error}");
    }
    if let Err(error) = session.project_base_point_argument("1 2 3", "PROJECTBASEPOINT 1 2 3") {
        assert!(!error.starts_with("projectbasepoint.payload"), "{error}");
    }
    if let Err(error) = session.survey_point_argument("1 2 3", "SURVEYPOINT 1 2 3") {
        assert!(!error.starts_with("surveypoint.payload"), "{error}");
    }
    if let Err(error) = session.scope_box_argument("1 2 3 4 Box A", "SCOPEBOX 1 2 3 4 Box A") {
        assert!(!error.starts_with("scopebox.payload"), "{error}");
    }
    let error = session
        .design_options_argument("", "DESIGNOPTIONS")
        .expect_err("an empty name is refused");
    assert!(error.starts_with("designoptions.name"), "{error}");
    let error = session
        .project_base_point_argument("1 2", "PROJECTBASEPOINT 1 2")
        .expect_err("two coordinates are refused");
    assert!(error.starts_with("projectbasepoint.payload"), "{error}");
    let error = session
        .survey_point_argument("1 x 3", "SURVEYPOINT 1 x 3")
        .expect_err("a non-number is refused");
    assert!(error.starts_with("surveypoint.payload"), "{error}");
    let error = session
        .scope_box_argument("1 2 3", "SCOPEBOX 1 2 3")
        .expect_err("three coordinates are refused");
    assert!(error.starts_with("scopebox.payload"), "{error}");
}
