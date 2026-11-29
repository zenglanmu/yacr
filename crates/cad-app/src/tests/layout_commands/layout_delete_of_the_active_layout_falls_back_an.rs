#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn layout_delete_of_the_active_layout_falls_back_and_clears_the_maximized_marker() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    )
    .expect("VPMAX in a paper layout with a viewport");
    assert!(session.maximized_viewport().is_some());

    app.execute(
        &mut session,
        command(
            CommandId::Layout,
            layout_payload(LayoutPayload::Delete {
                name: "Sheet1".into(),
            }),
        ),
    )
    .expect("deleting the active layout switches to a remaining one");
    assert_eq!(
        session.active_space,
        SpaceId::Paper(LayoutId(2)),
        "the first remaining paper layout becomes active"
    );
    assert_eq!(
        session.maximized_viewport(),
        None,
        "the maximized marker named the deleted layout"
    );
}
#[test]
pub(crate) fn layout_delete_refuses_unknown_and_the_last_layout() {
    let (mut app, mut session) = standard_fixture();
    let unknown = refusal(app.execute(
        &mut session,
        command(
            CommandId::Layout,
            layout_payload(LayoutPayload::Delete {
                name: "Nowhere".into(),
            }),
        ),
    ));
    assert!(unknown.contains("layout.unknown"), "{unknown}");

    let (mut app, mut session) = fixture(&[(1, "Only", true)]);
    let before = revision(&app);
    let last = refusal(app.execute(
        &mut session,
        command(
            CommandId::Layout,
            layout_payload(LayoutPayload::Delete {
                name: "Only".into(),
            }),
        ),
    ));
    assert!(last.contains("layout.last_layout"), "{last}");
    assert_eq!(revision(&app), before);
    assert!(!undo_available(&app));
}
#[test]
pub(crate) fn layoutmerge_moves_entities_and_deletes_the_source_in_one_undo_step() {
    let (mut app, mut session) =
        fixture_with_entities(&[(1, "Sheet1", true), (2, "Sheet2", true)], &[(10, 1)]);
    switch_to(&mut app, &mut session, "Sheet1");
    app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    )
    .expect("VPMAX in a paper layout with a viewport");
    let before = revision(&app);

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::LayoutMerge,
                layout_payload(LayoutPayload::Merge {
                    source: "Sheet1".into(),
                    target: "Sheet2".into(),
                }),
            ),
        )
        .expect("LAYOUTMERGE moves and deletes in one batch");
    assert_eq!(codes(&outcome), vec!["layoutmerge.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(
        drawing(&app).entity(EntityId(10)).map(|e| e.space.clone()),
        Some(SpaceId::Paper(LayoutId(2))),
        "the source entity moved into the target layout"
    );
    assert!(drawing(&app).layout(LayoutId(1)).is_none());
    assert_eq!(session.active_space, SpaceId::Paper(LayoutId(2)));
    assert_eq!(session.maximized_viewport(), None);

    undo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).entity(EntityId(10)).map(|e| e.space.clone()),
        Some(SpaceId::Paper(LayoutId(1))),
        "undo restores the entity space"
    );
    assert!(drawing(&app).layout(LayoutId(1)).is_some());

    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).entity(EntityId(10)).map(|e| e.space.clone()),
        Some(SpaceId::Paper(LayoutId(2)))
    );
    assert!(drawing(&app).layout(LayoutId(1)).is_none());
}
#[test]
pub(crate) fn layoutmerge_refuses_missing_names_and_the_same_layout() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let merge = |source: &str, target: &str| {
        layout_payload(LayoutPayload::Merge {
            source: source.into(),
            target: target.into(),
        })
    };
    let missing = refusal(app.execute(
        &mut session,
        command(CommandId::LayoutMerge, merge("Nowhere", "Sheet1")),
    ));
    assert!(missing.contains("layout.unknown"), "{missing}");
    let same = refusal(app.execute(
        &mut session,
        command(CommandId::LayoutMerge, merge("Sheet1", "Sheet1")),
    ));
    assert!(same.contains("layoutmerge.same_layout"), "{same}");
    assert_eq!(revision(&app), before);
    assert!(!undo_available(&app));
}
#[test]
pub(crate) fn vports_creates_the_grid_and_undo_restores_the_previous_viewports() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Vports,
                layout_payload(LayoutPayload::Viewports { rows: 2, cols: 3 }),
            ),
        )
        .expect("VPORTS writes a real grid");
    assert_eq!(codes(&outcome), vec!["vports.created"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(layout.viewports.len(), 6, "rows * cols viewports");
    let cell_width = 210.0 / 3.0;
    let cell_height = 297.0 / 2.0;
    let first = &layout.viewports[0];
    assert_eq!(first.completeness, Completeness::Complete);
    assert_eq!(first.clip.len(), 4);
    assert_eq!(
        first.clip,
        vec![
            point(0.0, 0.0),
            point(cell_width, 0.0),
            point(cell_width, cell_height),
            point(0.0, cell_height),
        ],
        "the clip is four paper corners in the documented order"
    );
    assert_eq!(first.model_to_paper.matrix[0][0], 1.0);
    assert_eq!(first.model_to_paper.matrix[1][1], 1.0);
    // The model origin is the view centre of every cell.
    let view = cad_representation::viewport_transform(first);
    match view {
        cad_representation::ViewportState::Supported(view) => {
            assert_eq!(view.model_anchor, point(0.0, 0.0));
        }
        other => panic!("the generated viewport must be supported, got {other:?}"),
    }

    undo(&mut app, &mut session);
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(layout.viewports.len(), 1, "undo restores the old vector");
    assert_eq!(layout.viewports[0], viewport());
}
#[test]
pub(crate) fn vports_refuses_model_space_and_invalid_grids() {
    let (mut app, mut session) = standard_fixture();
    let grid = LayoutPayload::Viewports { rows: 2, cols: 3 };
    let model = refusal(app.execute(
        &mut session,
        command(CommandId::Vports, layout_payload(grid.clone())),
    ));
    assert!(model.contains("vports.paper_space_required"), "{model}");

    switch_to(&mut app, &mut session, "Sheet1");
    let zero = refusal(app.execute(
        &mut session,
        command(
            CommandId::Vports,
            layout_payload(LayoutPayload::Viewports { rows: 0, cols: 2 }),
        ),
    ));
    assert!(zero.contains("vports.invalid_grid"), "{zero}");
}
#[test]
pub(crate) fn vpclip_reclips_the_first_viewport_and_undo_restores_it() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::VpClip,
                layout_payload(LayoutPayload::ClipRect {
                    min: point(10.0, 10.0),
                    max: point(60.0, 40.0),
                    viewport: None,
                }),
            ),
        )
        .expect("VPCLIP RECT rewrites the first viewport clip");
    assert_eq!(codes(&outcome), vec!["vpclip.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(
        layout.viewports[0].clip,
        vec![
            point(10.0, 10.0),
            point(60.0, 10.0),
            point(60.0, 40.0),
            point(10.0, 40.0),
        ]
    );
    assert_eq!(
        layout.viewports[0].model_to_paper,
        Transform3::scale(100.0),
        "the clip write preserves the transform and completeness"
    );

    undo(&mut app, &mut session);
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(layout.viewports[0], viewport());
}
#[test]
pub(crate) fn vpclip_refuses_degenerate_rectangles_and_a_layout_without_viewports() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    let degenerate = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpClip,
            layout_payload(LayoutPayload::ClipRect {
                min: point(10.0, 10.0),
                max: point(10.0, 20.0),
                viewport: None,
            }),
        ),
    ));
    assert!(
        degenerate.contains("vpclip.degenerate_rect"),
        "{degenerate}"
    );

    let (mut app, mut session) = fixture(&[(1, "Empty", false)]);
    switch_to(&mut app, &mut session, "Empty");
    let before = revision(&app);
    let no_viewport = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpClip,
            layout_payload(LayoutPayload::ClipRect {
                min: point(0.0, 0.0),
                max: point(100.0, 50.0),
                viewport: None,
            }),
        ),
    ));
    assert!(no_viewport.contains("vpclip.no_viewport"), "{no_viewport}");
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn vpscale_sets_the_stored_diagonal_and_preserves_the_model_anchor() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::VpScale,
                layout_payload(LayoutPayload::Scale {
                    name: "1:50".into(),
                    viewport: None,
                }),
            ),
        )
        .expect("VPSCALE rewrites the first viewport scale");
    assert_eq!(codes(&outcome), vec!["vpscale.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let scaled = &drawing(&app).layout(LayoutId(1)).unwrap().viewports[0];
    // paper/drawing = 1/50, so the stored paper→model diagonal is 50.
    assert_eq!(scaled.model_to_paper.matrix[0][0], 50.0);
    assert_eq!(scaled.model_to_paper.matrix[1][1], 50.0);
    // Old anchor = 100 * (50, 25) = (5000, 2500); new translation =
    // anchor - 50 * (50, 25) = (2500, 1250).
    assert_eq!(scaled.model_to_paper.matrix[0][3], 2500.0);
    assert_eq!(scaled.model_to_paper.matrix[1][3], 1250.0);
    let view = cad_representation::viewport_transform(scaled);
    match view {
        cad_representation::ViewportState::Supported(view) => {
            assert_eq!(view.model_anchor, point(5000.0, 2500.0));
            assert!((view.paper_per_model - 0.02).abs() < 1e-12);
        }
        other => panic!("the scaled viewport must stay supported, got {other:?}"),
    }

    undo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).layout(LayoutId(1)).unwrap().viewports[0],
        viewport()
    );
}
#[test]
pub(crate) fn vpscale_refuses_a_layout_without_viewports() {
    let (mut app, mut session) = fixture(&[(1, "Empty", false)]);
    switch_to(&mut app, &mut session, "Empty");
    let before = revision(&app);
    let no_viewport = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "1:100".into(),
                viewport: None,
            }),
        ),
    ));
    assert!(no_viewport.contains("vpscale.no_viewport"), "{no_viewport}");
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn vpscale_refuses_invalid_scales_before_writing() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    let before = revision(&app);
    let unknown = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "NOPE".into(),
                viewport: None,
            }),
        ),
    ));
    assert!(unknown.contains("vpscale.unknown_scale"), "{unknown}");
    let zero = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "0".into(),
                viewport: None,
            }),
        ),
    ));
    assert!(zero.contains("vpscale.zero_scale"), "{zero}");
    let non_finite = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "NaN".into(),
                viewport: None,
            }),
        ),
    ));
    assert!(
        non_finite.contains("vpscale.non_finite_scale"),
        "{non_finite}"
    );
    assert_eq!(revision(&app), before);
    assert!(!undo_available(&app));
}
