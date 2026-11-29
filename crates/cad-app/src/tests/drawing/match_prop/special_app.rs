#![allow(unused_imports, unused_macros)]
use super::*;

/// One source/destination pair per Special group plus a LINE that is a
/// wrong-class destination.
pub(crate) fn special_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, name) in [(StyleId(1), "NOTE"), (StyleId(2), "TITLE")] {
        b.insert_style(Style {
            id,
            name: name.into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    }
    b.insert_entity(ent(
        100,
        text_geometry("SRC", StyleId(1), 2.0, Some("arial.ttf")),
        0,
    ))
    .unwrap();
    b.insert_entity(ent(101, text_geometry("DST", StyleId(2), 8.0, None), 1))
        .unwrap();
    b.insert_entity(ent(
        102,
        dimension_geometry("Standard", 2.5, Some("SRC-OVERRIDE"), -5.0),
        2,
    ))
    .unwrap();
    b.insert_entity(ent(
        103,
        dimension_geometry("Fancy", 5.0, Some("DST-OVERRIDE"), -15.0),
        3,
    ))
    .unwrap();
    b.insert_entity(ent(
        104,
        hatch_geometry(HatchStyle::Outer, pattern_fill(), 0.0),
        4,
    ))
    .unwrap();
    b.insert_entity(ent(
        105,
        hatch_geometry(HatchStyle::Normal, HatchFill::Solid, 7.0),
        5,
    ))
    .unwrap();
    b.insert_entity(ent(
        106,
        SemanticGeometry::Line {
            start: point(0.0, 20.0),
            end: point(10.0, 20.0),
        },
        6,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([13u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
pub(crate) fn stored_geometry(app: &Application, entity: u128) -> SemanticGeometry {
    stored_drawing(app)
        .entity(EntityId(entity))
        .expect("the entity")
        .geometry
        .clone()
}
#[test]
pub(crate) fn text_special_group_copies_style_but_not_height() {
    let (mut app, mut session) = special_app();
    session.selection.replace([ref_of(100), ref_of(101)]);
    run_match(&mut app, &mut session).expect("text style paint");

    let SemanticGeometry::Text {
        text,
        style,
        height,
        font,
        ..
    } = stored_geometry(&app, 101)
    else {
        panic!("expected TEXT");
    };
    assert_eq!(style, StyleId(1), "the text style reference is copied");
    assert_eq!(font.as_deref(), Some("arial.ttf"), "the style font follows");
    assert_eq!(height, 8.0, "text height is explicitly not copied");
    assert_eq!(text, "DST", "the text content is not touched");
}
#[test]
pub(crate) fn dimension_special_group_copies_style_but_not_overrides() {
    let (mut app, mut session) = special_app();
    session.selection.replace([ref_of(102), ref_of(103)]);
    run_match(&mut app, &mut session).expect("dimension style paint");

    let SemanticGeometry::Dimension(dimension) = stored_geometry(&app, 103) else {
        panic!("expected DIMENSION");
    };
    assert_eq!(dimension.style_name(), "Standard");
    assert!(approx(dimension.style().text_height, 2.5));
    assert_eq!(
        dimension.text_override(),
        Some("DST-OVERRIDE"),
        "the destination's own override is not replaced by the source's"
    );
    let DimensionPoints::Linear {
        first,
        second,
        dimension_line,
    } = &dimension.definition().points
    else {
        panic!("expected linear points");
    };
    assert_eq!(
        (*first, *second, *dimension_line),
        (point(0.0, 0.0), point(10.0, 0.0), point(5.0, -15.0)),
        "the destination's own definition is kept"
    );
}
#[test]
pub(crate) fn hatch_special_group_copies_pattern_but_not_origin() {
    let (mut app, mut session) = special_app();
    session.selection.replace([ref_of(104), ref_of(105)]);
    run_match(&mut app, &mut session).expect("hatch property paint");

    let SemanticGeometry::Hatch(hatch) = stored_geometry(&app, 105) else {
        panic!("expected HATCH");
    };
    assert_eq!(hatch.style(), HatchStyle::Outer);
    assert_eq!(hatch.fill(), &pattern_fill());
    assert!(approx(hatch.plane().elevation, 7.0), "origin is not copied");
}
#[test]
pub(crate) fn a_wrong_class_destination_skips_the_special_group_and_reports_it() {
    let (mut app, mut session) = special_app();
    session.selection.replace([ref_of(100), ref_of(106)]);
    let before = revision(&app);
    let outcome = run_match(&mut app, &mut session).expect("the line skips the text group");

    assert!(outcome.changes.is_none(), "no transaction");
    assert_eq!(outcome.diagnostics[0].code, "matchprop.unchanged");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("text style skipped on 1 non-text destination"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(revision(&app), before);
}
