//! Round-11 BIM typed lines: `OPENINGPROFILESLAB`, `SCHEDULE` and `LEGEND`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, LegendInput, OpeningProfileSlabInput, ScheduleInput,
};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE};
use crate::session::drawing_arguments::{
    parse_legend_argument, parse_opening_profile_slab_argument, parse_schedule_argument,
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
fn the_round11_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("OPENINGPROFILESLAB", CommandId::OpeningProfileSlab),
        ("SCHEDULE", CommandId::Schedule),
        ("LEGEND", CommandId::Legend),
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
    assert_eq!(
        typed_command_argument("OPENINGPROFILESLAB FLOOR 1 2 3 4 CIRCLE"),
        Some(("OPENINGPROFILESLAB", "FLOOR 1 2 3 4 CIRCLE"))
    );
    assert_eq!(
        typed_command_argument("SCHEDULE 0 0 Floor Plan"),
        Some(("SCHEDULE", "0 0 Floor Plan"))
    );
    assert_eq!(
        typed_command_argument("LEGEND 1.5 -2 Legend A"),
        Some(("LEGEND", "1.5 -2 Legend A"))
    );
    assert!(typed_command_argument("OPENINGPROFILESLAB").is_none());
    assert!(typed_command_argument("SCHEDULE").is_none());
    assert!(typed_command_argument("LEGEND").is_none());
    assert!(typed_command_argument("openingprofileslabx").is_none());
}

#[test]
fn the_opening_profile_slab_parser_normalizes_host_and_shape_case() {
    for (host, canonical_host, shape, canonical_shape) in [
        ("FLOOR", "FLOOR", "CIRCLE", "CIRCLE"),
        ("floor", "FLOOR", "circle", "CIRCLE"),
        ("Floor", "FLOOR", "Ellipse", "ELLIPSE"),
        ("ROOF", "ROOF", "ELLIPSE", "ELLIPSE"),
        ("roof", "ROOF", "circle", "CIRCLE"),
    ] {
        let argument = format!("{host} 1.5 -2 +3 0.5 {shape}");
        let text = format!("OPENINGPROFILESLAB {argument}");
        assert_eq!(
            architecture(
                parse_opening_profile_slab_argument(&argument, &text)
                    .expect("valid opening profile slab")
            ),
            ArchCommand::OpeningProfileSlab(OpeningProfileSlabInput {
                host_kind: canonical_host.into(),
                x: 1.5,
                y: -2.0,
                width: 3.0,
                depth: 0.5,
                shape: canonical_shape.into(),
            }),
            "{host} {shape}"
        );
    }
}

#[test]
fn the_opening_profile_slab_parser_refuses_wrong_arity_hosts_shapes_and_numbers() {
    for argument in [
        "",
        "FLOOR 1 2 3 4",
        "FLOOR 1 2 3 4 CIRCLE extra",
        "WALL 1 2 3 4 CIRCLE",
        "FLOOR 1 2 3 4 RECT",
        "FLOOR 1 2 3 4 ARCH",
        "FLOOR 1 nope 3 4 CIRCLE",
        "FLOOR 1 2 nope 4 CIRCLE",
        "FLOOR 1 2 3 nope CIRCLE",
        "FLOOR 1 2 3 4 5 CIRCLE",
    ] {
        let text = format!("OPENINGPROFILESLAB {argument}");
        let reason = refusal(
            parse_opening_profile_slab_argument(argument, &text),
            argument,
        );
        assert!(
            reason.starts_with("openingslabprofile.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn the_schedule_parser_maps_coordinates_and_optional_title() {
    assert_eq!(
        architecture(
            parse_schedule_argument("1.5 -2", "SCHEDULE 1.5 -2").expect("schedule without a title")
        ),
        ArchCommand::Schedule(ScheduleInput {
            x: 1.5,
            y: -2.0,
            title: None,
        })
    );
    assert_eq!(
        architecture(
            parse_schedule_argument("+2 3 Floor Plan A", "SCHEDULE +2 3 Floor Plan A")
                .expect("schedule with a title")
        ),
        ArchCommand::Schedule(ScheduleInput {
            x: 2.0,
            y: 3.0,
            title: Some("Floor Plan A".into()),
        })
    );
    // The title is the remaining tokens joined by single spaces.
    assert_eq!(
        architecture(
            parse_schedule_argument("0 0  Door   Window  Schedule ", "SCHEDULE 0 0 Door Window")
                .expect("whitespace-normalized title")
        ),
        ArchCommand::Schedule(ScheduleInput {
            x: 0.0,
            y: 0.0,
            title: Some("Door Window Schedule".into()),
        })
    );
}

#[test]
fn the_schedule_parser_refuses_missing_or_non_numeric_coordinates() {
    for argument in ["", "1", "nope 2", "1 nope", "1e3 2", "1 2e3 title"] {
        let text = format!("SCHEDULE {argument}");
        let reason = refusal(parse_schedule_argument(argument, &text), argument);
        assert!(
            reason.starts_with("schedule.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn the_legend_parser_maps_coordinates_and_optional_title() {
    assert_eq!(
        architecture(
            parse_legend_argument("1.5 -2", "LEGEND 1.5 -2").expect("legend without a title")
        ),
        ArchCommand::Legend(LegendInput {
            x: 1.5,
            y: -2.0,
            title: None,
        })
    );
    assert_eq!(
        architecture(
            parse_legend_argument("+2 3 Family Legend", "LEGEND +2 3 Family Legend")
                .expect("legend with a title")
        ),
        ArchCommand::Legend(LegendInput {
            x: 2.0,
            y: 3.0,
            title: Some("Family Legend".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_legend_argument("0 0  Materials   and   Types ", "LEGEND 0 0 Materials")
                .expect("whitespace-normalized title")
        ),
        ArchCommand::Legend(LegendInput {
            x: 0.0,
            y: 0.0,
            title: Some("Materials and Types".into()),
        })
    );
}

#[test]
fn the_legend_parser_refuses_missing_or_non_numeric_coordinates() {
    for argument in ["", "1", "nope 2", "1 nope", "1e3 2", "1 2e3 title"] {
        let text = format!("LEGEND {argument}");
        let reason = refusal(parse_legend_argument(argument, &text), argument);
        assert!(reason.starts_with("legend.payload"), "{argument}: {reason}");
    }
}

#[test]
fn the_session_round11_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A valid line reaches the host: the blank session's semantic refusal is
    // returned, never the local payload refusal.
    for (result, marker) in [
        (
            session.opening_profile_slab_argument(
                "FLOOR 1 2 3 4 CIRCLE",
                "OPENINGPROFILESLAB FLOOR 1 2 3 4 CIRCLE",
            ),
            "openingslabprofile.payload",
        ),
        (
            session.schedule_argument("0 0", "SCHEDULE 0 0"),
            "schedule.payload",
        ),
        (
            session.legend_argument("0 0 Legend", "LEGEND 0 0 Legend"),
            "legend.payload",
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
        .opening_profile_slab_argument("FLOOR 1 2 3 4", "OPENINGPROFILESLAB FLOOR 1 2 3 4")
        .expect_err("wrong arity is refused");
    assert!(error.starts_with("openingslabprofile.payload"), "{error}");
    let error = session
        .schedule_argument("1", "SCHEDULE 1")
        .expect_err("one coordinate is refused");
    assert!(error.starts_with("schedule.payload"), "{error}");
    let error = session
        .legend_argument("1", "LEGEND 1")
        .expect_err("one coordinate is refused");
    assert!(error.starts_with("legend.payload"), "{error}");
}
