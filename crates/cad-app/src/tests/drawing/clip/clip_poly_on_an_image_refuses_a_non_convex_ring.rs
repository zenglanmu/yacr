#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn clip_poly_on_an_image_refuses_a_non_convex_ring_by_name() {
    let (mut app, mut session) = clip_app();
    select(&mut session, &[10]);
    // Start from a stored rectangle so "unchanged" is a real previous state, not
    // just "still absent".
    execute(
        &mut app,
        &mut session,
        clip_id(),
        rect(0.0, 0.0, 20.0, 20.0),
    )
    .unwrap();
    let before_clip = stored_image_clip(&app, 10);
    assert!(before_clip.is_some(), "the rectangle was stored");
    let before = revision(&app);
    let depth = undo_depth(&app);

    // A simple but reflex ring (a chevron): the image renderer fan-triangulates
    // the clip polygon, so only a convex ring is drawable.
    let error = execute(
        &mut app,
        &mut session,
        clip_id(),
        polygon(&[
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (5.0, 5.0),
            (0.0, 10.0),
        ]),
    )
    .expect_err("a non-convex image ring has no render path");
    assert!(
        matches!(&error, CadError::InvalidInput(message)
            if message.starts_with("clip.polygon_non_convex")),
        "got {error:?}"
    );
    assert!(
        error.to_string().contains("reflex"),
        "the refusal names the reason: {error}"
    );
    assert_eq!(revision(&app), before, "no revision");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(
        stored_image_clip(&app, 10),
        before_clip,
        "the previous clip is unchanged"
    );
}
#[test]
pub(crate) fn clip_poly_on_an_image_refuses_a_self_intersecting_ring_by_name() {
    let (mut app, mut session) = clip_app();
    select(&mut session, &[10]);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        clip_id(),
        // The bow-tie ring: two non-adjacent edges cross.
        polygon(&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)]),
    )
    .expect_err("a crossing image ring has no render path");
    assert!(
        matches!(&error, CadError::InvalidInput(message)
            if message.starts_with("imageclip.polygon_self_intersection")),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "no revision");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(stored_image_clip(&app, 10), None, "nothing was stored");
}
#[test]
pub(crate) fn clip_on_a_block_reference_wires_rect_on_off_and_delete() {
    let (mut app, mut session) = clip_app();
    select(&mut session, &[3]);
    let base = revision(&app);

    // RECT is block-local (the XCLIP space), one transaction.
    execute(&mut app, &mut session, clip_id(), rect(0.0, 0.0, 4.0, 4.0)).unwrap();
    assert_eq!(revision(&app), Revision(base.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(
        stored_block_clip(&app, 3),
        Some(BlockClip::new(vec![[0.0, 0.0], [4.0, 4.0]], true, true))
    );

    // A reference translated by (5, 5) reads the same block-local rectangle.
    select(&mut session, &[4]);
    execute(
        &mut app,
        &mut session,
        clip_id(),
        rect(0.0, 0.0, 10.0, 10.0),
    )
    .unwrap();
    assert_eq!(
        stored_block_clip(&app, 4),
        Some(BlockClip::new(vec![[0.0, 0.0], [10.0, 10.0]], true, true))
    );

    // A 90-degree reference still maps the rectangle to an axis-aligned world
    // rectangle, so the rectangle form is accepted there too.
    select(&mut session, &[7]);
    execute(
        &mut app,
        &mut session,
        clip_id(),
        rect(-2.0, -2.0, 2.0, 2.0),
    )
    .unwrap();
    assert_eq!(
        stored_block_clip(&app, 7),
        Some(BlockClip::new(vec![[-2.0, -2.0], [2.0, 2.0]], true, true))
    );

    // A 45-degree reference maps it to a rotated world quad, which is a
    // renderable region: the rectangle form is stored, not refused.
    select(&mut session, &[5]);
    execute(
        &mut app,
        &mut session,
        clip_id(),
        rect(-2.0, -2.0, 2.0, 2.0),
    )
    .unwrap();
    assert_eq!(
        stored_block_clip(&app, 5),
        Some(BlockClip::new(vec![[-2.0, -2.0], [2.0, 2.0]], true, true))
    );

    // ON/OFF switch the stored boundary; DELETE removes it — each one undo step.
    select(&mut session, &[3]);
    let depth = undo_depth(&app);
    execute(
        &mut app,
        &mut session,
        clip_id(),
        clip_command(ClipCommand::Off),
    )
    .unwrap();
    assert_eq!(
        stored_block_clip(&app, 3).map(|clip| clip.visible),
        Some(false)
    );
    execute(
        &mut app,
        &mut session,
        clip_id(),
        clip_command(ClipCommand::On),
    )
    .unwrap();
    assert_eq!(
        stored_block_clip(&app, 3).map(|clip| clip.visible),
        Some(true)
    );
    execute(
        &mut app,
        &mut session,
        clip_id(),
        clip_command(ClipCommand::Delete),
    )
    .unwrap();
    assert_eq!(stored_block_clip(&app, 3), None);
    assert_eq!(undo_depth(&app), depth + 3);
}
#[test]
pub(crate) fn every_clip_refusal_names_its_reason_and_writes_nothing() {
    // (code, selection, payload)
    let cases: Vec<(&'static str, Vec<u128>, CommandPayload)> = vec![
        ("clip.payload", vec![10], CommandPayload::None),
        ("clip.no_selection", Vec::new(), rect(0.0, 0.0, 1.0, 1.0)),
        ("clip.multiple", vec![10, 11], rect(0.0, 0.0, 1.0, 1.0)),
        (
            // A polyline is a boundary source, never a clip target.
            "clip.not_clippable",
            vec![20],
            rect(0.0, 0.0, 1.0, 1.0),
        ),
        (
            // A PDF underlay is an `Opaque` row: no underlay clip model exists.
            "clip.not_clippable",
            vec![40],
            rect(0.0, 0.0, 1.0, 1.0),
        ),
        ("clip.not_clippable", vec![30], rect(0.0, 0.0, 1.0, 1.0)),
        (
            // An image clip has no enabled/disabled flag in this build.
            "clip.on_unsupported",
            vec![10],
            clip_command(ClipCommand::On),
        ),
        (
            "clip.off_unsupported",
            vec![10],
            clip_command(ClipCommand::Off),
        ),
        // The target-specific validation keeps its own stable codes.
        (
            "imageclip.invalid_rect",
            vec![10],
            rect(10.0, 10.0, 0.0, 0.0),
        ),
        (
            // A block polygon would be stored with no render path, so it is
            // refused before the write.
            "clip.polygon_block_not_renderable",
            vec![3],
            polygon(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]),
        ),
        // A rectangle that maps to a rotated/sheared world quad is *rendered* as
        // that quad, so it is accepted (see the positive test above); only a
        // boundary with no world-XY region is refused here.
        // A reference tilted out of world XY has no world rectangle at all.
        ("xclip.non_xy_plane", vec![6], rect(0.0, 0.0, 4.0, 4.0)),
        ("xclip.degenerate_rect", vec![3], rect(4.0, 4.0, 0.0, 0.0)),
    ];

    for (code, selection, payload) in cases {
        let (mut app, mut session) = clip_app();
        select(&mut session, &selection);
        let before = revision(&app);
        let depth = undo_depth(&app);
        let error = execute(&mut app, &mut session, clip_id(), payload)
            .expect_err("the refusal must not write");
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(code)),
            "expected {code}, got {error:?}"
        );
        assert_eq!(revision(&app), before, "{code} bumps no revision");
        assert_eq!(undo_depth(&app), depth, "{code} records no undo entry");
        assert_eq!(
            stored_image_clip(&app, 10),
            None,
            "{code} writes no image clip"
        );
        for insert in [3, 4, 5, 6, 7] {
            assert_eq!(
                stored_block_clip(&app, insert),
                None,
                "{code} writes no clip on INSERT {insert}"
            );
        }
    }

    // The PDF-underlay refusal names the stored kind, not a generic "unsupported".
    let (mut app, mut session) = clip_app();
    select(&mut session, &[40]);
    let error = execute(&mut app, &mut session, clip_id(), rect(0.0, 0.0, 1.0, 1.0))
        .expect_err("an underlay has no clip model");
    assert!(
        error.to_string().contains("AcDbPdfReference"),
        "the refusal names the kind: {error}"
    );
}
#[test]
pub(crate) fn clipit_builds_the_boundary_from_the_other_selected_entities() {
    let (mut app, mut session) = clip_app();
    // One target (image 10) plus the four LINE edges of the 0..10 square.
    let mut selection = vec![10];
    selection.extend(SQUARE_EDGES);
    select(&mut session, &selection);
    let base = revision(&app);

    let outcome = execute(&mut app, &mut session, clipit_id(), CommandPayload::None).unwrap();
    assert_eq!(outcome.objects, vec![ObjectId(10)]);
    assert_eq!(revision(&app), Revision(base.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(
        stored_image_clip(&app, 10),
        Some(ImageClip {
            vertices: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0],],
            inside: true,
        })
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "clipit.boundary"));

    // One undo restores the previous (absent) clip.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_image_clip(&app, 10), None);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn clipit_refuses_a_block_reference_target_by_name() {
    // CLIPIT always builds a polygon, and a block polygon has no render path
    // (`block_clip_rect` refuses `BlockClipRejection::Polygon`), so the target
    // kind — not the boundary — is refused, and nothing is stored.
    for selection in [
        vec![4, 20],
        vec![3].into_iter().chain(SQUARE_EDGES).collect(),
    ] {
        let (mut app, mut session) = clip_app();
        select(&mut session, &selection);
        let before = revision(&app);
        let depth = undo_depth(&app);
        let error = execute(&mut app, &mut session, clipit_id(), CommandPayload::None)
            .expect_err("a block reference has no renderable polygon clip");
        assert!(
            matches!(&error, CadError::InvalidInput(message)
                if message.starts_with("clipit.polygon_block_not_renderable")),
            "selection {selection:?}: got {error:?}"
        );
        assert_eq!(revision(&app), before, "no revision");
        assert_eq!(undo_depth(&app), depth, "no undo entry");
        assert_eq!(stored_block_clip(&app, 3), None, "no clip on INSERT 3");
        assert_eq!(stored_block_clip(&app, 4), None, "no clip on INSERT 4");
        assert_eq!(stored_image_clip(&app, 10), None, "no image clip either");
    }
}
#[test]
pub(crate) fn clipit_refuses_a_non_convex_image_boundary_by_name() {
    let (mut app, mut session) = clip_app();
    // Image 10 plus the simple but reflex chevron ring (polyline 31). The
    // self-intersecting half of the same rule is pinned by
    // `every_clipit_refusal_names_its_reason_and_writes_nothing`
    // (`clipit.self_intersecting`).
    select(&mut session, &[10, 31]);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(&mut app, &mut session, clipit_id(), CommandPayload::None)
        .expect_err("a non-convex image boundary has no render path");
    assert!(
        matches!(&error, CadError::InvalidInput(message)
            if message.starts_with("clipit.polygon_non_convex")),
        "got {error:?}"
    );
    assert!(
        error.to_string().contains("reflex"),
        "the refusal names the reason: {error}"
    );
    assert_eq!(revision(&app), before, "no revision");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(stored_image_clip(&app, 10), None, "nothing was stored");
}
#[test]
pub(crate) fn clipit_chord_approximates_a_bulged_boundary_and_says_so() {
    let (mut app, mut session) = clip_app();
    // The crescent polyline 29: one semicircular bulge on the first edge.
    select(&mut session, &[10, 29]);
    let outcome = execute(&mut app, &mut session, clipit_id(), CommandPayload::None).unwrap();
    let clip = stored_image_clip(&app, 10).expect("the crescent clip");
    assert!(
        clip.vertices.len() > 4,
        "the arc must expand into chords, got {:?}",
        clip.vertices
    );
    let boundary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "clipit.boundary")
        .expect("the boundary diagnostic");
    assert!(
        boundary.message.contains("32-chord"),
        "the approximation is declared: {}",
        boundary.message
    );
}
