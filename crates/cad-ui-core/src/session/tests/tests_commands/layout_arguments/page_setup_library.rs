//! The `PAGESETUP SAVE|RENAME|DELETE` **named-library** grammar.
//!
//! The library operations are spelled as the first word of the existing
//! `PAGESETUP` / `-PAGESETUP` selector, so no second command id is introduced.
//! These contracts pin the grammar boundary (`SAVE`/`RENAME`/`DELETE` are
//! reserved as an unquoted first word; a layout literally named one of them is
//! addressed as `"SAVE"`), the name tokens (quoted names may contain spaces) and
//! the exact refusal for a malformed form. The store behaviour is pinned in
//! `cad-app`/`cad-host`.

use super::*;

#[test]
pub(crate) fn pagesetup_library_forms_parse_into_their_own_payloads() {
    use crate::session::commands::parse_pagesetup_argument;
    use cad_app::{LayoutPayload, PaperSetup};
    use cad_db::PlotRotation;

    assert_eq!(
        parse_pagesetup_argument("SAVE \"Plot A4\" Sheet1").expect("save"),
        LayoutPayload::PageSetupSave {
            name: "Plot A4".into(),
            layout: "Sheet1".into(),
        }
    );
    assert_eq!(
        parse_pagesetup_argument("save \"Plot A4\" \"Sheet One\"").expect("quoted save"),
        LayoutPayload::PageSetupSave {
            name: "Plot A4".into(),
            layout: "Sheet One".into(),
        },
        "the verb is case-insensitive and both names may be quoted"
    );
    assert_eq!(
        parse_pagesetup_argument("RENAME First Second").expect("rename"),
        LayoutPayload::PageSetupRename {
            old: "First".into(),
            new: "Second".into(),
        }
    );
    assert_eq!(
        parse_pagesetup_argument("DELETE \"Plot A4\"").expect("delete"),
        LayoutPayload::PageSetupDelete {
            name: "Plot A4".into(),
        },
        "the whole remainder is the name, so a quoted name keeps its spaces"
    );
    assert_eq!(
        parse_pagesetup_argument("APPLY \"Plot A4\" \"Sheet One\"").expect("apply"),
        LayoutPayload::PageSetupApply {
            name: "Plot A4".into(),
            layout: "Sheet One".into(),
        },
        "APPLY shares the two-name form and quoting rule"
    );
    assert_eq!(
        parse_pagesetup_argument(
            "MODIFY \"Plot A4\" \"ISO A4 (210.00 x 297.00 MM)\" 210 297 1:2 90",
        )
        .expect("modify"),
        LayoutPayload::PageSetupModify {
            name: "Plot A4".into(),
            paper: PaperSetup {
                name: "ISO A4 (210.00 x 297.00 MM)".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: Some((1.0, 2.0)),
            rotation: PlotRotation::Degrees90,
        }
    );
    assert_eq!(
        parse_pagesetup_argument("MODIFY Plot A5 148 210").expect("minimal modify"),
        LayoutPayload::PageSetupModify {
            name: "Plot".into(),
            paper: PaperSetup {
                name: "A5".into(),
                width: 148.0,
                height: 210.0,
            },
            scale: None,
            rotation: PlotRotation::None,
        },
        "an omitted scale/rotation resets to the 1:1 / 0° defaults"
    );
}

#[test]
pub(crate) fn a_layout_named_like_a_verb_is_still_addressable_when_quoted() {
    use crate::session::commands::parse_pagesetup_argument;
    use cad_app::{LayoutPayload, PaperSetup};
    use cad_db::PlotRotation;

    assert_eq!(
        parse_pagesetup_argument("\"SAVE\" A4 210 297").expect("quoted layout name"),
        LayoutPayload::PageSetup {
            layout: "SAVE".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: None,
        },
        "a quoted first token is always a layout name, never a verb"
    );
    assert_eq!(
        parse_pagesetup_argument("\"APPLY\" A4 210 297").expect("quoted layout name"),
        LayoutPayload::PageSetup {
            layout: "APPLY".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: None,
        }
    );
    assert_eq!(
        parse_pagesetup_argument("\"MODIFY\" A4 210 297").expect("quoted layout name"),
        LayoutPayload::PageSetup {
            layout: "MODIFY".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: None,
        }
    );
}

#[test]
pub(crate) fn malformed_library_forms_refuse_with_their_own_grammar_line() {
    use crate::session::commands::parse_pagesetup_argument;

    for (argument, expected) in [
        ("SAVE", "PAGESETUP SAVE needs <name> <layout>"),
        ("SAVE \"Plot A4\"", "PAGESETUP SAVE needs <name> <layout>"),
        (
            "SAVE \"Plot A4\" Sheet1 extra",
            "PAGESETUP SAVE needs <name> <layout>",
        ),
        (
            "RENAME First",
            "PAGESETUP RENAME needs <old-name> <new-name>",
        ),
        (
            "RENAME First Second Third",
            "PAGESETUP RENAME needs <old-name> <new-name>",
        ),
        ("DELETE", "PAGESETUP DELETE needs one <name>"),
        ("DELETE \"Plot A4", "PAGESETUP DELETE needs one <name>"),
        ("APPLY", "PAGESETUP APPLY needs <name> <layout>"),
        ("APPLY \"Plot A4\"", "PAGESETUP APPLY needs <name> <layout>"),
        (
            "APPLY \"Plot A4\" Sheet1 extra",
            "PAGESETUP APPLY needs <name> <layout>",
        ),
        ("MODIFY", "PAGESETUP MODIFY needs <name> <paper>"),
        (
            "MODIFY Plot A4 210",
            "PAGESETUP MODIFY needs <name> <paper>",
        ),
        (
            "MODIFY Plot A4 210 297 1:1 90 extra",
            "PAGESETUP MODIFY needs <name> <paper>",
        ),
        (
            "MODIFY Plot A4 0 297",
            "PAGESETUP MODIFY paper width and height must be finite numbers > 0",
        ),
        (
            "MODIFY Plot A4 210 297 1:1 45",
            "pagesetup.invalid_rotation",
        ),
    ] {
        let error = parse_pagesetup_argument(argument).expect_err(argument);
        assert!(error.contains(expected), "{argument}: {error}");
    }
}

#[test]
pub(crate) fn unquoted_two_token_names_are_read_positionally() {
    use crate::session::commands::parse_pagesetup_argument;
    use cad_app::LayoutPayload;

    // Two single-token names are read positionally, so `SAVE Plot A4` names a
    // setup `Plot` from a layout `A4` — the documented "quote a name with
    // spaces" boundary, not a silent reinterpretation.
    assert_eq!(
        parse_pagesetup_argument("SAVE Plot A4").expect("positional names"),
        LayoutPayload::PageSetupSave {
            name: "Plot".into(),
            layout: "A4".into(),
        }
    );
}
