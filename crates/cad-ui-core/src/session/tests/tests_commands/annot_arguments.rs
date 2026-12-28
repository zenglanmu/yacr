//! Typed-argument and vocabulary contracts for the 2026-11-07 annotation/group
//! batch (`GROUP`/`-GROUP`, `UNGROUP`, `GROUPEDIT`, `QLEADER`, `LEADER`,
//! `TEXTFIT`, `HATCHSETORIGIN`, `CENTERMARK`/`CENTERLINE`, and the argument-free
//! `HATCHSETBOUNDARY` / `XDLIST`).

use super::super::super::*;
use cad_app::{
    CenterArm, CenterLineCommand, CenterMarkCommand, GroupCommand, GroupEditCommand, LeaderCommand,
    MLeaderContentSpec, SlotCenterMode, TextFitCommand,
};

use crate::session::annot_arguments::{
    CENTERLINE_SELECTOR, CENTERMARK_SELECTOR, GROUPEDIT_SELECTOR, GROUP_SELECTOR,
    HATCHSETORIGIN_SELECTOR, LEADER_SELECTOR, QLEADER_SELECTOR, TEXTFIT_SELECTOR, UNGROUP_SELECTOR,
};
use crate::session::commands::ARGUMENT_SELECTORS;
use crate::session::{
    parse_centerline_argument, parse_centermark_argument, parse_group_argument,
    parse_groupedit_argument, parse_hatchsetorigin_argument, parse_leader_argument,
    parse_qleader_argument, parse_textfit_argument, parse_ungroup_argument,
};

#[test]
fn every_annot_argument_selector_is_admitted() {
    for selector in [
        GROUP_SELECTOR,
        UNGROUP_SELECTOR,
        GROUPEDIT_SELECTOR,
        QLEADER_SELECTOR,
        LEADER_SELECTOR,
        TEXTFIT_SELECTOR,
        HATCHSETORIGIN_SELECTOR,
        CENTERMARK_SELECTOR,
        CENTERLINE_SELECTOR,
    ] {
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be an argument selector"
        );
    }
}

#[test]
fn dash_group_is_the_same_command_path() {
    assert_eq!(normalize_command("GROUP"), Some(CommandId::Group));
    assert_eq!(normalize_command("-GROUP"), Some(CommandId::Group));
    assert_eq!(command_name(CommandId::Group), Some("GROUP"));
    assert!(admissible_names().contains(&"-GROUP"));
}

#[test]
fn annotation_batch_selectors_normalize() {
    for (name, id) in [
        ("GROUP", CommandId::Group),
        ("UNGROUP", CommandId::Ungroup),
        ("GROUPEDIT", CommandId::GroupEdit),
        ("QLEADER", CommandId::QLeader),
        ("LEADER", CommandId::Leader),
        ("TEXTFIT", CommandId::TextFit),
        ("HATCHSETBOUNDARY", CommandId::HatchSetBoundary),
        ("HATCHSETORIGIN", CommandId::HatchSetOrigin),
        ("XDLIST", CommandId::XdList),
    ] {
        assert_eq!(normalize_command(name), Some(id), "{name}");
        assert_eq!(canonical_command_name(name), Some(name), "{name}");
    }
}

#[test]
fn only_the_writing_commands_require_work_mode() {
    for id in [
        CommandId::QLeader,
        CommandId::Leader,
        CommandId::TextFit,
        CommandId::HatchSetBoundary,
        CommandId::HatchSetOrigin,
        // The group commands write `tables/groups.json` (one revision / one
        // undo step), so they are Work-only now.
        CommandId::Group,
        CommandId::Ungroup,
        CommandId::GroupEdit,
    ] {
        assert!(id.requires_work_mode(), "{id:?} writes/declares a write");
    }
    assert!(
        !CommandId::XdList.requires_work_mode(),
        "XdList cannot write the drawing"
    );
}

#[test]
fn group_grammar_is_create_list_or_delete() {
    assert_eq!(parse_group_argument("LIST"), Some(GroupCommand::List));
    assert_eq!(
        parse_group_argument(" create walls "),
        Some(GroupCommand::Create("walls".into()))
    );
    assert_eq!(
        parse_group_argument("DELETE Walls"),
        Some(GroupCommand::Delete("Walls".into()))
    );
    assert_eq!(
        parse_group_argument("CREATE \"My Group\""),
        Some(GroupCommand::Create("My Group".into()))
    );
    for bad in ["", "LIST extra", "CREATE", "CREATE two words", "DELETE"] {
        assert_eq!(parse_group_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn ungroup_grammar_is_one_name() {
    assert_eq!(parse_ungroup_argument("walls"), Some("walls".into()));
    assert_eq!(
        parse_ungroup_argument("\"My Group\""),
        Some("My Group".into())
    );
    for bad in ["", "two words", "  ", "\"unterminated"] {
        assert_eq!(parse_ungroup_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn groupedit_grammar_is_name_verb_arg() {
    assert_eq!(
        parse_groupedit_argument("walls ADD 12,13"),
        Some(GroupEditCommand::Add {
            name: "walls".into(),
            entities: vec![12, 13]
        })
    );
    assert_eq!(
        parse_groupedit_argument("walls ADD"),
        Some(GroupEditCommand::Add {
            name: "walls".into(),
            entities: Vec::new()
        })
    );
    assert_eq!(
        parse_groupedit_argument("walls REMOVE 12 13"),
        Some(GroupEditCommand::Remove {
            name: "walls".into(),
            entities: vec![12, 13]
        })
    );
    assert_eq!(
        parse_groupedit_argument("\"My Group\" ADD 12,13"),
        Some(GroupEditCommand::Add {
            name: "My Group".into(),
            entities: vec![12, 13]
        })
    );
    assert_eq!(
        parse_groupedit_argument("\"My Group\" RENAME \"Other Group\""),
        Some(GroupEditCommand::Rename {
            name: "My Group".into(),
            new_name: "Other Group".into()
        })
    );
    assert_eq!(
        parse_groupedit_argument("walls RENAME WALLS"),
        Some(GroupEditCommand::Rename {
            name: "walls".into(),
            new_name: "WALLS".into()
        })
    );
    for bad in [
        "",
        "walls",
        "walls ADD x",
        "walls RENAME",
        "walls RENAME two words",
        "walls NOPE 12",
    ] {
        assert_eq!(parse_groupedit_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn leader_grammar_is_two_pairs_and_bounded_text() {
    let parsed = parse_qleader_argument("1,2 3,4 Hello world").expect("QLEADER");
    assert_eq!(
        parsed,
        LeaderCommand {
            arrow: cad_domain::Point3 {
                x: 1.0,
                y: 2.0,
                z: 0.0
            },
            landing: cad_domain::Point3 {
                x: 3.0,
                y: 4.0,
                z: 0.0
            },
            text: "Hello world".into(),
            content: None,
            arrowhead: None,
            max_points: None,
        }
    );
    assert_eq!(
        parse_leader_argument("1,2 3,4 Note").map(|leader| leader.text),
        Some("Note".into())
    );
    // An empty text is the content-less leader, not a grammar error.
    for empty in ["1,2 3,4", "1,2 3,4   "] {
        let parsed = parse_qleader_argument(empty).expect("content-less leader");
        assert!(parsed.text.is_empty(), "{empty:?}");
    }
    for bad in [
        "",
        "1,2",
        "1 2 3,4 text",
        "1,2,3 3,4 text",
        "CONTENT 1,2 3,4",
        "CONTENT BLOCK 1,2 3,4",
        "CONTENT BLOCK WALLS WALLS 1,2 3,4",
        "CONTENT NOPE 1,2 3,4 text",
        "ARROW MAYBE 1,2 3,4 text",
        "MAXPOINTS x 1,2 3,4 text",
    ] {
        assert_eq!(parse_qleader_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn leader_grammar_takes_the_shared_content_and_the_qleader_options() {
    let parsed = parse_qleader_argument("CONTENT BLOCK WALLS 1,2 3,4").expect("block content");
    assert_eq!(
        parsed.content,
        Some(MLeaderContentSpec::Block("WALLS".into()))
    );
    assert!(parsed.text.is_empty(), "block content takes no text");

    let parsed = parse_qleader_argument("CONTENT TOLERANCE ARROW OFF MAXPOINTS 2 1,2 3,4 |a|b|c")
        .expect("tolerance + arrow off");
    assert_eq!(parsed.content, Some(MLeaderContentSpec::Tolerance));
    assert_eq!(parsed.arrowhead, Some(false));
    assert_eq!(parsed.max_points, Some(2));
    assert_eq!(parsed.text, "|a|b|c");

    let parsed = parse_qleader_argument("ARROW ON 1,2 3,4 Note").expect("arrow on");
    assert_eq!(parsed.arrowhead, Some(true));
    assert_eq!(parsed.max_points, None);

    // LEADER takes the content prefix but not QLEADER's own settings.
    let parsed = parse_leader_argument("CONTENT MTEXT 1,2 3,4 Note").expect("LEADER content");
    assert_eq!(parsed.content, Some(MLeaderContentSpec::MText));
    assert_eq!(parsed.arrowhead, None);
    assert_eq!(parsed.max_points, None);
    assert_eq!(parse_leader_argument("ARROW OFF 1,2 3,4 Note"), None);
    assert_eq!(parse_leader_argument("MAXPOINTS 2 1,2 3,4 Note"), None);
    // A repeated option is outside the grammar and never silently merged.
    assert_eq!(
        parse_qleader_argument("ARROW ON ARROW OFF 1,2 3,4 Note"),
        None
    );
}

#[test]
fn textfit_grammar_is_one_signed_decimal() {
    assert_eq!(
        parse_textfit_argument("12.5"),
        Some(TextFitCommand { target_width: 12.5 })
    );
    assert_eq!(
        parse_textfit_argument("-3"),
        Some(TextFitCommand { target_width: -3.0 })
    );
    for bad in ["", "12 5", "abc"] {
        assert_eq!(parse_textfit_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn hatchsetorigin_grammar_is_two_decimals() {
    let parsed = parse_hatchsetorigin_argument("1.5 -2").expect("origin");
    assert_eq!(parsed.x, 1.5);
    assert_eq!(parsed.y, -2.0);
    for bad in ["", "1", "1 2 3", "x 2"] {
        assert_eq!(parse_hatchsetorigin_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn centermark_grammar_is_an_absolute_arm_or_a_radius_factor() {
    assert_eq!(
        parse_centermark_argument("ARM 5"),
        Some(CenterMarkCommand {
            arm: Some(CenterArm::Absolute(5.0)),
            slot: None,
        })
    );
    assert_eq!(
        parse_centermark_argument("0.1x"),
        Some(CenterMarkCommand {
            arm: Some(CenterArm::Factor(0.1)),
            slot: None,
        })
    );
    assert_eq!(
        parse_centermark_argument("SLOT CENTER"),
        Some(CenterMarkCommand {
            arm: None,
            slot: Some(SlotCenterMode::Center),
        })
    );
    assert_eq!(
        parse_centermark_argument("slot ends"),
        Some(CenterMarkCommand {
            arm: None,
            slot: Some(SlotCenterMode::Ends),
        })
    );
    assert_eq!(
        parse_centermark_argument("SLOT CENTER ARM 5"),
        Some(CenterMarkCommand {
            arm: Some(CenterArm::Absolute(5.0)),
            slot: Some(SlotCenterMode::Center),
        })
    );
    assert_eq!(
        parse_centermark_argument("SLOT ENDS 2x"),
        Some(CenterMarkCommand {
            arm: Some(CenterArm::Factor(2.0)),
            slot: Some(SlotCenterMode::Ends),
        })
    );
    assert_eq!(
        parse_centermark_argument("SLOT CENTER 0.1x"),
        Some(CenterMarkCommand {
            arm: Some(CenterArm::Factor(0.1)),
            slot: Some(SlotCenterMode::Center),
        })
    );
    for bad in ["", "0", "-1", "0x", "ARM", "ARM 5 6", "auto"] {
        assert_eq!(parse_centermark_argument(bad), None, "{bad:?}");
    }
    for bad in [
        "SLOT",
        "SLOT FOO",
        "SLOT CENTER SLOT ENDS",
        "SLOT CENTER ARM",
        "SLOT CENTER 0",
        "SLOT ENDS 0x",
        "SLOT CENTER -1",
        "SLOT CENTER ARM 5 6",
        "SLOT CENTER FOO 5",
    ] {
        assert_eq!(parse_centermark_argument(bad), None, "{bad:?}");
    }
    assert!(
        crate::session::invalid_centermark_slot_argument_reason("CENTERMARK SLOT")
            .contains("centermark.argument")
    );
    assert_eq!(
        typed_command_argument("CENTERMARK 0.1x"),
        Some(("CENTERMARK", "0.1x"))
    );
    assert_eq!(
        typed_command_argument("CENTERMARK SLOT CENTER"),
        Some(("CENTERMARK", "SLOT CENTER"))
    );
    assert_eq!(
        typed_command_argument("CENTERMARK SLOT ENDS 2x"),
        Some(("CENTERMARK", "SLOT ENDS 2x"))
    );
    assert_eq!(
        typed_command_argument("CENTERMARK SLOT"),
        Some(("CENTERMARK", "SLOT"))
    );
    assert_eq!(typed_command_argument("CENTERMARK"), None);
}

#[test]
fn centerline_grammar_is_extension_and_gap() {
    assert_eq!(
        parse_centerline_argument("EXTENSION 2 GAP 0.5"),
        Some(CenterLineCommand {
            extension: 2.0,
            gap: 0.5,
        })
    );
    assert_eq!(
        parse_centerline_argument("GAP 1"),
        Some(CenterLineCommand {
            extension: 0.0,
            gap: 1.0,
        })
    );
    for bad in ["", "EXTENSION", "EXTENSION -1", "GAP 1 GAP 2", "OFFSET 1"] {
        assert_eq!(parse_centerline_argument(bad), None, "{bad:?}");
    }
    assert_eq!(
        typed_command_argument("CENTERLINE EXTENSION 2"),
        Some(("CENTERLINE", "EXTENSION 2"))
    );
    assert_eq!(typed_command_argument("CENTERLINE"), None);
}
