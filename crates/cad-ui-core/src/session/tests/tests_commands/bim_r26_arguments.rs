//! Round-31/36 BIM typed lines:
//! `MULLION <x> <y> <z> <height> <width> <depth> [name...]` and
//! `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, MullionHInput, MullionInput};

use crate::session::commands::{
    ARGUMENT_SELECTORS, ASSEMBLYDELETE_SELECTOR, ASSEMBLYLIST_SELECTOR, ASSEMBLYRENAME_SELECTOR,
    COMMAND_TABLE, CURTAINGRID_SELECTOR, MULLIONH_SELECTOR, MULLION_SELECTOR,
};
use crate::session::drawing_arguments::{parse_mullion_argument, parse_mullion_h_argument};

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

fn mullion(
    x: f64,
    y: f64,
    z: f64,
    height: f64,
    width: f64,
    depth: f64,
    name: Option<&str>,
) -> ArchCommand {
    ArchCommand::Mullion(MullionInput {
        x,
        y,
        z,
        height,
        width,
        depth,
        name: name.map(str::to_string),
    })
}

fn mullion_h(
    x: f64,
    y: f64,
    z: f64,
    length: f64,
    height: f64,
    depth: f64,
    name: Option<&str>,
) -> ArchCommand {
    ArchCommand::MullionH(MullionHInput {
        x,
        y,
        z,
        length,
        height,
        depth,
        name: name.map(str::to_string),
    })
}

#[test]
fn round31_mullion_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = MULLION_SELECTOR;
    let id = CommandId::Mullion;
    assert_eq!(selector, "MULLION");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("mullion"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "MULLION is Work-only");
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
fn round31_selector_is_appended_after_assembly_rename() {
    let len = ARGUMENT_SELECTORS.len();
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 5..len - 3],
        &[MULLIONH_SELECTOR, CURTAINGRID_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 6..len - 5],
        &[MULLION_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 7..len - 6],
        &[ASSEMBLYRENAME_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 8..len - 7],
        &[ASSEMBLYLIST_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 9..len - 8],
        &[ASSEMBLYDELETE_SELECTOR][..]
    );
    assert_eq!(&ARGUMENT_SELECTORS[len - 10..len - 9], &["ASSEMBLY"][..]);
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 11..len - 10],
        &["PROJECTINFO"][..]
    );
}

#[test]
fn round45_curtaingrid_selector_is_appended_last() {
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
}

#[test]
fn round31_typed_line_splits_its_selector_and_preserves_the_argument() {
    assert_eq!(
        typed_command_argument("MULLION 1 2 3 4 0.5 0.25 Post A"),
        Some(("MULLION", "1 2 3 4 0.5 0.25 Post A"))
    );
    assert_eq!(
        typed_command_argument("mullion -1 +2 3.5 4 0.5 0.25"),
        Some(("MULLION", "-1 +2 3.5 4 0.5 0.25"))
    );
    assert_eq!(
        typed_command_argument("MULLION  1    2  3   4  5   6  Corner   Post "),
        Some(("MULLION", "1    2  3   4  5   6  Corner   Post")),
        "inner whitespace runs are kept; the separator and trailing whitespace are trimmed"
    );
    assert!(
        typed_command_argument("MULLION").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("MULLIONX 1 2 3 4 5 6").is_none());
}

#[test]
fn mullion_parser_builds_the_exact_payload() {
    assert_eq!(
        architecture(parse_mullion_argument("1 2 3 4 5 6", "MULLION 1 2 3 4 5 6").expect("ints")),
        mullion(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_argument(
                "-1.5 +2.25 -0.5 3.75 0.5 0.25",
                "MULLION -1.5 +2.25 -0.5 3.75 0.5 0.25"
            )
            .expect("signed decimals")
        ),
        mullion(-1.5, 2.25, -0.5, 3.75, 0.5, 0.25, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_argument(
                "1000000 -1000000 0 1000000 1000000 1000000",
                "MULLION 1000000 -1000000 0 1000000 1000000 1000000"
            )
            .expect("extent bounds pass through to the host")
        ),
        mullion(1000000.0, -1000000.0, 0.0, 1000000.0, 1000000.0, 1000000.0, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_argument("1 2 3 4 5 6 Mullion A", "MULLION 1 2 3 4 5 6 Mullion A")
                .expect("optional name")
        ),
        mullion(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("Mullion A"))
    );
    assert_eq!(
        architecture(
            parse_mullion_argument(
                "1 2 3 4 5 6  Corner   Post  ",
                "MULLION 1 2 3 4 5 6  Corner   Post  "
            )
            .expect("name tokens join with one space")
        ),
        mullion(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("Corner Post"))
    );
    assert_eq!(
        architecture(
            parse_mullion_argument("1 2 3 4 5 6 A B C D E F", "MULLION 1 2 3 4 5 6 A B C D E F")
                .expect("six-plus tokens are all name tokens")
        ),
        mullion(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("A B C D E F"))
    );
    assert_eq!(
        architecture(
            parse_mullion_argument("1 2 3 4 5 6   ", "MULLION 1 2 3 4 5 6   ")
                .expect("whitespace-only tail is no name")
        ),
        mullion(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, None)
    );
}

#[test]
fn mullion_parser_passes_semantic_bounds_and_name_controls_to_the_host() {
    // Out-of-range coordinates / non-positive sizes are host refusals
    // (`mullion.x`/`mullion.size`), not parser refusals.
    assert_eq!(
        architecture(
            parse_mullion_argument("1000001 2 3 4 5 6", "MULLION 1000001 2 3 4 5 6")
                .expect("coordinate bound is the host's")
        ),
        mullion(1000001.0, 2.0, 3.0, 4.0, 5.0, 6.0, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_argument("1 2 3 0 -1 6", "MULLION 1 2 3 0 -1 6")
                .expect("negative sizes are the host's")
        ),
        mullion(1.0, 2.0, 3.0, 0.0, -1.0, 6.0, None)
    );
    // Control characters inside a name token are forwarded; the host owns
    // `mullion.name`.
    let control_name = "1 2 3 4 5 6 A\u{0007}B";
    assert_eq!(
        architecture(
            parse_mullion_argument(control_name, "MULLION 1 2 3 4 5 6 A\u{0007}B")
                .expect("name validation is the host's")
        ),
        mullion(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("A\u{0007}B"))
    );
}

#[test]
fn mullion_parser_refuses_malformed_numeric_lines_by_name() {
    for (argument, text) in [
        ("", "MULLION"),
        ("   ", "MULLION   "),
        ("1", "MULLION 1"),
        ("1 2 3 4 5", "MULLION 1 2 3 4 5"),
    ] {
        let reason = refusal(parse_mullion_argument(argument, text), argument);
        assert!(reason.starts_with("mullion.payload"), "{reason}");
    }
    for (argument, text) in [
        ("bad 2 3 4 5 6", "MULLION bad 2 3 4 5 6"),
        ("1 bad 3 4 5 6", "MULLION 1 bad 3 4 5 6"),
        ("1 2 bad 4 5 6", "MULLION 1 2 bad 4 5 6"),
        ("1 2 3 bad 5 6", "MULLION 1 2 3 bad 5 6"),
        ("1 2 3 4 bad 6", "MULLION 1 2 3 4 bad 6"),
        ("1 2 3 4 5 bad", "MULLION 1 2 3 4 5 bad"),
        ("1e3 2 3 4 5 6", "MULLION 1e3 2 3 4 5 6"),
        (".5 2 3 4 5 6", "MULLION .5 2 3 4 5 6"),
        ("5. 2 3 4 5 6", "MULLION 5. 2 3 4 5 6"),
        ("1\u{0000} 2 3 4 5 6", "MULLION 1\u{0000} 2 3 4 5 6"),
        ("1 2 3 4 5 6\u{0007}", "MULLION 1 2 3 4 5 6\u{0007}"),
    ] {
        let reason = refusal(parse_mullion_argument(argument, text), argument);
        assert!(reason.starts_with("mullion.payload"), "{reason}");
    }
}

#[test]
fn round36_mullion_h_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = MULLIONH_SELECTOR;
    let id = CommandId::MullionH;
    assert_eq!(selector, "MULLIONH");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("mullionh"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "MULLIONH is Work-only");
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
fn round36_typed_line_splits_its_selector_and_preserves_the_argument() {
    assert_eq!(
        typed_command_argument("MULLIONH 1 2 3 4 0.5 0.25 Beam A"),
        Some(("MULLIONH", "1 2 3 4 0.5 0.25 Beam A"))
    );
    assert_eq!(
        typed_command_argument("mullionh -1 +2 3.5 4 0.5 0.25"),
        Some(("MULLIONH", "-1 +2 3.5 4 0.5 0.25"))
    );
    assert_eq!(
        typed_command_argument("MULLIONH  1    2  3   4  5   6  Beam   A "),
        Some(("MULLIONH", "1    2  3   4  5   6  Beam   A")),
        "inner whitespace runs are kept; the separator and trailing whitespace are trimmed"
    );
    assert!(
        typed_command_argument("MULLIONH").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("MULLIONHX 1 2 3 4 5 6").is_none());
}

#[test]
fn mullion_h_parser_builds_the_exact_payload() {
    assert_eq!(
        architecture(
            parse_mullion_h_argument("1 2 3 4 5 6", "MULLIONH 1 2 3 4 5 6").expect("ints")
        ),
        mullion_h(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_h_argument(
                "-1.5 +2.25 -0.5 3.75 0.5 0.25",
                "MULLIONH -1.5 +2.25 -0.5 3.75 0.5 0.25"
            )
            .expect("signed decimals")
        ),
        mullion_h(-1.5, 2.25, -0.5, 3.75, 0.5, 0.25, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_h_argument(
                "1000000 -1000000 0 1000000 1000000 1000000",
                "MULLIONH 1000000 -1000000 0 1000000 1000000 1000000"
            )
            .expect("extent bounds pass through to the host")
        ),
        mullion_h(1000000.0, -1000000.0, 0.0, 1000000.0, 1000000.0, 1000000.0, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_h_argument("1 2 3 4 5 6 Beam A", "MULLIONH 1 2 3 4 5 6 Beam A")
                .expect("optional name")
        ),
        mullion_h(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("Beam A"))
    );
    assert_eq!(
        architecture(
            parse_mullion_h_argument(
                "1 2 3 4 5 6  Beam   A  ",
                "MULLIONH 1 2 3 4 5 6  Beam   A  "
            )
            .expect("name tokens join with one space")
        ),
        mullion_h(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("Beam A"))
    );
    assert_eq!(
        architecture(
            parse_mullion_h_argument(
                "1 2 3 4 5 6 A B C D E F",
                "MULLIONH 1 2 3 4 5 6 A B C D E F"
            )
            .expect("six-plus tokens are all name tokens")
        ),
        mullion_h(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("A B C D E F"))
    );
    assert_eq!(
        architecture(
            parse_mullion_h_argument("1 2 3 4 5 6   ", "MULLIONH 1 2 3 4 5 6   ")
                .expect("whitespace-only tail is no name")
        ),
        mullion_h(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, None)
    );
}

#[test]
fn mullion_h_parser_passes_semantic_bounds_and_name_controls_to_the_host() {
    // Out-of-range coordinates / non-positive sizes are host refusals
    // (`mullionh.x`/`mullionh.size`), not parser refusals.
    assert_eq!(
        architecture(
            parse_mullion_h_argument("1000001 2 3 4 5 6", "MULLIONH 1000001 2 3 4 5 6")
                .expect("coordinate bound is the host's")
        ),
        mullion_h(1000001.0, 2.0, 3.0, 4.0, 5.0, 6.0, None)
    );
    assert_eq!(
        architecture(
            parse_mullion_h_argument("1 2 3 0 -1 6", "MULLIONH 1 2 3 0 -1 6")
                .expect("negative sizes are the host's")
        ),
        mullion_h(1.0, 2.0, 3.0, 0.0, -1.0, 6.0, None)
    );
    // Control characters inside a name token are forwarded; the host owns
    // `mullionh.name`.
    assert_eq!(
        architecture(
            parse_mullion_h_argument("1 2 3 4 5 6 A\u{0007}B", "MULLIONH 1 2 3 4 5 6 A\u{0007}B")
                .expect("name validation is the host's")
        ),
        mullion_h(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some("A\u{0007}B"))
    );
    // Name length (64/65) is also the host's (`mullionh.name`); the parser
    // joins and forwards the remaining tokens unchanged.
    for width in [64usize, 65] {
        let long = "A".repeat(width);
        let argument = format!("1 2 3 4 5 6 {long}");
        let text = format!("MULLIONH {argument}");
        assert_eq!(
            architecture(
                parse_mullion_h_argument(&argument, &text).expect("name width is the host's")
            ),
            mullion_h(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Some(long.as_str()))
        );
    }
    assert_eq!(
        architecture(
            parse_mullion_h_argument(
                "1 2 3 4 5 6 \u{56fe}\u{5143} \u{7ad6}\u{6803}",
                "MULLIONH 1 2 3 4 5 6 \u{56fe}\u{5143} \u{7ad6}\u{6803}"
            )
            .expect("non-ASCII names pass through")
        ),
        mullion_h(
            1.0,
            2.0,
            3.0,
            4.0,
            5.0,
            6.0,
            Some("\u{56fe}\u{5143} \u{7ad6}\u{6803}")
        )
    );
}

#[test]
fn mullion_h_parser_refuses_malformed_numeric_lines_by_name() {
    for (argument, text) in [
        ("", "MULLIONH"),
        ("   ", "MULLIONH   "),
        ("1", "MULLIONH 1"),
        ("1 2 3 4 5", "MULLIONH 1 2 3 4 5"),
    ] {
        let reason = refusal(parse_mullion_h_argument(argument, text), argument);
        assert!(reason.starts_with("mullionh.payload"), "{reason}");
    }
    for (argument, text) in [
        ("bad 2 3 4 5 6", "MULLIONH bad 2 3 4 5 6"),
        ("1 bad 3 4 5 6", "MULLIONH 1 bad 3 4 5 6"),
        ("1 2 bad 4 5 6", "MULLIONH 1 2 bad 4 5 6"),
        ("1 2 3 bad 5 6", "MULLIONH 1 2 3 bad 5 6"),
        ("1 2 3 4 bad 6", "MULLIONH 1 2 3 4 bad 6"),
        ("1 2 3 4 5 bad", "MULLIONH 1 2 3 4 5 bad"),
        ("1e3 2 3 4 5 6", "MULLIONH 1e3 2 3 4 5 6"),
        (".5 2 3 4 5 6", "MULLIONH .5 2 3 4 5 6"),
        ("5. 2 3 4 5 6", "MULLIONH 5. 2 3 4 5 6"),
        ("1\u{0000} 2 3 4 5 6", "MULLIONH 1\u{0000} 2 3 4 5 6"),
        ("1 2 3 4 5 6\u{0007}", "MULLIONH 1 2 3 4 5 6\u{0007}"),
    ] {
        let reason = refusal(parse_mullion_h_argument(argument, text), argument);
        assert!(reason.starts_with("mullionh.payload"), "{reason}");
    }
}
