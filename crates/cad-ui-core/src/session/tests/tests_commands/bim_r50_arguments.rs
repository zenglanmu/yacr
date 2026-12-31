//! Round-50 BIM typed line: the optional `MATERIAL <material...>` tail of
//! `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
//! [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
//! [NAME <name...>]`.
//!
//! `MATERIAL` is ASCII case-insensitive, appears once between `ZPOS` and
//! `NAME`, and collects one or more tokens until a standalone `NAME` keyword
//! or the end; tokens that look like `PANEL`/`XPOS`/`ZPOS`/`MATERIAL` stay
//! material text. Material and name tokens join with one space and trim. A
//! standalone `NAME` ends the material run and starts the group name, so
//! `MATERIAL Glass NAME Corner` means material `Glass` + name `Corner`; a
//! material token can never contain the standalone `NAME` keyword. The host
//! owns the `curtaingrid.material` length/control validation (the parser
//! refuses raw control characters globally) and the panel-presence rule, so
//! `MATERIAL` without `PANEL` or `NAME` still parses.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use crate::session::drawing_arguments::parse_curtaingrid_argument;
use cad_app::{ArchCommand, CommandPayload, CurtainGridInput};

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

/// The base `1 2 3 4 5 6 7 8` line with an optional `PANEL`, position groups,
/// material and group name.
fn cg_material_tail(
    panel: Option<f64>,
    x_positions: Vec<f64>,
    z_positions: Vec<f64>,
    material: Option<&str>,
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
        material: material.map(str::to_string),
        name: name.map(str::to_string),
    })
}

#[test]
fn curtaingrid_parser_accepts_optional_material_suffix() {
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 MATERIAL Glass",
                "CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass"
            )
            .expect("simple material")
        ),
        cg_material_tail(None, Vec::new(), Vec::new(), Some("Glass"), None)
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 MATERIAL Tempered Glass",
                "CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Tempered Glass"
            )
            .expect("multi-token material")
        ),
        cg_material_tail(None, Vec::new(), Vec::new(), Some("Tempered Glass"), None)
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "  1   2  3   4  5   6  7   8   MATERIAL   Tempered    Glass  ",
                "CURTAINGRID   1   2  3   4  5   6  7   8   MATERIAL   Tempered    Glass  "
            )
            .expect("material tokens join with one space")
        ),
        cg_material_tail(None, Vec::new(), Vec::new(), Some("Tempered Glass"), None)
    );
    for keyword in ["MATERIAL", "material", "Material", "mAtErIaL"] {
        let argument = format!("1 2 3 4 5 6 7 8 {keyword} Glass");
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{keyword}: {reason}"))
            ),
            cg_material_tail(None, Vec::new(), Vec::new(), Some("Glass"), None),
            "{keyword} is ASCII case-insensitive"
        );
    }
    // The material run swallows keyword-looking tokens until NAME or the end:
    // only a standalone NAME ends it. A repeated MATERIAL word is material
    // text, not a duplicate keyword.
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL",
                "CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL"
            )
            .expect("keyword-looking material tokens")
        ),
        cg_material_tail(
            None,
            Vec::new(),
            Vec::new(),
            Some("PANEL XPOS ZPOS MATERIAL"),
            None
        )
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 MATERIAL Glass PANEL 0.05",
                "CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass PANEL 0.05"
            )
            .expect("PANEL after MATERIAL is material text")
        ),
        cg_material_tail(None, Vec::new(), Vec::new(), Some("Glass PANEL 0.05"), None)
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 MATERIAL Glass MATERIAL Steel",
                "CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass MATERIAL Steel"
            )
            .expect("a second MATERIAL word is material text")
        ),
        cg_material_tail(
            None,
            Vec::new(),
            Vec::new(),
            Some("Glass MATERIAL Steel"),
            None
        )
    );
    // A standalone NAME ends the material run and starts the group name.
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner",
                "CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner"
            )
            .expect("MATERIAL followed by NAME")
        ),
        cg_material_tail(None, Vec::new(), Vec::new(), Some("Glass"), Some("Corner"))
    );
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 MATERIAL Tempered Glass NAME Lobby West",
                "CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Tempered Glass NAME Lobby West"
            )
            .expect("multi-token material and name")
        ),
        cg_material_tail(
            None,
            Vec::new(),
            Vec::new(),
            Some("Tempered Glass"),
            Some("Lobby West")
        )
    );
    for name_keyword in ["NAME", "name", "Name", "nAmE"] {
        let argument = format!("1 2 3 4 5 6 7 8 MATERIAL Glass {name_keyword} Corner");
        let text = format!("CURTAINGRID {argument}");
        assert_eq!(
            architecture(
                parse_curtaingrid_argument(&argument, &text)
                    .unwrap_or_else(|reason| panic!("{name_keyword}: {reason}"))
            ),
            cg_material_tail(None, Vec::new(), Vec::new(), Some("Glass"), Some("Corner")),
            "{name_keyword} ends the material run case-insensitively"
        );
    }
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 2 ZPOS 3 MATERIAL Glass NAME Lobby West",
                "CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 2 ZPOS 3 MATERIAL Glass NAME Lobby West"
            )
            .expect("all optional tails")
        ),
        cg_material_tail(
            Some(0.05),
            vec![1.0, 2.0],
            vec![3.0],
            Some("Glass"),
            Some("Lobby West")
        )
    );
    // The parser accepts MATERIAL without NAME/panel; the host owns the
    // `curtaingrid.material` (and panel-presence) semantic validation.
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 MATERIAL Glass",
                "CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 MATERIAL Glass"
            )
            .expect("MATERIAL without NAME or PANEL")
        ),
        cg_material_tail(None, vec![1.0], vec![2.0], Some("Glass"), None)
    );
    // NAME first swallows the MATERIAL text as name tokens.
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(
                "1 2 3 4 5 6 7 8 NAME Corner MATERIAL Glass",
                "CURTAINGRID 1 2 3 4 5 6 7 8 NAME Corner MATERIAL Glass"
            )
            .expect("MATERIAL after NAME is name text")
        ),
        cg_material_tail(
            None,
            Vec::new(),
            Vec::new(),
            None,
            Some("Corner MATERIAL Glass")
        )
    );
    // The host owns the material length (`curtaingrid.material`); the parser
    // passes long material text through unchanged.
    let long_material = "m".repeat(65);
    let argument = format!("1 2 3 4 5 6 7 8 MATERIAL {long_material}");
    let text = format!("CURTAINGRID {argument}");
    assert_eq!(
        architecture(
            parse_curtaingrid_argument(&argument, &text).expect("host owns the material length")
        ),
        cg_material_tail(
            None,
            Vec::new(),
            Vec::new(),
            Some(long_material.as_str()),
            None
        )
    );
}

#[test]
fn curtaingrid_parser_refuses_malformed_material_suffixes_by_name() {
    for argument in [
        // A MATERIAL keyword with no material token.
        "1 2 3 4 5 6 7 8 MATERIAL",
        "1 2 3 4 5 6 7 8 MATERIAL   ",
        "1 2 3 4 5 6 7 8 PANEL 0.05 MATERIAL",
        "1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 MATERIAL",
        // A standalone NAME immediately ends the material run: no value.
        "1 2 3 4 5 6 7 8 MATERIAL NAME Corner",
        "1 2 3 4 5 6 7 8 MATERIAL NAME",
        // NAME after the material still needs a name token.
        "1 2 3 4 5 6 7 8 MATERIAL Glass NAME",
        // Control characters anywhere in the material or name.
        "1 2 3 4 5 6 7 8 MATERIAL Glass\u{0000}",
        "1 2 3 4 5 6 7 8 MATERIAL Glass\u{0007}",
        "1 2 3 4 5 6 7 8 MATERIAL Glass\u{009f}",
        "1 2 3 4 5 6 7 8 MATERIAL\u{0009}Glass",
        "1 2 3 4 5 6 7 8 MATERIAL Glass NAME Lobby\u{0000}",
        // MATERIAL cannot replace a required numeric value.
        "MATERIAL Glass 3 4 5 6 7 8",
        "1 2 3 4 5 6 MATERIAL 8",
        // Duplicate or out-of-order earlier keywords stay payload errors.
        "1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1 MATERIAL Glass",
        "1 2 3 4 5 6 7 8 XPOS 1 XPOS 2 MATERIAL Glass",
        "1 2 3 4 5 6 7 8 ZPOS 1 ZPOS 2 MATERIAL Glass",
        "1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2 MATERIAL Glass",
        "1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05 MATERIAL Glass",
        "1 2 3 4 5 6 7 8 ZPOS 1 PANEL 0.05 MATERIAL Glass",
        "1 2 3 4 5 6 7 8 XPOS MATERIAL Glass",
        "1 2 3 4 5 6 7 8 ZPOS MATERIAL Glass",
        // Unknown keywords before MATERIAL stay payload errors.
        "1 2 3 4 5 6 7 8 FOO 1 MATERIAL Glass",
        "1 2 3 4 5 6 7 8 XPOS 1 FOO 2 MATERIAL Glass",
    ] {
        let text = format!("CURTAINGRID {argument}");
        let reason = refusal(parse_curtaingrid_argument(argument, &text), argument);
        assert!(
            reason.starts_with("curtaingrid.payload"),
            "{argument}: {reason}"
        );
    }
}
