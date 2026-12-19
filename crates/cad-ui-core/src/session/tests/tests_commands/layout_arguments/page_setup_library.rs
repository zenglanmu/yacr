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
    use cad_app::LayoutPayload;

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
        },
        "a quoted first token is always a layout name, never a verb"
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
