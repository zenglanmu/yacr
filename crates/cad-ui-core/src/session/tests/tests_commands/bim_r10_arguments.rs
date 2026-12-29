//! Round-10 BIM typed lines: `OPENINGPROFILE`, `OPENINGFREE` and
//! `FAMILYTYPEEDIT`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, FamilyTypeEditInput, OpeningFreeInput,
    OpeningProfileInput,
};

use crate::session::drawing_arguments::{
    parse_family_type_edit_argument, parse_opening_free_argument, parse_opening_profile_argument,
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

#[test]
fn the_round10_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("OPENINGPROFILE", CommandId::OpeningProfile),
        ("OPENINGFREE", CommandId::OpeningFree),
        ("FAMILYTYPEEDIT", CommandId::FamilyTypeEdit),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
        assert!(id.requires_work_mode(), "{selector}: Work-only");
        assert!(
            crate::session::commands::ARGUMENT_SELECTORS.contains(&selector),
            "{selector}: selector is admitted for typed arguments"
        );
    }
    assert_eq!(
        typed_command_argument("OPENINGPROFILE 1 2 3 4 CIRCLE"),
        Some(("OPENINGPROFILE", "1 2 3 4 CIRCLE"))
    );
    assert_eq!(
        typed_command_argument("OPENINGFREE 0 0 0 1 2 3"),
        Some(("OPENINGFREE", "0 0 0 1 2 3"))
    );
    assert_eq!(
        typed_command_argument("FAMILYTYPEEDIT \"Family A\" TypeA Width 12.5"),
        Some(("FAMILYTYPEEDIT", "\"Family A\" TypeA Width 12.5"))
    );
    assert!(typed_command_argument("OPENINGPROFILE").is_none());
    assert!(typed_command_argument("OPENINGFREE").is_none());
    assert!(typed_command_argument("FAMILYTYPEEDIT").is_none());
    assert!(typed_command_argument("openingprofilex").is_none());
}

#[test]
fn the_opening_profile_parser_accepts_four_decimals_and_three_shape_words() {
    for (shape, canonical) in [
        ("CIRCLE", "CIRCLE"),
        ("circle", "CIRCLE"),
        ("Ellipse", "ELLIPSE"),
        ("ELLIPSE", "ELLIPSE"),
        ("arch", "ARCH"),
        ("ARCH", "ARCH"),
    ] {
        let argument = format!("1.5 -2 3 0.5 {shape}");
        let text = format!("OPENINGPROFILE {argument}");
        assert_eq!(
            architecture(
                parse_opening_profile_argument(&argument, &text).expect("valid opening profile")
            ),
            ArchCommand::OpeningProfile(OpeningProfileInput {
                offset: 1.5,
                width: -2.0,
                height: 3.0,
                sill: 0.5,
                shape: canonical.into(),
            }),
            "{shape}"
        );
    }
}

#[test]
fn the_opening_profile_parser_refuses_wrong_arity_numbers_and_shapes() {
    for argument in [
        "1 2 3 4",
        "1 2 3 4 CIRCLE extra",
        "1 2 3 4",
        "1 2 3 nope CIRCLE",
        "1 2 3 4 RECT",
        "1 2 3 4 PROFILE",
        "",
    ] {
        let text = format!("OPENINGPROFILE {argument}");
        let reason = refusal(parse_opening_profile_argument(argument, &text), argument);
        assert!(
            reason.starts_with("openingprofile.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn the_opening_free_parser_accepts_six_signed_decimals() {
    let argument = "-1 +2 3.5 4 5 -6";
    let text = format!("OPENINGFREE {argument}");
    assert_eq!(
        architecture(parse_opening_free_argument(argument, &text).expect("valid opening free")),
        ArchCommand::OpeningFree(OpeningFreeInput {
            x: -1.0,
            y: 2.0,
            z: 3.5,
            width: 4.0,
            depth: 5.0,
            height: -6.0,
        })
    );
}

#[test]
fn the_opening_free_parser_refuses_wrong_arity_and_non_numbers() {
    for argument in [
        "1 2 3 4 5",
        "1 2 3 4 5 6 7",
        "1 2 3 4 5 nope",
        "1 2 3 4 5 1e3",
        "",
    ] {
        let text = format!("OPENINGFREE {argument}");
        let reason = refusal(parse_opening_free_argument(argument, &text), argument);
        assert!(
            reason.starts_with("openingfree.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn the_family_type_edit_parser_maps_the_quoted_four_fields_into_the_payload() {
    let argument = r#""Family A" "Type A" "Nominal Width" "12.5 mm""#;
    let text = format!("FAMILYTYPEEDIT {argument}");
    assert_eq!(
        architecture(parse_family_type_edit_argument(argument, &text).expect("quoted four fields")),
        ArchCommand::FamilyTypeEdit(FamilyTypeEditInput {
            family: "Family A".into(),
            type_name: "Type A".into(),
            parameter: "Nominal Width".into(),
            value: "12.5 mm".into(),
        })
    );
    let argument = r#""Family A" "Type A" "Width" """#;
    assert_eq!(
        architecture(
            parse_family_type_edit_argument(argument, "FAMILYTYPEEDIT empty value")
                .expect("empty quoted value")
        ),
        ArchCommand::FamilyTypeEdit(FamilyTypeEditInput {
            family: "Family A".into(),
            type_name: "Type A".into(),
            parameter: "Width".into(),
            value: String::new(),
        })
    );
    let argument = r#""Fam\"ily\\" "Type A" "Width" "1\"2""#;
    assert_eq!(
        architecture(
            parse_family_type_edit_argument(argument, "FAMILYTYPEEDIT escapes")
                .expect("quoted escapes")
        ),
        ArchCommand::FamilyTypeEdit(FamilyTypeEditInput {
            family: "Fam\"ily\\".into(),
            type_name: "Type A".into(),
            parameter: "Width".into(),
            value: "1\"2".into(),
        })
    );
    let argument = r#"Fam"ily TypeA Width 1"#;
    assert_eq!(
        architecture(
            parse_family_type_edit_argument(argument, "FAMILYTYPEEDIT unquoted")
                .expect("a quote inside an unquoted token is literal")
        ),
        ArchCommand::FamilyTypeEdit(FamilyTypeEditInput {
            family: "Fam\"ily".into(),
            type_name: "TypeA".into(),
            parameter: "Width".into(),
            value: "1".into(),
        })
    );
}

#[test]
fn the_family_type_edit_parser_refuses_bad_field_counts_quotes_and_control_characters() {
    for argument in [
        "",
        "   ",
        "FamilyA TypeA Width",
        "FamilyA TypeA",
        "FamilyA",
        "FamilyA TypeA Width 1 extra",
        "Family A TypeA Width 1",
        r#""Family A" "Type A" "Width" "12.5"#,
        r#""Family A"x "Type A" "Width" "12.5""#,
        "FamilyA TypeA Width 1\u{0}",
        "FamilyA TypeA Width \"1\n2\"",
        "FamilyA\tTypeA Width 1",
    ] {
        let text = format!("FAMILYTYPEEDIT {argument}");
        let reason = refusal(parse_family_type_edit_argument(argument, &text), argument);
        assert!(
            reason.starts_with("familytypeedit.argument"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn the_session_round10_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A valid line reaches the host: with no selection / document rows the
    // host's semantic refusal is returned, never the local payload refusal.
    for (result, marker) in [
        (
            session.opening_profile_argument("1 2 3 0.5 CIRCLE", "OPENINGPROFILE 1 2 3 0.5 CIRCLE"),
            "openingprofile.payload",
        ),
        (
            session.opening_free_argument("0 0 0 1 1 1", "OPENINGFREE 0 0 0 1 1 1"),
            "openingfree.payload",
        ),
        (
            session.family_type_edit_argument("F A Width 1", "FAMILYTYPEEDIT F A Width 1"),
            "familytypeedit.argument",
        ),
    ] {
        if let Err(error) = result {
            assert!(
                !error.starts_with(marker),
                "valid line reached the host without {marker}: {error}"
            );
        }
    }
    let error = session
        .opening_profile_argument("1 2 3 4", "OPENINGPROFILE 1 2 3 4")
        .expect_err("wrong arity is refused");
    assert!(error.starts_with("openingprofile.payload"), "{error}");
    let error = session
        .opening_free_argument("1 2 3 4 5", "OPENINGFREE 1 2 3 4 5")
        .expect_err("wrong arity is refused");
    assert!(error.starts_with("openingfree.payload"), "{error}");
    let error = session
        .family_type_edit_argument("FamilyA TypeA Width", "FAMILYTYPEEDIT FamilyA TypeA Width")
        .expect_err("three fields are refused");
    assert!(error.starts_with("familytypeedit.argument"), "{error}");
}
