//! Typed-argument contracts for `OPENING` (rectangular leaf-less hosted opening).
//!
//! The host parser owns the four-number shape; wall read, range checks, modeler
//! availability and the boolean run stay in `cad-app` (`opening.*` markers).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, HostedOpeningInput, SlabOpeningInput};

use crate::session::commands::{ARGUMENT_SELECTORS, OPENING_SELECTOR};
use crate::session::drawing_arguments::parse_opening_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn refusal(argument: &str) -> String {
    match parse_opening_argument(argument, &format!("OPENING {argument}")) {
        Err(reason) => reason,
        Ok(_) => panic!("expected a refusal for {argument}, but the parser accepted it"),
    }
}

#[test]
fn opening_is_a_canonical_bim_selector_with_a_typed_argument_form() {
    assert_eq!(normalize_command("OPENING"), Some(CommandId::Opening));
    assert_eq!(canonical_command_name("OPENING"), Some("OPENING"));
    assert!(ARGUMENT_SELECTORS.contains(&OPENING_SELECTOR));
    assert_eq!(
        typed_command_argument("OPENING 0.5 0.2 0.6 0.0"),
        Some(("OPENING", "0.5 0.2 0.6 0.0"))
    );
    assert_eq!(
        typed_command_argument("  opening\t0.5 1.2 1.5 0.9  "),
        Some(("OPENING", "0.5 1.2 1.5 0.9"))
    );
    assert_eq!(
        typed_command_argument("OPENING FLOOR 1.5 2 2.5 1.0"),
        Some(("OPENING", "FLOOR 1.5 2 2.5 1.0"))
    );
    assert_eq!(typed_command_argument("OPENING"), None);
}

#[test]
fn opening_parses_offset_width_height_and_sill_as_signed_decimals() {
    assert_eq!(
        architecture(
            parse_opening_argument("0.5 0.2 0.6 0.0", "OPENING 0.5 0.2 0.6 0.0").expect("opening")
        ),
        ArchCommand::Opening(HostedOpeningInput {
            offset: 0.5,
            width: 0.2,
            height: 0.6,
            sill: 0.0,
        })
    );
    // Signs are inside the syntax gate; the host validates the range.
    assert_eq!(
        architecture(
            parse_opening_argument("-1.5 +2 1.25 -0.5", "OPENING -1.5 +2 1.25 -0.5")
                .expect("signed opening")
        ),
        ArchCommand::Opening(HostedOpeningInput {
            offset: -1.5,
            width: 2.0,
            height: 1.25,
            sill: -0.5,
        })
    );
}

#[test]
fn opening_parses_explicit_floor_and_roof_hosts() {
    assert_eq!(
        architecture(
            parse_opening_argument("FLOOR 1.5 2 2.5 1.0", "OPENING FLOOR 1.5 2 2.5 1.0")
                .expect("floor opening")
        ),
        ArchCommand::FloorOpening(SlabOpeningInput {
            center_x: 1.5,
            center_y: 2.0,
            width: 2.5,
            depth: 1.0,
        })
    );
    // The host keyword is case-insensitive and signs stay inside the syntax
    // gate; the host validates the range and the selected slab's extents.
    assert_eq!(
        architecture(
            parse_opening_argument("roof -1.5 +2 1.25 -0.5", "OPENING roof -1.5 +2 1.25 -0.5")
                .expect("roof opening")
        ),
        ArchCommand::RoofOpening(SlabOpeningInput {
            center_x: -1.5,
            center_y: 2.0,
            width: 1.25,
            depth: -0.5,
        })
    );
}

#[test]
fn opening_refuses_malformed_or_unknown_slab_host_forms_by_marker() {
    for argument in [
        "FLOOR",
        "FLOOR 1 2 3",
        "FLOOR 1 2 3 4 5",
        "ROOF 1 2 3",
        "ROOF 1 2 3 nope",
        "ROOF 1 2 3 4 CIRCLE",
        // A wall keyword is not part of the grammar: walls use the bare form.
        "WALL 0.5 0.2 0.6 0.0",
    ] {
        let reason = refusal(argument);
        assert!(
            reason.starts_with("opening.payload:"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn opening_refuses_non_rectangular_shapes_and_malformed_arguments_by_marker() {
    for argument in [
        "",
        "0.5 0.2 0.6",
        "0.5 0.2 0.6 0.0 0.1",
        // Shaped/arched/elliptical/custom profiles are not modelled: a profile
        // keyword is outside the rectangle grammar and refused, not reinterpreted.
        "0.5 0.2 0.6 0.0 ARCH",
        "0.5 0.2 0.6 0.0 ELLIPSE",
        "0.5 0.2 0.6 0.0 PROFILE",
        "0.5 nope 0.6 0.0",
        "0.5 0.2 0.6 nope",
    ] {
        let reason = refusal(argument);
        assert!(
            reason.starts_with("opening.payload:"),
            "{argument}: {reason}"
        );
    }
}
