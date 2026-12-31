#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn every_argument_selector_is_admitted() {
    for selector in [
        DIMSPACE_SELECTOR,
        DIMSTYLE_SELECTOR,
        DIMTEDIT_SELECTOR,
        QDIM_SELECTOR,
        DIMEDIT_SELECTOR,
        DIMOVERRIDE_SELECTOR,
        DIMJOGLINE_SELECTOR,
    ] {
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be an argument selector"
        );
    }
}
#[test]
pub(crate) fn dash_dimstyle_is_the_same_command_path() {
    assert_eq!(normalize_command("DIMSTYLE"), Some(CommandId::DimStyle));
    assert_eq!(normalize_command("-DIMSTYLE"), Some(CommandId::DimStyle));
    assert_eq!(command_name(CommandId::DimStyle), Some("DIMSTYLE"));
    assert!(admissible_names().contains(&"-DIMSTYLE"));
}
#[test]
pub(crate) fn dimension_batch_selectors_normalize() {
    for (name, id) in [
        ("DIMSTYLE", CommandId::DimStyle),
        ("DIMTEDIT", CommandId::DimTextEdit),
        ("DIMEDIT", CommandId::DimEdit),
        ("DIMOVERRIDE", CommandId::DimOverride),
        ("DIMREGEN", CommandId::DimRegen),
        ("DIMDISASSOCIATE", CommandId::DimDisassociate),
        ("QDIM", CommandId::QDim),
        ("DIMJOGLINE", CommandId::DimJogLine),
        ("DIMBREAK", CommandId::DimBreak),
    ] {
        assert_eq!(normalize_command(name), Some(id), "{name}");
        assert_eq!(canonical_command_name(name), Some(name), "{name}");
    }
}
#[test]
pub(crate) fn the_writing_dimension_edits_require_work_mode() {
    for id in [
        CommandId::DimTextEdit,
        CommandId::DimEdit,
        CommandId::DimOverride,
        // R59: real writes (rebuild / clear the association record).
        CommandId::DimRegen,
        CommandId::DimDisassociate,
        // R60: real writes (jog line and dimension break records).
        CommandId::DimJogLine,
        CommandId::DimBreak,
        CommandId::QDim,
    ] {
        assert!(id.requires_work_mode(), "{id:?} writes the drawing");
    }
    for id in [CommandId::DimStyle] {
        assert!(!id.requires_work_mode(), "{id:?} cannot write");
    }
}
#[test]
pub(crate) fn dimstyle_grammar_covers_the_reports_and_every_write_form() {
    assert_eq!(parse_dimstyle_argument("LIST"), Some(DimStyleCommand::List));
    assert_eq!(
        parse_dimstyle_argument(" current "),
        Some(DimStyleCommand::Current)
    );
    assert_eq!(
        parse_dimstyle_argument("SET Standard"),
        Some(DimStyleCommand::Set("Standard".into()))
    );
    assert_eq!(
        parse_dimstyle_argument("set My Style"),
        Some(DimStyleCommand::Set("My Style".into()))
    );
    assert_eq!(
        parse_dimstyle_argument("NEW Detail"),
        Some(DimStyleCommand::New {
            name: "Detail".into(),
            from: None,
        })
    );
    assert_eq!(
        parse_dimstyle_argument("new Detail Fancy"),
        Some(DimStyleCommand::New {
            name: "Detail".into(),
            from: Some("Fancy".into()),
        })
    );
    assert_eq!(
        parse_dimstyle_argument("RENAME Fancy Detail"),
        Some(DimStyleCommand::Rename {
            old: "Fancy".into(),
            new: "Detail".into(),
        })
    );
    assert_eq!(
        parse_dimstyle_argument("DELETE Detail"),
        Some(DimStyleCommand::Delete("Detail".into()))
    );
    assert_eq!(
        parse_dimstyle_argument("MODIFY Fancy DIMTXT 4 DIMDEC 3"),
        Some(DimStyleCommand::Modify {
            name: "Fancy".into(),
            assignments: vec![("DIMTXT".into(), "4".into()), ("DIMDEC".into(), "3".into()),],
        })
    );
    for bad in [
        "",
        "LIST extra",
        "SET",
        "SET   ",
        "SHOW",
        "NEW",
        "NEW a b c",
        "RENAME a",
        "DELETE",
        "MODIFY Fancy DIMTXT",
        "MODIFY Fancy DIMTXT 4 DIMDEC",
    ] {
        assert_eq!(parse_dimstyle_argument(bad), None, "{bad:?}");
    }
}
#[test]
pub(crate) fn dimtedit_grammar_is_move_justify_home_or_angle() {
    assert_eq!(
        parse_dimtedit_argument("MOVE 1 2"),
        Some(DimTextEditCommand::Move { x: 1.0, y: 2.0 })
    );
    assert_eq!(
        parse_dimtedit_argument("move -1.5 2.5"),
        Some(DimTextEditCommand::Move { x: -1.5, y: 2.5 })
    );
    for (text, expected) in [
        ("LEFT", DimTextEditCommand::Left),
        ("right", DimTextEditCommand::Right),
        ("Center", DimTextEditCommand::Center),
        ("HOME", DimTextEditCommand::Home),
    ] {
        assert_eq!(parse_dimtedit_argument(text), Some(expected), "{text:?}");
    }
    assert_eq!(
        parse_dimtedit_argument("ANGLE 30"),
        Some(DimTextEditCommand::Angle { degrees: 30.0 })
    );
    assert_eq!(
        parse_dimtedit_argument("ANGLE -45.5"),
        Some(DimTextEditCommand::Angle { degrees: -45.5 })
    );
    // OBLIQUE is admitted so the command can refuse the missing glyph-oblique
    // field by name instead of the option reading as malformed.
    assert_eq!(
        parse_dimtedit_argument("oblique 15"),
        Some(DimTextEditCommand::Oblique { degrees: 15.0 })
    );
    // Rotate is DIMEDIT's option; DIMTEDIT has Angle instead.
    for bad in [
        "",
        "MOVE 1",
        "MOVE 1 2 3",
        "ANGLE x",
        "ROTATE 30",
        "RESET",
        "LEFT 1",
        "HOME 1",
        "OBLIQUE",
        "OBLIQUE x",
    ] {
        assert_eq!(parse_dimtedit_argument(bad), None, "{bad:?}");
    }
}
#[test]
pub(crate) fn qdim_grammar_covers_every_documented_mode_and_option() {
    assert_eq!(
        parse_qdim_argument("CONSECUTIVE"),
        None,
        "unknown mode is refused"
    );
    for (text, mode) in [
        ("CONTINUOUS", QDimMode::Continuous),
        ("C", QDimMode::Continuous),
        ("STAGGERED", QDimMode::Staggered),
        ("BASELINE", QDimMode::Baseline),
        ("ORDINATE", QDimMode::Ordinate),
        ("RADIUS", QDimMode::Radius),
        ("DIAMETER", QDimMode::Diameter),
    ] {
        let request = parse_qdim_argument(text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(request.mode, mode, "{text}");
        assert_eq!(request.snap, QDimSnap::Endpoints);
    }
    let request = parse_qdim_argument("BASELINE DATUM 1 2 EDIT 0 2 SETTINGS INTERSECTIONS")
        .expect("baseline options");
    assert_eq!(request.mode, QDimMode::Baseline);
    assert_eq!(
        request.datum,
        Some(Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.0
        })
    );
    assert_eq!(request.remove, vec![0, 2]);
    assert_eq!(request.snap, QDimSnap::Intersections);
    let request = parse_qdim_argument("STAGGERED INCREMENT 2.5").expect("staggered");
    assert_eq!(request.increment, Some(2.5));
    for bad in [
        "",
        "BASELINE DATUM 1",
        "BASELINE SETTINGS MIDPOINTS",
        "STAGGERED INCREMENT 0",
        "CONTINUOUS EDIT",
        "CONTINUOUS EDIT x",
        "CONTINUOUS EXTRA",
    ] {
        assert_eq!(parse_qdim_argument(bad), None, "{bad:?}");
    }
}
#[test]
pub(crate) fn dimedit_grammar_is_text_reset_home_rotate_or_oblique() {
    assert_eq!(
        parse_dimedit_argument("TEXT <> mm"),
        Some(DimEditCommand::Text("<> mm".into()))
    );
    assert_eq!(
        parse_dimedit_argument("text done"),
        Some(DimEditCommand::Text("done".into()))
    );
    assert_eq!(parse_dimedit_argument("RESET"), Some(DimEditCommand::Reset));
    assert_eq!(parse_dimedit_argument("HOME"), Some(DimEditCommand::Home));
    assert_eq!(
        parse_dimedit_argument("ROTATE 30"),
        Some(DimEditCommand::Rotate { degrees: 30.0 })
    );
    assert_eq!(
        parse_dimedit_argument("rotate -12.5"),
        Some(DimEditCommand::Rotate { degrees: -12.5 })
    );
    assert_eq!(
        parse_dimedit_argument("OBLIQUE 15"),
        Some(DimEditCommand::Oblique { degrees: 15.0 })
    );
    for bad in [
        "",
        "TEXT",
        "TEXT   ",
        "RESET now",
        "HOME 1",
        "ROTATE",
        "ROTATE x",
        "ROTATE 1 2",
        "OBLIQUE",
        "OBLIQUE x",
    ] {
        assert_eq!(parse_dimedit_argument(bad), None, "{bad:?}");
    }
}
#[test]
pub(crate) fn dimoverride_grammar_is_variable_plus_verbatim_value() {
    let parsed = parse_dimoverride_argument("DIMTXT 5").expect("DIMTXT");
    assert_eq!(parsed.variable, "DIMTXT");
    assert_eq!(parsed.value, "5");
    let parsed = parse_dimoverride_argument("DIMPOST <> mm").expect("DIMPOST");
    assert_eq!(parsed.variable, "DIMPOST");
    assert_eq!(parsed.value, "<> mm");
    // R60: the grammar stays variable + verbatim value, so the text-format
    // variables (and negative/boolean values) pass the parser and the command
    // layer owns their domains and refusals.
    for (argument, variable, value) in [
        ("DIMLUNIT 4", "DIMLUNIT", "4"),
        ("DIMZIN 3", "DIMZIN", "3"),
        ("DIMTOLJ 0", "DIMTOLJ", "0"),
        ("DIMFRAC 2", "DIMFRAC", "2"),
        ("DIMADEC -1", "DIMADEC", "-1"),
        ("DIMTOL ON", "DIMTOL", "ON"),
        ("DIMAPOST <> mm", "DIMAPOST", "<> mm"),
        ("dimaunit 1", "dimaunit", "1"),
    ] {
        let parsed = parse_dimoverride_argument(argument).expect(argument);
        assert_eq!(parsed.variable, variable, "{argument}");
        assert_eq!(parsed.value, value, "{argument}");
    }
    for bad in ["", "DIMTXT", "DIMTXT   "] {
        assert_eq!(parse_dimoverride_argument(bad), None, "{bad:?}");
    }
}
#[test]
pub(crate) fn dimjogline_grammar_is_add_point_or_remove() {
    assert_eq!(
        parse_dimjogline_argument("ADD 1 2"),
        Some(DimJogLineCommand::Add { x: 1.0, y: 2.0 })
    );
    assert_eq!(
        parse_dimjogline_argument("remove"),
        Some(DimJogLineCommand::Remove)
    );
    for bad in ["", "ADD 1", "ADD 1 2 3", "REMOVE 1", "TOGGLE"] {
        assert_eq!(parse_dimjogline_argument(bad), None, "{bad:?}");
    }
}
#[test]
pub(crate) fn dimspace_grammar_is_one_positive_spacing() {
    for (argument, expected) in [("5", 5.0), ("2.5", 2.5), ("0.5", 0.5), ("10", 10.0)] {
        assert_eq!(
            parse_dimspace_argument(argument),
            Some(expected),
            "{argument}"
        );
    }
    for bad in [
        "", "-5", "+5", "1e3", "5.", ".5", "5 6", "5mm", "NaN", "inf",
    ] {
        assert_eq!(parse_dimspace_argument(bad), None, "{bad:?}");
    }
    for zero in ["0", "0.0"] {
        assert_eq!(parse_dimspace_argument(zero), Some(0.0), "{zero:?}");
    }
    let reason = invalid_dimspace_argument_reason("DIMSPACE x");
    assert!(reason.contains("non-negative finite spacing"), "{reason}");
    assert!(reason.contains("Auto"), "{reason}");
}
pub(crate) fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn dimension_entity(id: u128, first: Point3, second: Point3, line: Point3) -> DbEntity {
    let mut style = cad_db::DimStyle::standard_metric(DimStyleId(0));
    style.dim_line_increment = 4.0;
    let geometry = DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.0 },
            points: DimensionPoints::Linear {
                first,
                second,
                dimension_line: line,
            },
            text_middle: point(0.0, 0.0),
            text_rotation: 0.0,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        },
        "Standard".to_string(),
        style.resolved("Standard".to_string(), StyleId(0), None),
        None,
    )
    .expect("the fixture dimension synthesizes");
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Dimension(Box::new(geometry)),
        draw_order: id as i64,
    }
}
/// A session whose drawing has a linear base (line 10 below its measurement)
/// plus one linear target.
pub(crate) fn dimension_session() -> CadSession {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_dim_style(cad_db::DimStyle::standard_metric(DimStyleId(0)))
        .unwrap();
    builder
        .insert_entity(dimension_entity(
            701,
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(5.0, -10.0),
        ))
        .unwrap();
    builder
        .insert_entity(dimension_entity(
            702,
            point(20.0, 5.0),
            point(30.0, 5.0),
            point(25.0, -3.0),
        ))
        .unwrap();
    let drawing = builder.finish().unwrap();
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    session
}

// ---------------------------------------------------------------------------
// DIMARC / DIMJOGGED typed forms (Round 56).
// ---------------------------------------------------------------------------
use crate::session::dim_arc_jog::{
    invalid_dimarc_argument_reason, invalid_dimjogged_argument_reason, parse_dimarc_argument,
    parse_dimjogged_argument, DIMARC_SELECTOR, DIMJOGGED_SELECTOR,
};
use cad_app::{DimArcCommand, DimJoggedCommand};

#[test]
pub(crate) fn dimarc_and_dimjogged_typed_forms_parse_and_are_admitted() {
    assert!(ARGUMENT_SELECTORS.contains(&DIMARC_SELECTOR));
    assert!(ARGUMENT_SELECTORS.contains(&DIMJOGGED_SELECTOR));
    assert_eq!(
        normalize_command("DIMARC"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::DimArc))
    );
    assert_eq!(
        normalize_command("DIMJOGGED"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::DimJogged))
    );

    let p = |x: f64, y: f64| cad_domain::Point3 { x, y, z: 0.0 };
    assert_eq!(
        parse_dimarc_argument("0 0 5 0 90"),
        Some(DimArcCommand {
            center: p(0.0, 0.0),
            radius: 5.0,
            start_angle: 0.0_f64.to_radians(),
            end_angle: 90.0_f64.to_radians(),
        })
    );
    assert_eq!(
        parse_dimarc_argument("10.5 -2 3.25 -45 45"),
        Some(DimArcCommand {
            center: p(10.5, -2.0),
            radius: 3.25,
            start_angle: (-45.0_f64).to_radians(),
            end_angle: 45.0_f64.to_radians(),
        })
    );
    for bad in [
        "0 0 5 0",
        "0 0 5 0 90 1",
        "0 0 five 0 90",
        "0 0 5 0 90x",
        "",
    ] {
        assert_eq!(parse_dimarc_argument(bad), None, "{bad:?}");
    }
    assert!(invalid_dimarc_argument_reason("DIMARC 0 0 5 0").contains("DIMARC <cx> <cy>"));

    assert_eq!(
        parse_dimjogged_argument("12 0 8 0"),
        Some(DimJoggedCommand {
            definition: None,
            chord: None,
            override_center: p(12.0, 0.0),
            jog_point: p(8.0, 0.0),
            jog_angle: 45.0_f64.to_radians(),
        })
    );
    assert_eq!(
        parse_dimjogged_argument("12 0 8 0 30"),
        Some(DimJoggedCommand {
            definition: None,
            chord: None,
            override_center: p(12.0, 0.0),
            jog_point: p(8.0, 0.0),
            jog_angle: 30.0_f64.to_radians(),
        })
    );
    assert_eq!(
        parse_dimjogged_argument("0 0 0 10 10 5 20 0 45"),
        Some(DimJoggedCommand {
            definition: Some(p(0.0, 0.0)),
            chord: Some(p(0.0, 10.0)),
            override_center: p(20.0, 0.0),
            jog_point: p(10.0, 5.0),
            jog_angle: 45.0_f64.to_radians(),
        })
    );
    assert_eq!(
        parse_dimjogged_argument("0 0 0 10 10 5 20 0"),
        Some(DimJoggedCommand {
            definition: Some(p(0.0, 0.0)),
            chord: Some(p(0.0, 10.0)),
            override_center: p(20.0, 0.0),
            jog_point: p(10.0, 5.0),
            jog_angle: 45.0_f64.to_radians(),
        })
    );
    for bad in [
        "12 0 8",
        "12 0 8 0 30 1",
        "0 0 0 10 10 5 20",
        "0 0 0 10 10 5 20 0 45 1",
        "0 0 0 10 10 5 20 nan",
        "",
    ] {
        assert_eq!(parse_dimjogged_argument(bad), None, "{bad:?}");
    }
    assert!(invalid_dimjogged_argument_reason("DIMJOGGED 12 0 8").contains("DIMJOGGED"));
}

#[test]
pub(crate) fn dimarc_and_dimjogged_are_work_only_extended_commands() {
    assert!(CommandId::Extended(cad_app::ExtendedCommandId::DimArc).requires_work_mode());
    assert!(CommandId::Extended(cad_app::ExtendedCommandId::DimJogged).requires_work_mode());
}
