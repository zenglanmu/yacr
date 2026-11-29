#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn every_clipit_refusal_names_its_reason_and_writes_nothing() {
    let cases: Vec<(&'static str, Vec<u128>)> = vec![
        // No clippable target at all.
        ("clipit.not_clippable", Vec::new()),
        ("clipit.not_clippable", SQUARE_EDGES.to_vec()),
        // An underlay alone: no clip model, named by kind.
        ("clipit.not_clippable", vec![40]),
        // Two clippable targets.
        ("clipit.multiple_targets", vec![10, 11, 21, 22, 23, 24]),
        // The target alone: no boundary.
        ("clipit.no_boundary", vec![10]),
        // A CIRCLE is not a boundary entity kind.
        ("clipit.unsupported_boundary", vec![10, 30]),
        // Two of four edges: the chain never closes.
        ("clipit.open_boundary", vec![10, 21, 22]),
        // A single open polyline.
        ("clipit.open_boundary", vec![10, 28]),
        // A closed polyline mixed with open edges.
        ("clipit.boundary_closed", vec![10, 20, 21]),
        // A bow-tie ring.
        ("clipit.self_intersecting", vec![10, 26]),
        // A two-vertex ring.
        ("clipit.degenerate_polygon", vec![10, 27]),
    ];

    for (code, selection) in cases {
        let (mut app, mut session) = clip_app();
        select(&mut session, &selection);
        let before = revision(&app);
        let depth = undo_depth(&app);
        let error = execute(&mut app, &mut session, clipit_id(), CommandPayload::None)
            .expect_err("the refusal must not write");
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(code)),
            "selection {selection:?}: expected {code}, got {error:?}"
        );
        assert_eq!(revision(&app), before, "{code} bumps no revision");
        assert_eq!(undo_depth(&app), depth, "{code} records no undo entry");
        assert_eq!(
            stored_image_clip(&app, 10),
            None,
            "{code} writes no image clip"
        );
        assert_eq!(
            stored_block_clip(&app, 4),
            None,
            "{code} writes no block clip"
        );
    }
}
#[test]
pub(crate) fn clipit_refuses_a_payload_it_does_not_take() {
    let (mut app, mut session) = clip_app();
    select(&mut session, &[10, 21, 22, 23, 24]);
    let error = execute(
        &mut app,
        &mut session,
        clipit_id(),
        rect(0.0, 0.0, 1.0, 1.0),
    )
    .expect_err("CLIPIT takes no payload");
    assert!(
        error.to_string().contains("CLIPIT needs no payload"),
        "{error}"
    );
    assert_eq!(stored_image_clip(&app, 10), None);
}
#[test]
pub(crate) fn viewer_mode_refuses_both_commands_without_a_write() {
    for (id, selection, payload) in [
        (clip_id(), vec![10], rect(0.0, 0.0, 10.0, 10.0)),
        (clipit_id(), vec![10, 21, 22, 23, 24], CommandPayload::None),
    ] {
        let (mut app, mut session) = clip_app();
        session.switch_mode(AppMode::Viewer).unwrap();
        select(&mut session, &selection);
        let before = revision(&app);
        let error = execute(&mut app, &mut session, id, payload)
            .expect_err("both clipping commands are Work-only");
        assert!(matches!(error, CadError::PermissionDenied), "got {error:?}");
        assert_eq!(revision(&app), before);
        assert_eq!(stored_image_clip(&app, 10), None);
        assert_eq!(undo_depth(&app), 0);
    }
}
