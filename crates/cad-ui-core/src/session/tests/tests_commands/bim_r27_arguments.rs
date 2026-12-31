//! Round-45/47 BIM typed line:
//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//! [PANEL <thickness>]`.
//!
//! Exactly eight finite signed decimals, optionally followed by the
//! case-insensitive `PANEL` keyword and one finite signed decimal thickness
//! (the same `parse_signed_decimal` shape `MULLION`/`MULLIONH` use: no
//! exponent, no bare `.`/`5.`); there is no name token. The host owns the
//! coordinate/positive-size bounds (`curtaingrid.x/y/z/size`), the positive
//! panel thickness bound (`curtaingrid.panel`), the payload shape
//! (`curtaingrid.payload`) and the frame cap (`curtaingrid.count`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, CurtainGridInput};

use crate::session::commands::{
    ARGUMENT_SELECTORS, ASSEMBLYRENAME_SELECTOR, COMMAND_TABLE, CURTAINGRID_SELECTOR,
    MULLIONH_SELECTOR, MULLION_SELECTOR,
};
use crate::session::drawing_arguments::parse_curtaingrid_argument;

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

fn curtaingrid(
    x: f64,
    y: f64,
    z: f64,
    width: f64,
    height: f64,
    spacing: f64,
    mullion: f64,
    depth: f64,
    panel: Option<f64>,
) -> ArchCommand {
    ArchCommand::CurtainGrid(CurtainGridInput {
        x,
        y,
        z,
        width,
        height,
        spacing,
        mullion,
        depth,
        panel,
    })
}

#[test]
fn round45_curtaingrid_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = CURTAINGRID_SELECTOR;
    let id = CommandId::CurtainGrid;
    assert_eq!(selector, "CURTAINGRID");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("curtaingrid"), Some(id));
    assert_eq!(normalize_command(" curtain grid "), None);
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "CURTAINGRID is Work-only");
    assert!(
        ARGUMENT_SELECTORS.contains(&selector),
        "the selector is admitted for typed arguments"
    );
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(name, mapped)| *name == selector && *mapped == id)
            .count(),
        1,
        "one command-table row"
    );
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(_, mapped)| *mapped == id)
            .count(),
        1,
        "the command id owns exactly one table row"
    );
}

#[test]
fn round45_selector_is_appended_after_horizontal_mullion() {
    let len = ARGUMENT_SELECTORS.len();
    assert_eq!(&ARGUMENT_SELECTORS[len - 1..], &[CURTAINGRID_SELECTOR][..]);
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 2..len - 1],
        &[MULLIONH_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 3..len - 2],
        &[MULLION_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 4..len - 3],
        &[ASSEMBLYRENAME_SELECTOR][..]
    );
}

#[test]
fn round45_typed_line_splits_its_selector_and_preserves_the_argument() {
    assert_eq!(
        typed_command_argument("CURTAINGRID 1 2 3 4 5 6 0.5 0.25"),
        Some(("CURTAINGRID", "1 2 3 4 5 6 0.5 0.25"))
    );
    assert_eq!(
        typed_command_argument("curtaingrid -1 +2 3.5 4 5 6 0.5 0.25"),
        Some(("CURTAINGRID", "-1 +2 3.5 4 5 6 0.5 0.25"))
    );
    assert_eq!(
        typed_command_argument("CURTAINGRID  1    2  3   4  5   6  0.5   0.25 "),
        Some(("CURTAINGRID", "1    2  3   4  5   6  0.5   0.25")),
        "inner whitespace runs are kept; the separator and trailing whitespace are trimmed"
    );
    assert!(
        typed_command_argument("CURTAINGRID").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("CURTAINGRIDX 1 2 3 4 5 6 0.5 0.25").is_none());
}

#[test]
fn curtaingrid_parser_builds_the_exact_payload() {
    assert_eq!(
        architecture(
            parse_curtaingrid_argument("1 2 3 4 5 6 7 8", "CURTAINGRID 1 2 3 4 5 6 7 8")
                .expect("ints")
        ),
        curtaingrid(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, None)
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "-1.5 +2.25 -0.5 3.75 0.5 1.25 0.05 0.1",
                "CURTAINGRID -1.5 +2.25 -0.5 3.75 0.5 1.25 0.05 0.1"
            )
            .expect("signed decimals")
        ),
        curtaingrid(-1.5, 2.25, -0.5, 3.75, 0.5, 1.25, 0.05, 0.1, None)
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1000000 -1000000 0 1000000 1000000 1000000 1000000 1000000",
                "CURTAINGRID 1000000 -1000000 0 1000000 1000000 1000000 1000000 1000000"
            )
            .expect("extent bounds pass through to the host")
        ),
        curtaingrid(
            1000000.0,
            -1000000.0,
            0.0,
            1000000.0,
            1000000.0,
            1000000.0,
            1000000.0,
            1000000.0,
            None,
        )
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "  1   2  3   4  5   6  7   8  ",
                "CURTAINGRID   1   2  3   4  5   6  7   8  "
            )
            .expect("surrounding/run whitespace is ignored")
        ),
        curtaingrid(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, None)
    );
}

#[test]
fn curtaingrid_parser_passes_semantic_bounds_to_the_host() {
    // Out-of-range coordinates / non-positive sizes are host refusals
    // (`curtaingrid.x/y/z/size`), not parser refusals.
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1000001 2 3 4 5 6 7 8",
                "CURTAINGRID 1000001 2 3 4 5 6 7 8"
            )
            .expect("coordinate bound is the host's")
        ),
        curtaingrid(1000001.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, None)
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument("1 2 3 0 -1 6 -2 8", "CURTAINGRID 1 2 3 0 -1 6 -2 8")
                .expect("negative sizes are the host's")
        ),
        curtaingrid(1.0, 2.0, 3.0, 0.0, -1.0, 6.0, -2.0, 8.0, None)
    );
}

#[test]
fn curtaingrid_parser_accepts_optional_panel_thickness() {
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 PANEL 0.05",
                "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05"
            )
            .expect("integer panel thickness")
        ),
        curtaingrid(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, Some(0.05))
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "-1.5 +2.25 -0.5 3.75 0.5 0.1 0.05 0.1 PANEL 12",
                "CURTAINGRID -1.5 +2.25 -0.5 3.75 0.5 0.1 0.05 0.1 PANEL 12"
            )
            .expect("integer thickness")
        ),
        curtaingrid(-1.5, 2.25, -0.5, 3.75, 0.5, 0.1, 0.05, 0.1, Some(12.0))
    );
    for keyword in ["PANEL", "panel", "Panel", "pAnEl"] {
        let argument = format!("1 2 3 4 5 6 7 8 {keyword} 0.025");
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{keyword}: {reason}"))
            ),
            curtaingrid(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, Some(0.025)),
            "{keyword} is ASCII case-insensitive"
        );
    }
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "  1   2  3   4  5   6  7   8   PANEL   0.05  ",
                "CURTAINGRID   1   2  3   4  5   6  7   8   PANEL   0.05  "
            )
            .expect("surrounding/run whitespace is ignored")
        ),
        curtaingrid(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, Some(0.05))
    );
}

#[test]
fn curtaingrid_parser_passes_panel_thickness_to_the_host() {
    // The positive-thickness bound (`curtaingrid.panel`) is a host refusal:
    // zero/negative tokens keep their signed-decimal shape and pass through.
    for (thickness, expected) in [("0", 0.0), ("-1.5", -1.5), ("+0.25", 0.25)] {
        let argument = format!("1 2 3 4 5 6 7 8 PANEL {thickness}");
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{thickness}: {reason}"))
            ),
            curtaingrid(
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, Some(expected)
            ),
            "{thickness}"
        );
    }
}

#[test]
fn curtaingrid_parser_refuses_malformed_panel_suffix_by_name() {
    for (argument, text) in [
        ("1 2 3 4 5 6 7 8 PANEL", "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL"),
        (
            "1 2 3 4 5 6 7 8 PANEL 0.05 0.1",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 0.1",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL PANEL",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL PANEL",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL x",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL x",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL 1e3",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 1e3",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL .5",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL .5",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL 5.",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 5.",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL Infinity",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL Infinity",
        ),
        (
            "1 2 3 4 5 6 7 8 BANEL 0.05",
            "CURTAINGRID 1 2 3 4 5 6 7 8 BANEL 0.05",
        ),
        (
            "1 2 3 4 5 6 7 8 9 PANEL",
            "CURTAINGRID 1 2 3 4 5 6 7 8 9 PANEL",
        ),
        (
            "1 2 3 4 5 6 7 8 PANEL 0.05\u{0000}",
            "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05\u{0000}",
        ),
    ] {
        let reason = refusal(parse_curtaingrid_argument(argument, text), argument);
        assert!(reason.starts_with("curtaingrid.payload"), "{reason}");
    }
}

#[test]
fn curtaingrid_parser_refuses_missing_and_extra_tokens_by_name() {
    for (argument, text) in [
        ("", "CURTAINGRID"),
        ("   ", "CURTAINGRID   "),
        ("1", "CURTAINGRID 1"),
        ("1 2 3 4 5 6 7", "CURTAINGRID 1 2 3 4 5 6 7"),
    ] {
        let reason = refusal(parse_curtaingrid_argument(argument, text), argument);
        assert!(reason.starts_with("curtaingrid.payload"), "{reason}");
    }
    for (argument, text) in [
        ("1 2 3 4 5 6 7 8 9", "CURTAINGRID 1 2 3 4 5 6 7 8 9"),
        ("1 2 3 4 5 6 7 8 Post", "CURTAINGRID 1 2 3 4 5 6 7 8 Post"),
    ] {
        let reason = refusal(parse_curtaingrid_argument(argument, text), argument);
        assert!(reason.starts_with("curtaingrid.payload"), "{reason}");
    }
}

#[test]
fn curtaingrid_parser_refuses_malformed_numeric_lines_by_name() {
    for (argument, text) in [
        ("bad 2 3 4 5 6 7 8", "CURTAINGRID bad 2 3 4 5 6 7 8"),
        ("1 bad 3 4 5 6 7 8", "CURTAINGRID 1 bad 3 4 5 6 7 8"),
        ("1 2 bad 4 5 6 7 8", "CURTAINGRID 1 2 bad 4 5 6 7 8"),
        ("1 2 3 bad 5 6 7 8", "CURTAINGRID 1 2 3 bad 5 6 7 8"),
        ("1 2 3 4 bad 6 7 8", "CURTAINGRID 1 2 3 4 bad 6 7 8"),
        ("1 2 3 4 5 bad 7 8", "CURTAINGRID 1 2 3 4 5 bad 7 8"),
        ("1 2 3 4 5 6 bad 8", "CURTAINGRID 1 2 3 4 5 6 bad 8"),
        ("1 2 3 4 5 6 7 bad", "CURTAINGRID 1 2 3 4 5 6 7 bad"),
        ("1e3 2 3 4 5 6 7 8", "CURTAINGRID 1e3 2 3 4 5 6 7 8"),
        (".5 2 3 4 5 6 7 8", "CURTAINGRID .5 2 3 4 5 6 7 8"),
        ("5. 2 3 4 5 6 7 8", "CURTAINGRID 5. 2 3 4 5 6 7 8"),
        (
            "1\u{0000} 2 3 4 5 6 7 8",
            "CURTAINGRID 1\u{0000} 2 3 4 5 6 7 8",
        ),
        (
            "1 2 3 4 5 6 7 8\u{0007}",
            "CURTAINGRID 1 2 3 4 5 6 7 8\u{0007}",
        ),
    ] {
        let reason = refusal(parse_curtaingrid_argument(argument, text), argument);
        assert!(reason.starts_with("curtaingrid.payload"), "{reason}");
    }
}
