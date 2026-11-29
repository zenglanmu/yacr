#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn txt2mtxt_skips_a_height_override_for_unbalanced_braces_and_names_it() {
    // `B{` cannot be wrapped in a `{...}` group without re-framing the markup
    // that follows, so the raw string is kept and the skip is reported.
    let a = with_height(
        text_entity(1, "A", p3(0.0, 9.0, 0.0), 0.0, 0, "AcDbText"),
        2.0,
    );
    let b = with_height(
        text_entity(2, "B{", p3(0.0, 2.0, 0.0), 0.0, 1, "AcDbText"),
        4.0,
    );
    let (mut app, mut session) = app_with(vec![a, b]);
    select(&mut session, &[1, 2]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect("combine");

    let SemanticGeometry::Text { text, .. } = combined_geometry(&app, &outcome) else {
        panic!("expected Text");
    };
    assert_eq!(text, "A\\PB{", "the raw string is never rewritten");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "txt2mtxt.height_override_skipped"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn txt2mtxt_keeps_the_first_stored_wrap_width_when_the_first_source_has_none() {
    // A plain TEXT source has no boundary; the later MTEXT's declared width must
    // not be dropped, and no width is invented when none exists.
    let a = text_entity(1, "A", p3(0.0, 9.0, 0.0), 0.0, 0, "AcDbText");
    let b = with_wrap(
        text_entity(2, "B", p3(0.0, 2.0, 0.0), 0.0, 1, "AcDbMText"),
        Some(9.5),
    );
    let (mut app, mut session) = app_with(vec![a, b]);
    select(&mut session, &[1, 2]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        txt2mtext_payload(crate::command_payload::Txt2MTextOptions {
            combine: true,
            order: crate::command_payload::TextOrder::TopDown,
            word_wrap: true,
            uniform_line_spacing: None,
        }),
    )
    .expect("combine with word-wrap on");
    let SemanticGeometry::Text { wrap_width, .. } = combined_geometry(&app, &outcome) else {
        panic!("expected Text");
    };
    assert_eq!(wrap_width, Some(9.5), "the stored boundary is kept");

    // No source declares a width -> `None`, never an invented value.
    let (mut app, mut session) = app_with(vec![
        text_entity(1, "A", p3(0.0, 9.0, 0.0), 0.0, 0, "AcDbText"),
        text_entity(2, "B", p3(0.0, 2.0, 0.0), 0.0, 1, "AcDbMText"),
    ]);
    select(&mut session, &[1, 2]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect("combine without a stored width");
    let SemanticGeometry::Text { wrap_width, .. } = combined_geometry(&app, &outcome) else {
        panic!("expected Text");
    };
    assert_eq!(wrap_width, None);
}
#[test]
pub(crate) fn txt2mtxt_separate_preserves_each_source_height_and_clears_wrap_only_when_off() {
    let a = with_wrap(
        with_height(
            text_entity(1, "A", p3(0.0, 9.0, 0.0), 0.0, 0, "AcDbMText"),
            2.0,
        ),
        Some(5.0),
    );
    let b = with_height(
        text_entity(2, "B", p3(0.0, 2.0, 0.0), 0.0, 1, "AcDbMText"),
        4.0,
    );
    let (mut app, mut session) = app_with(vec![a, b]);
    select(&mut session, &[1, 2]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        txt2mtext_payload(crate::command_payload::Txt2MTextOptions {
            combine: false,
            order: crate::command_payload::TextOrder::TopDown,
            word_wrap: false,
            uniform_line_spacing: None,
        }),
    )
    .expect("separate");
    assert_eq!(outcome.objects.len(), 2);
    let mut heights = Vec::new();
    for object in &outcome.objects {
        let replacement = entity(&app, object.0).expect("replacement exists");
        let SemanticGeometry::Text {
            height, wrap_width, ..
        } = &replacement.geometry
        else {
            panic!("expected Text");
        };
        heights.push(*height);
        assert_eq!(*wrap_width, None, "word-wrap off clears the boundary");
    }
    heights.sort_by(f64::total_cmp);
    assert_eq!(heights, vec![2.0, 4.0], "each source keeps its own height");
}
