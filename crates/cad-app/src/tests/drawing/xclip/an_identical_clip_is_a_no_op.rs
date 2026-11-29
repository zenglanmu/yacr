#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_identical_clip_is_a_no_op() {
    let (mut app, mut session) = xclip_app();
    session.selection.replace([ref_of(3)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 1.0, 1.0)),
    )
    .unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 1.0, 1.0)),
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xclip.unchanged"));
    assert_eq!(revision(&app), before, "a no-op bumps no revision");
    assert_eq!(undo_depth(&app), depth, "a no-op records no undo entry");
}
#[test]
pub(crate) fn the_report_reads_the_stored_boundary_without_writing() {
    let (mut app, mut session) = xclip_app();
    session.selection.replace([ref_of(3)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 1.0, 1.0)),
    )
    .unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::Report),
    )
    .unwrap();
    assert!(outcome.changes.is_none(), "the report never writes");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "xclip.report")
        .expect("xclip.report");
    assert!(
        report.message.contains("world rect (0, 0)..(1, 1)"),
        "{}",
        report.message
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
}
#[test]
pub(crate) fn a_polygon_is_stored_and_rendered_as_a_region() {
    let (mut app, mut session) = xclip_app();
    session.selection.replace([ref_of(3)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::Polygon(vec![
            [0.0, 0.0],
            [8.0, 0.0],
            [8.0, 2.0],
            [3.0, 2.0],
            [3.0, 8.0],
            [0.0, 8.0],
        ])),
    )
    .unwrap();
    assert_eq!(
        stored_clip(&app, 3).map(|clip| clip.vertices.len()),
        Some(6)
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != "xclip.polygon_not_renderable"),
        "a polygon boundary is rendered now: {:?}",
        outcome.diagnostics
    );
    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "xclip.applied")
        .expect("xclip.applied");
    assert!(
        applied.message.contains("polygonal clip")
            && applied.message.contains("clips the expanded"),
        "{}",
        applied.message
    );
}
#[test]
pub(crate) fn a_rotated_reference_accepts_a_rectangle_and_reports_its_quad() {
    let (mut app, mut session) = insert_app(rotation_z(30.0));
    session.selection.replace([ref_of(3)]);
    // The block plane is still parallel to world XY, so the rectangle maps to a
    // rotated world quad — a renderable region, not a refusal.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 2.0, 1.0)),
    )
    .unwrap();
    assert_eq!(
        stored_clip(&app, 3),
        Some(BlockClip::new(vec![[0.0, 0.0], [2.0, 1.0]], true, true))
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::Report),
    )
    .unwrap();
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "xclip.report")
        .expect("xclip.report");
    assert!(
        report.message.contains("world 4-point clip ring"),
        "a rotated rectangle is reported as the quad it is: {}",
        report.message
    );
}
#[test]
pub(crate) fn block_local_corners_map_to_world_for_a_translated_and_scaled_insert() {
    let transform = Transform3::translation(point(5.0, 5.0)).matrix_mul(&Transform3::scale(2.0));
    let (mut app, mut session) = insert_app(transform);
    session.selection.replace([ref_of(3)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 1.0, 1.0)),
    )
    .unwrap();
    let stored = stored_clip(&app, 3).expect("the stored boundary");
    // Stored in block space, not world space...
    assert_eq!(stored.vertices, vec![[0.0, 0.0], [1.0, 1.0]]);
    // ...and the same authoritative mapper the renderer uses resolves it to the
    // translated+scaled world rectangle.
    let world = cad_representation::block_clip_rect(&stored, &insert_transform(&app, 3))
        .unwrap()
        .expect("an active clip");
    assert!((world.min[0] - 5.0).abs() < 1e-9);
    assert!((world.min[1] - 5.0).abs() < 1e-9);
    assert!((world.max[0] - 7.0).abs() < 1e-9);
    assert!((world.max[1] - 7.0).abs() < 1e-9);
}
#[test]
pub(crate) fn the_boundary_follows_a_translated_insert() {
    let (mut app, mut session) = xclip_app();
    session.selection.replace([ref_of(3)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 1.0, 1.0)),
    )
    .unwrap();
    let stored = stored_clip(&app, 3).expect("the stored boundary");
    // The stored corners are block-local, so mapping them through a moved
    // reference yields the moved world rectangle with no second write.
    let world =
        cad_representation::block_clip_rect(&stored, &Transform3::translation(point(100.0, 0.0)))
            .unwrap()
            .unwrap();
    assert!((world.min[0] - 100.0).abs() < 1e-9);
    assert!((world.min[1]).abs() < 1e-9);
    assert!((world.max[0] - 101.0).abs() < 1e-9);
    assert!((world.max[1] - 1.0).abs() < 1e-9);
}
#[test]
pub(crate) fn clipdepth_sets_and_clears_the_band_in_one_undo_step() {
    let (mut app, mut session) = xclip_app();
    session.selection.replace([ref_of(3)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 10.0, 10.0)),
    )
    .unwrap();
    let base = revision(&app);
    let depth = undo_depth(&app);

    // CLIPDEPTH stores the block-local band on the existing boundary: one
    // revision, one undo step, the 2D corners untouched.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::ClipDepth([1.0, 4.0])),
    )
    .unwrap();
    assert_eq!(outcome.objects, vec![ObjectId(3)]);
    assert_eq!(revision(&app), Revision(base.0 + 1));
    assert_eq!(undo_depth(&app), depth + 1);
    let stored = stored_clip(&app, 3).expect("the boundary is kept");
    assert_eq!(stored.vertices, vec![[0.0, 0.0], [10.0, 10.0]]);
    assert_eq!(
        (stored.front_clip, stored.back_clip),
        (Some(1.0), Some(4.0))
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.code == "xclip.applied" && d.message.contains("depth band block-local z")),
        "the applied report states the band: {:?}",
        outcome.diagnostics
    );

    // UNDO restores the previous (depthless) display state in one step.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let restored = stored_clip(&app, 3).expect("the boundary survives the undo");
    assert_eq!((restored.front_clip, restored.back_clip), (None, None));
    assert_eq!(undo_depth(&app), depth);

    // Re-apply, then CLIPDEPTH OFF clears both sides and nothing else.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::ClipDepth([1.0, 4.0])),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::ClipDepthOff),
    )
    .unwrap();
    let cleared = stored_clip(&app, 3).expect("the boundary is kept");
    assert_eq!((cleared.front_clip, cleared.back_clip), (None, None));
    assert_eq!(cleared.vertices, vec![[0.0, 0.0], [10.0, 10.0]]);
    assert_eq!(undo_depth(&app), depth + 2);
}
#[test]
pub(crate) fn a_refused_depth_range_leaves_the_stored_band_untouched() {
    let (mut app, mut session) = xclip_app();
    session.selection.replace([ref_of(3)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 10.0, 10.0)),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::ClipDepth([1.0, 4.0])),
    )
    .unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    for (line, command) in [
        ("xclip.depth_range", XClipCommand::ClipDepth([4.0, 1.0])),
        (
            "xclip.depth_range",
            XClipCommand::ClipDepth([f64::INFINITY, 4.0]),
        ),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::Xclip),
            payload(command),
        )
        .expect_err("a bad band must not write");
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(line)),
            "expected {line}, got {error:?}"
        );
        assert_eq!(revision(&app), before, "{line} bumps no revision");
        assert_eq!(undo_depth(&app), depth, "{line} records no undo entry");
        let stored = stored_clip(&app, 3).expect("the boundary is untouched");
        assert_eq!(
            (stored.front_clip, stored.back_clip),
            (Some(1.0), Some(4.0))
        );
    }
}
#[test]
pub(crate) fn redefining_the_boundary_keeps_the_stored_depth_band() {
    // The band belongs to the reference's clip, not to its ring: `XCLIP RECT`
    // replaces the ring and must not silently drop a band the file carries.
    let (mut app, mut session) = xclip_app();
    session.selection.replace([ref_of(3)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(0.0, 0.0, 10.0, 10.0)),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(XClipCommand::ClipDepth([1.0, 4.0])),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Xclip),
        payload(rect(2.0, 2.0, 8.0, 8.0)),
    )
    .unwrap();
    let stored = stored_clip(&app, 3).expect("the clip");
    assert_eq!(stored.vertices, vec![[2.0, 2.0], [8.0, 8.0]]);
    assert_eq!(
        (stored.front_clip, stored.back_clip),
        (Some(1.0), Some(4.0))
    );
}
