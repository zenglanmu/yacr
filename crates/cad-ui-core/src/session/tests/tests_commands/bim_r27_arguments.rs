//! Round-45/47/48/49/50 BIM typed line:
//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//! [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
//! [NAME <name...>]`.
//!
//! Eight finite signed decimals, optionally followed in that fixed order by
//! the case-insensitive `PANEL` keyword with one finite signed decimal
//! thickness, then optional `XPOS` and `ZPOS` groups of one or more finite
//! signed decimal grid-line positions (the same `parse_signed_decimal` shape
//! `MULLION`/`MULLIONH` use: no exponent, no bare `.`/`5.`), then the optional
//! `MATERIAL` keyword whose tokens collect until the `NAME` keyword or the
//! end (at least one; `PANEL`/`XPOS`/`ZPOS`/`MATERIAL` words stay material
//! text), and finally the optional `NAME` keyword whose remaining
//! one-or-more tokens join with one space into the group name. Material and
//! name tokens join with one space and trim; the host owns the
//! `curtaingrid.material` and `curtaingrid.name` length/control validation.
//! The host owns the coordinate/positive-size bounds
//! (`curtaingrid.x/y/z/size`), the positive panel thickness bound
//! (`curtaingrid.panel`), the position bounds/order/count
//! (`curtaingrid.positions`), the payload shape (`curtaingrid.payload`) and
//! the frame cap (`curtaingrid.count`).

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

#[allow(clippy::too_many_arguments)]
fn curtaingrid_full(
    x: f64,
    y: f64,
    z: f64,
    width: f64,
    height: f64,
    spacing: f64,
    mullion: f64,
    depth: f64,
    panel: Option<f64>,
    x_positions: Vec<f64>,
    z_positions: Vec<f64>,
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
        x_positions,
        z_positions,
        material: None,
        name: None,
    })
}

#[allow(clippy::too_many_arguments)]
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
    curtaingrid_full(
        x,
        y,
        z,
        width,
        height,
        spacing,
        mullion,
        depth,
        panel,
        Vec::new(),
        Vec::new(),
    )
}

/// The base `1 2 3 4 5 6 7 8` line plus optional position groups.
fn cg_positions(x_positions: Vec<f64>, z_positions: Vec<f64>) -> ArchCommand {
    curtaingrid_full(
        1.0,
        2.0,
        3.0,
        4.0,
        5.0,
        6.0,
        7.0,
        8.0,
        None,
        x_positions,
        z_positions,
    )
}

/// The base `1 2 3 4 5 6 7 8 PANEL <panel>` line plus position groups.
fn cg_panel_positions(panel: f64, x_positions: Vec<f64>, z_positions: Vec<f64>) -> ArchCommand {
    curtaingrid_full(
        1.0,
        2.0,
        3.0,
        4.0,
        5.0,
        6.0,
        7.0,
        8.0,
        Some(panel),
        x_positions,
        z_positions,
    )
}

/// The signed `-1 +2 3.5 4 5 6 0.5 0.25` line plus optional position groups.
fn cg_signed_positions(x_positions: Vec<f64>, z_positions: Vec<f64>) -> ArchCommand {
    curtaingrid_full(
        -1.0,
        2.0,
        3.5,
        4.0,
        5.0,
        6.0,
        0.5,
        0.25,
        None,
        x_positions,
        z_positions,
    )
}

/// The base `1 2 3 4 5 6 7 8` line with an optional `PANEL`, position groups
/// and default group name.
fn cg_named_tail(
    panel: Option<f64>,
    x_positions: Vec<f64>,
    z_positions: Vec<f64>,
    name: Option<&str>,
) -> ArchCommand {
    ArchCommand::CurtainGrid(CurtainGridInput {
        x: 1.0,
        y: 2.0,
        z: 3.0,
        width: 4.0,
        height: 5.0,
        spacing: 6.0,
        mullion: 7.0,
        depth: 8.0,
        panel,
        x_positions,
        z_positions,
        material: None,
        name: name.map(str::to_string),
    })
}

/// The base `1 2 3 4 5 6 7 8` line with a group name.
fn cg_named(name: &str) -> ArchCommand {
    cg_named_tail(None, Vec::new(), Vec::new(), Some(name))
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
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 4..len - 3],
        &[CURTAINGRID_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 5..len - 4],
        &[MULLIONH_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 6..len - 5],
        &[MULLION_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 7..len - 6],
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
            1000000.0, -1000000.0, 0.0, 1000000.0, 1000000.0, 1000000.0, 1000000.0, 1000000.0,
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
            curtaingrid(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, Some(expected)),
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

#[test]
fn curtaingrid_parser_accepts_optional_xpos_and_zpos_positions() {
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 XPOS 1 2 3",
                "CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 2 3"
            )
            .expect("single XPOS group")
        ),
        cg_positions(vec![1.0, 2.0, 3.0], Vec::new())
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 ZPOS 3.5 -0.25",
                "CURTAINGRID 1 2 3 4 5 6 7 8 ZPOS 3.5 -0.25"
            )
            .expect("single ZPOS group")
        ),
        cg_positions(Vec::new(), vec![3.5, -0.25])
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "-1 +2 3.5 4 5 6 0.5 0.25 XPOS 1 +2 ZPOS -3 4.5",
                "CURTAINGRID -1 +2 3.5 4 5 6 0.5 0.25 XPOS 1 +2 ZPOS -3 4.5"
            )
            .expect("both position groups")
        ),
        cg_signed_positions(vec![1.0, 2.0], vec![-3.0, 4.5])
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 3",
                "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 3"
            )
            .expect("PANEL plus both position groups")
        ),
        cg_panel_positions(0.05, vec![1.0], vec![2.0, 3.0])
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "  1   2  3   4  5   6  7   8   XPOS   1   2   ZPOS   3  ",
                "CURTAINGRID   1   2  3   4  5   6  7   8   XPOS   1   2   ZPOS   3  "
            )
            .expect("surrounding/run whitespace is ignored")
        ),
        cg_positions(vec![1.0, 2.0], vec![3.0])
    );
}

#[test]
fn curtaingrid_parser_keywords_are_ascii_case_insensitive() {
    for keyword in ["XPOS", "xpos", "Xpos", "xPoS"] {
        let argument = format!("1 2 3 4 5 6 7 8 {keyword} 0.5 1.5");
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{keyword}: {reason}"))
            ),
            cg_positions(vec![0.5, 1.5], Vec::new()),
            "{keyword} is ASCII case-insensitive"
        );
    }
    for keyword in ["ZPOS", "zpos", "Zpos", "zPoS"] {
        let argument = format!("1 2 3 4 5 6 7 8 {keyword} 0.5 1.5");
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{keyword}: {reason}"))
            ),
            cg_positions(Vec::new(), vec![0.5, 1.5]),
            "{keyword} is ASCII case-insensitive"
        );
    }
    for (argument, x_positions, z_positions) in [
        (
            "1 2 3 4 5 6 7 8 panel 0.05 xpos 1 zpos 2",
            vec![1.0],
            vec![2.0],
        ),
        (
            "1 2 3 4 5 6 7 8 PaNeL 0.05 XpOs 1 2 zPoS 3",
            vec![1.0, 2.0],
            vec![3.0],
        ),
    ] {
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(argument, &text)
                    .unwrap_or_else(|reason| panic!("{argument}: {reason}"))
            ),
            cg_panel_positions(0.05, x_positions, z_positions),
            "{argument}"
        );
    }
}

#[test]
fn curtaingrid_parser_passes_position_values_to_the_host() {
    // Zero, negative and out-of-range positions keep their signed-decimal
    // shape and pass through; the host owns the range/order/count refusals.
    for (group, expected) in [
        ("XPOS 0", vec![0.0]),
        ("XPOS -1.5 +0.25 -0", vec![-1.5, 0.25, -0.0]),
        ("XPOS 1000001 -1000001", vec![1000001.0, -1000001.0]),
        ("ZPOS 0 -2.5 +3", vec![0.0, -2.5, 3.0]),
        ("ZPOS 1000001", vec![1000001.0]),
    ] {
        let argument = format!("1 2 3 4 5 6 7 8 {group}");
        let text = format!("CURTAINGRID {argument}");
        let (x_positions, z_positions) = if group.starts_with("XPOS") {
            (expected.clone(), Vec::new())
        } else {
            (Vec::new(), expected.clone())
        };
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{group}: {reason}"))
            ),
            cg_positions(x_positions, z_positions),
            "{group}"
        );
    }
}

#[test]
fn curtaingrid_parser_refuses_malformed_position_suffixes_by_name() {
    for argument in [
        // A keyword with no value or a keyword used as a value.
        "1 2 3 4 5 6 7 8 XPOS",
        "1 2 3 4 5 6 7 8 ZPOS",
        "1 2 3 4 5 6 7 8 PANEL 0.05 XPOS",
        "1 2 3 4 5 6 7 8 PANEL 0.05 ZPOS",
        "1 2 3 4 5 6 7 8 XPOS ZPOS 1",
        "1 2 3 4 5 6 7 8 XPOS XPOS 1",
        "1 2 3 4 5 6 7 8 ZPOS ZPOS 1",
        "1 2 3 4 5 6 7 8 ZPOS XPOS 1",
        "1 2 3 4 5 6 7 8 PANEL XPOS 1",
        "1 2 3 4 5 6 7 8 XPOS ZPOS",
        "1 2 3 4 5 6 7 8 ZPOS PANEL 0.05",
        // Duplicate keywords.
        "1 2 3 4 5 6 7 8 XPOS 1 XPOS 2",
        "1 2 3 4 5 6 7 8 ZPOS 1 ZPOS 2",
        "1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 XPOS 3",
        "1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 ZPOS 3",
        "1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1",
        "1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 PANEL 0.1",
        "1 2 3 4 5 6 7 8 PANEL 0.05 ZPOS 1 PANEL 0.1",
        "1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 PANEL 0.05",
        // Out of order (PANEL after a position group, XPOS after ZPOS).
        "1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05",
        "1 2 3 4 5 6 7 8 ZPOS 1 PANEL 0.05",
        "1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2",
        "1 2 3 4 5 6 7 8 ZPOS 1 2 XPOS 3 4",
        // Unknown keywords or extra tokens.
        "1 2 3 4 5 6 7 8 FOO 1",
        "1 2 3 4 5 6 7 8 XPOS 1 FOO 2",
        "1 2 3 4 5 6 7 8 ZPOS 1 BAR 2",
        "1 2 3 4 5 6 7 8 PANEL 0.05 0.1",
        "1 2 3 4 5 6 7 8 PANEL 0.05 1 2",
        // Non-numeric position values.
        "1 2 3 4 5 6 7 8 XPOS x",
        "1 2 3 4 5 6 7 8 XPOS 1 x",
        "1 2 3 4 5 6 7 8 XPOS 1e3",
        "1 2 3 4 5 6 7 8 XPOS .5",
        "1 2 3 4 5 6 7 8 XPOS 5.",
        "1 2 3 4 5 6 7 8 XPOS NaN",
        "1 2 3 4 5 6 7 8 XPOS Infinity",
        "1 2 3 4 5 6 7 8 XPOS 1,2",
        "1 2 3 4 5 6 7 8 ZPOS 1 bad",
        "1 2 3 4 5 6 7 8 ZPOS --1",
        // Control characters anywhere in the tail.
        "1 2 3 4 5 6 7 8 XPOS 1\u{0000}",
        "1 2 3 4 5 6 7 8 XPOS 1\u{0007}",
        "1 2 3 4 5 6 7 8 XPOS\u{0009}1",
        "1 2 3 4 5 6 7 8 ZPOS 1\u{0000}",
        "1 2 3 4 5 6 7 8 PANEL 0.05\u{0000} XPOS 1",
    ] {
        let text = format!("CURTAINGRID {argument}");
        let reason = refusal(parse_curtaingrid_argument(argument, &text), argument);
        assert!(
            reason.starts_with("curtaingrid.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn curtaingrid_parser_accepts_optional_name_suffix() {
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 NAME Lobby",
                "CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby"
            )
            .expect("simple name")
        ),
        cg_named("Lobby")
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 NAME Lobby West",
                "CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby West"
            )
            .expect("multi-token name")
        ),
        cg_named("Lobby West")
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "  1   2  3   4  5   6  7   8   NAME   Lobby    West  ",
                "CURTAINGRID   1   2  3   4  5   6  7   8   NAME   Lobby    West  "
            )
            .expect("name tokens join with one space")
        ),
        cg_named("Lobby West")
    );
    for keyword in ["NAME", "name", "Name", "nAmE"] {
        let argument = format!("1 2 3 4 5 6 7 8 {keyword} Lobby");
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{keyword}: {reason}"))
            ),
            cg_named("Lobby"),
            "{keyword} is ASCII case-insensitive"
        );
    }
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 PANEL 0.05 NAME Lobby",
                "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 NAME Lobby"
            )
            .expect("PANEL plus name")
        ),
        cg_named_tail(Some(0.05), Vec::new(), Vec::new(), Some("Lobby"))
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 NAME Lobby",
                "CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 NAME Lobby"
            )
            .expect("positions plus name")
        ),
        cg_named_tail(None, vec![1.0, 2.0], vec![3.0], Some("Lobby"))
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby West",
                "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby West"
            )
            .expect("all optional tails")
        ),
        cg_named_tail(Some(0.05), vec![1.0], vec![2.0], Some("Lobby West"))
    );
    // Once NAME is seen every remaining token is name text, even when it
    // looks like a keyword or a number.
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 NAME PANEL XPOS ZPOS NAME",
                "CURTAINGRID 1 2 3 4 5 6 7 8 NAME PANEL XPOS ZPOS NAME"
            )
            .expect("keyword-looking name tokens")
        ),
        cg_named("PANEL XPOS ZPOS NAME")
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 NAME Suite 101 XPOS 2",
                "CURTAINGRID 1 2 3 4 5 6 7 8 NAME Suite 101 XPOS 2"
            )
            .expect("numeric and keyword-looking name tokens")
        ),
        cg_named("Suite 101 XPOS 2")
    );
    // The host owns the name length (`curtaingrid.name`); the parser passes
    // long names through unchanged.
    let long_name = "x".repeat(65);
    let argument = format!("1 2 3 4 5 6 7 8 NAME {long_name}");
    let text = format!("CURTAINGRID {argument}");
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(&argument, &text).expect("host owns the name length")
        ),
        cg_named(&long_name)
    );
}

#[test]
fn curtaingrid_parser_refuses_malformed_name_suffixes_by_name() {
    for argument in [
        // A NAME keyword with no name token.
        "1 2 3 4 5 6 7 8 NAME",
        "1 2 3 4 5 6 7 8 NAME   ",
        "1 2 3 4 5 6 7 8 PANEL 0.05 NAME",
        "1 2 3 4 5 6 7 8 XPOS 1 NAME",
        "1 2 3 4 5 6 7 8 ZPOS 1 NAME",
        // NAME interrupts a position group before its first position.
        "1 2 3 4 5 6 7 8 XPOS NAME Lobby",
        "1 2 3 4 5 6 7 8 ZPOS NAME Lobby",
        // Control characters anywhere in the name.
        "1 2 3 4 5 6 7 8 NAME Lobby\u{0000}",
        "1 2 3 4 5 6 7 8 NAME Lobby\u{0007}",
        "1 2 3 4 5 6 7 8 NAME Lobby\u{009f}",
        // NAME cannot stand in for a required numeric value.
        "NAME 2 3 4 5 6 7 8",
        "1 2 3 4 5 6 NAME 8",
        "1 2 3 4 5 6 7 NAME",
    ] {
        let text = format!("CURTAINGRID {argument}");
        let reason = refusal(parse_curtaingrid_argument(argument, &text), argument);
        assert!(
            reason.starts_with("curtaingrid.payload"),
            "{argument}: {reason}"
        );
    }
}
