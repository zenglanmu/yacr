#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn select(session: &CadSession, ids: &[u128]) {
    let document = session.core.controller.borrow().document_id;
    let references = ids
        .iter()
        .map(|id| SelectionRef {
            document,
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    session
        .core
        .controller
        .borrow_mut()
        .set_selection(references)
        .expect("the selection");
}
pub(crate) fn dimension_line(session: &CadSession, id: u128) -> Point3 {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("the document");
    let entity = drawing.entity(EntityId(id)).expect("the dimension entity");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => match &dimension.definition().points {
            DimensionPoints::Linear { dimension_line, .. } => *dimension_line,
            other => panic!("expected Linear points, got {other:?}"),
        },
        other => panic!("expected a dimension, got {other:?}"),
    }
}
pub(crate) fn near_point(actual: Point3, expected: Point3) -> bool {
    (actual.x - expected.x).abs() < 1e-9
        && (actual.y - expected.y).abs() < 1e-9
        && (actual.z - expected.z).abs() < 1e-9
}
#[test]
pub(crate) fn typed_dimspace_dispatches_the_explicit_spacing_and_bare_stays_auto() {
    let session = dimension_session();
    select(&session, &[701, 702]);
    session
        .command("DIMSPACE 4")
        .expect("DIMSPACE 4 is admitted");
    assert!(
        near_point(dimension_line(&session, 702), point(5.0, -14.0)),
        "{:?}",
        dimension_line(&session, 702)
    );
    session
        .command("DIMSPACE")
        .expect("bare DIMSPACE stays Auto");
    assert!(
        near_point(dimension_line(&session, 702), point(5.0, -15.0)),
        "Auto uses 2 x the base style text height (2 x 2.5): {:?}",
        dimension_line(&session, 702)
    );
}
#[test]
pub(crate) fn typed_dimspace_zero_aligns_the_targets_on_the_base_line() {
    let session = dimension_session();
    select(&session, &[701, 702]);
    session
        .command("DIMSPACE 0")
        .expect("DIMSPACE 0 aligns, it is not a bad spacing");
    assert!(
        near_point(dimension_line(&session, 702), point(5.0, -10.0)),
        "zero spacing aligns on the base dimension line: {:?}",
        dimension_line(&session, 702)
    );
}
#[test]
pub(crate) fn typed_dimspace_refuses_bad_spacing_by_name_and_changes_nothing() {
    let session = dimension_session();
    select(&session, &[701, 702]);
    for line in [
        "DIMSPACE x",
        "DIMSPACE 5 6",
        "DIMSPACE -2",
        "DIMSPACE +2",
        "DIMSPACE 1e3",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(
            error.contains("DIMSPACE needs one non-negative finite spacing"),
            "{line}: {error}"
        );
        assert!(error.contains("Auto"), "{line}: {error}");
    }
    assert!(
        session.snapshot(None, None, 0).command_log.is_empty(),
        "the refusal happens before the command is recorded"
    );
}
/// The stored group-53 text rotation of a dimension, in radians.
pub(crate) fn dimension_text_rotation(session: &CadSession, id: u128) -> f64 {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("the document");
    let entity = drawing.entity(EntityId(id)).expect("the dimension entity");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => dimension.definition().text_rotation,
        other => panic!("expected a dimension, got {other:?}"),
    }
}
#[test]
pub(crate) fn typed_dimtedit_oblique_reaches_the_named_refusal_and_writes_nothing() {
    let session = dimension_session();
    select(&session, &[701]);
    let error = session.command("DIMTEDIT OBLIQUE 15").unwrap_err();
    assert!(error.contains("dimtedit.oblique_unsupported"), "{error}");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("the document");
    let revision = drawing
        .entity(EntityId(701))
        .expect("the entity")
        .object
        .revision;
    assert_eq!(revision, Revision(0), "the refusal wrote nothing");
}
/// The stored `text_height` of one dimension-style row, from the authoritative
/// drawing (not from a session mirror).
pub(crate) fn dim_style_text_height(session: &CadSession, name: &str) -> Option<f64> {
    let drawing = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the document");
    drawing
        .dim_style_by_name(name)
        .map(|style| style.text_height)
}
/// Every stored dimension-style name, in table order.
pub(crate) fn dim_style_names(session: &CadSession) -> Vec<String> {
    let drawing = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the document");
    drawing
        .dim_styles()
        .map(|style| style.name.clone())
        .collect()
}
/// The authoritative drawing revision the dimension-style writes bump.
pub(crate) fn dim_style_revision(session: &CadSession) -> Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the document")
        .revision()
}
#[test]
pub(crate) fn dash_dimstyle_shares_every_option_with_the_canonical_selector() {
    // `-DIMSTYLE` is a pure alias row (`COMMAND_ALIASES`), so the typed line must
    // reach the *same* argument parser and the *same* command path for every
    // option — not just for the two read-only reports. Each assertion below is an
    // effect only the shared implementation can produce.
    let session = dimension_session();
    session
        .command("-DIMSTYLE LIST")
        .expect("-DIMSTYLE LIST keeps the read-only report");
    session
        .command("-DIMSTYLE CURRENT")
        .expect("-DIMSTYLE CURRENT keeps the read-only report");
    session
        .command("-DIMSTYLE SET Standard")
        .expect("-DIMSTYLE SET reports the current row");

    // NEW copies a row (the fixture's `Standard` is a metric row: 2.5 text).
    session
        .command("-DIMSTYLE NEW DashCopy Standard")
        .expect("-DIMSTYLE NEW creates a row");
    assert_eq!(
        dim_style_text_height(&session, "DashCopy"),
        Some(2.5),
        "the new row is a copy of the named base"
    );

    // MODIFY writes one stored variable on the (unreferenced) new row.
    session
        .command("-DIMSTYLE MODIFY DashCopy DIMTXT 3.5")
        .expect("-DIMSTYLE MODIFY writes the field");
    assert_eq!(dim_style_text_height(&session, "DashCopy"), Some(3.5));

    session
        .command("-DIMSTYLE RENAME DashCopy DashRenamed")
        .expect("-DIMSTYLE RENAME moves the row");
    assert_eq!(
        dim_style_names(&session),
        vec!["Standard".to_string(), "DashRenamed".to_string()]
    );

    // `RENAME` keeps the session on the renamed row, so the same alias path
    // must refuse deleting the current style without bumping the revision.
    let revision_before = dim_style_revision(&session);
    let error = session.command("-DIMSTYLE DELETE DashRenamed").unwrap_err();
    assert!(error.contains("dimstyle.current_undeletable"), "{error}");
    assert_eq!(dim_style_revision(&session), revision_before);
    assert_eq!(
        dim_style_names(&session),
        vec!["Standard".to_string(), "DashRenamed".to_string()],
        "-DIMSTYLE DELETE keeps the current row"
    );

    // Once another row is current, the same alias delete removes the row.
    session
        .command("-DIMSTYLE SET Standard")
        .expect("-DIMSTYLE SET moves the current style");
    session
        .command("-DIMSTYLE DELETE DashRenamed")
        .expect("-DIMSTYLE DELETE removes an unreferenced row");
    assert_eq!(dim_style_names(&session), vec!["Standard".to_string()]);

    // Every line echoed the canonical selector: the alias never became a second
    // identity in the command log or in the table writes above.
    let recorded: Vec<String> = session
        .snapshot(None, None, 0)
        .command_log
        .iter()
        .filter_map(|entry| entry.command.clone())
        .collect();
    assert_eq!(recorded, vec!["DIMSTYLE".to_string(); 9], "{recorded:?}");
}
#[test]
pub(crate) fn typed_dimedit_rotates_and_homes_the_text_of_the_selection() {
    let session = dimension_session();
    select(&session, &[701]);
    session
        .command("DIMEDIT ROTATE 30")
        .expect("DIMEDIT ROTATE is admitted");
    let expected = 30f64.to_radians();
    assert!(
        (dimension_text_rotation(&session, 701) - expected).abs() < 1e-9,
        "{:?}",
        dimension_text_rotation(&session, 701)
    );
    session
        .command("DIMEDIT HOME")
        .expect("DIMEDIT HOME is admitted");
    assert_eq!(dimension_text_rotation(&session, 701), expected);
    let error = session.command("DIMEDIT OBLIQUE 15").unwrap_err();
    assert!(error.contains("dimedit.oblique_unsupported"), "{error}");
}
