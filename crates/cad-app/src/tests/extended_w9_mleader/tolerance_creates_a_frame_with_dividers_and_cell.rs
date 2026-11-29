#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn tolerance_creates_a_frame_with_dividers_and_cell_texts() {
    let (mut app, mut session) = app_with(Vec::new());
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::Tolerance,
        tolerance_payload(p3(1.0, 2.0, 0.0), "0.05|A"),
    )
    .expect("TOLERANCE is admitted");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 4, "border + divider + two TEXT rows");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tolerance.representation"));
    let entities = model_entities(&app);
    let border = entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Polyline {
                points,
                closed,
                bulges,
                ..
            } => Some((points.clone(), *closed, bulges.clone())),
            _ => None,
        })
        .expect("a border polyline");
    assert!(border.1, "the border is a closed polyline");
    assert_eq!(border.0.len(), 4);
    assert!(border.2.iter().all(|bulge| *bulge == 0.0));
    assert!(approx(border.0[0].x, 1.0));
    assert!(approx(border.0[0].y, 2.0));
    let divider = entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .expect("one internal divider line");
    assert!(approx(divider.0.y, 2.0));
    assert!(approx(divider.1.y, divider.0.y + 2.5 * 1.6));
    let mut texts: Vec<&str> = entities
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    texts.sort_unstable();
    assert_eq!(texts, vec!["0.05", "A"]);
}
#[test]
pub(crate) fn tolerance_refuses_empty_or_invalid_frame_text() {
    let (mut app, mut session) = app_with(Vec::new());
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::Tolerance,
        tolerance_payload(p3(0.0, 0.0, 0.0), "   "),
    )
    .expect_err("empty frame text is refused");
    assert!(error.to_string().contains("tolerance.text"), "{error}");

    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::Tolerance,
        tolerance_payload(p3(0.0, 0.0, 0.0), "A||B"),
    )
    .expect_err("an empty compartment is refused");
    assert!(
        error.to_string().contains("tolerance.cell_empty"),
        "{error}"
    );
    assert_eq!(undo_depth(&app), 0);
}
