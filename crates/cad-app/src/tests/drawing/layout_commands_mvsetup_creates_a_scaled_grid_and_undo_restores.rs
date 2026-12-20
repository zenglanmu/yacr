#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mvsetup_creates_a_scaled_grid_and_undo_restores_the_previous_viewports() {
    let (mut app, mut session) = empty_fixture(1);
    let before = revision(&app);
    let restore_point = viewports(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::MvSetup),
                tokens(&["2", "2", "1:100"]),
            ),
        )
        .expect("MVSETUP writes a real grid");
    assert_eq!(codes(&outcome), vec!["mvsetup.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let stored = viewports(&app);
    assert_eq!(stored.len(), 4, "rows x cols viewports");
    let cell_width = 210.0 / 2.0;
    let cell_height = 297.0 / 2.0;
    assert_eq!(
        stored[0].clip,
        vec![
            point(0.0, 0.0),
            point(cell_width, 0.0),
            point(cell_width, cell_height),
            point(0.0, cell_height),
        ],
        "the cells are equal and cover the sheet from its origin"
    );
    // 1:100 is paper/drawing, so the stored model-per-paper diagonal is 100.
    assert_eq!(stored[0].model_to_paper.matrix[0][0], 100.0);
    assert_eq!(stored[0].model_to_paper.matrix[1][1], 100.0);
    // The model origin stays the view centre of each cell.
    let view = cad_representation::viewport_transform(&stored[0]);
    match view {
        cad_representation::ViewportState::Supported(view) => {
            assert_eq!(view.model_anchor, point(0.0, 0.0));
            assert!((view.paper_per_model - 0.01).abs() < 1e-12);
        }
        other => panic!("the scaled viewport must stay supported, got {other:?}"),
    }

    undo(&mut app, &mut session);
    assert_eq!(
        viewports(&app),
        restore_point,
        "undo restores the old vector"
    );
}
#[test]
pub(crate) fn mvsetup_applies_a_ratio_scale_and_refuses_outside_paper_space() {
    let (mut app, mut session) = empty_fixture(1);
    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MvSetup),
            tokens(&["1", "2", "1:50"]),
        ),
    )
    .expect("a ratio scale is accepted");
    let stored = viewports(&app);
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[1].model_to_paper.matrix[0][0], 50.0);

    let before = revision(&app);
    session.active_space = SpaceId::Model;
    let model = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MvSetup),
            tokens(&["2", "2", "1:100"]),
        ),
    ));
    assert!(model.contains("mvsetup.paper_space_required"), "{model}");
    assert_eq!(revision(&app), before);

    let zero = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MvSetup),
            tokens(&["0", "2", "1:100"]),
        ),
    ));
    assert!(zero.contains("mvsetup.invalid_grid"), "{zero}");

    // Back to paper space for the scale/arity refusals.
    session.active_space = SpaceId::Paper(LayoutId(1));
    let unknown_scale = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MvSetup),
            tokens(&["2", "2", "NOPE"]),
        ),
    ));
    assert!(
        unknown_scale.contains("mvsetup.invalid_scale"),
        "{unknown_scale}"
    );

    let too_many = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MvSetup),
            tokens(&["9", "9", "1:100"]),
        ),
    ));
    assert!(too_many.contains("mvsetup.invalid_grid"), "{too_many}");

    let arity = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MvSetup),
            tokens(&["2"]),
        ),
    ));
    assert!(arity.contains("mvsetup.invalid_argument"), "{arity}");

    let payload = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MvSetup),
            CommandPayload::Points(vec![point(2.0, 2.0)]),
        ),
    ));
    assert!(payload.contains("mvsetup.invalid_argument"), "{payload}");
    assert_eq!(revision(&app), before);
}

// --------------------------------------------------------------- PSBSCALE ---
#[test]
pub(crate) fn psbscale_scales_a_paper_block_by_the_viewport_factor() {
    let block = entity(
        20,
        insert_geometry(1.0),
        SpaceId::Paper(LayoutId(1)),
        "AcDbBlockReference",
    );
    let (mut app, mut session) = fixture(1, 100.0, vec![block]);
    select(&mut session, &[20]);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PsbScale),
                CommandPayload::None,
            ),
        )
        .expect("PSBSCALE writes the block transform");
    assert_eq!(codes(&outcome), vec!["psbscale.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    let stored = drawing(&app)
        .entity(EntityId(20))
        .expect("the block reference is still there")
        .geometry
        .clone();
    let SemanticGeometry::Insert { transform, .. } = stored else {
        panic!("the entity stays an INSERT");
    };
    // 1:100 ⇒ paper units per model unit = 0.01.
    assert!((transform.matrix[0][0] - 0.01).abs() < 1e-12);
    assert!((transform.matrix[1][1] - 0.01).abs() < 1e-12);
    assert_eq!(transform.matrix[0][3], 40.0, "the insertion point is fixed");
    assert_eq!(transform.matrix[1][3], 25.0);

    undo(&mut app, &mut session);
    let restored = drawing(&app).entity(EntityId(20)).unwrap().geometry.clone();
    assert!(
        matches!(&restored, SemanticGeometry::Insert { transform, .. }
            if transform.matrix[0][0] == 1.0 && transform.matrix[0][3] == 40.0),
        "undo restores the exact placement"
    );
}
#[test]
pub(crate) fn psbscale_refusals_write_nothing() {
    let line = entity(
        21,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        SpaceId::Paper(LayoutId(1)),
        "AcDbLine",
    );
    let model_block = entity(
        22,
        insert_geometry(1.0),
        SpaceId::Model,
        "AcDbBlockReference",
    );
    let (mut app, mut session) = fixture(1, 100.0, vec![line, model_block]);
    let before = revision(&app);
    let psbscale = || {
        command(
            CommandId::Extended(ExtendedCommandId::PsbScale),
            CommandPayload::None,
        )
    };

    let none = refusal(app.execute(&mut session, psbscale()));
    assert!(none.contains("psbscale.needs_selection"), "{none}");

    select(&mut session, &[21]);
    let not_block = refusal(app.execute(&mut session, psbscale()));
    assert!(not_block.contains("psbscale.not_block"), "{not_block}");

    select(&mut session, &[22]);
    let model = refusal(app.execute(&mut session, psbscale()));
    assert!(model.contains("psbscale.model_space"), "{model}");

    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);

    // A paper layout with no viewport has no paper-space factor.
    let block = entity(
        20,
        insert_geometry(1.0),
        SpaceId::Paper(LayoutId(1)),
        "AcDbBlockReference",
    );
    let (mut app, mut session) = fixture(0, 100.0, vec![block]);
    select(&mut session, &[20]);
    let no_viewport = refusal(app.execute(&mut session, psbscale()));
    assert!(
        no_viewport.contains("psbscale.no_viewport"),
        "{no_viewport}"
    );
}
#[test]
pub(crate) fn psbscale_with_a_one_to_one_viewport_is_a_named_no_op() {
    let block = entity(
        20,
        insert_geometry(1.0),
        SpaceId::Paper(LayoutId(1)),
        "AcDbBlockReference",
    );
    let (mut app, mut session) = fixture(1, 1.0, vec![block]);
    select(&mut session, &[20]);
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PsbScale),
                CommandPayload::None,
            ),
        )
        .expect("a 1:1 viewport is a declared no-op");
    assert_eq!(codes(&outcome), vec!["psbscale.unchanged"]);
    assert_eq!(revision(&app), before, "no revision bump");
    assert_eq!(undo_depth(&app), 0, "no undo entry");
}

// --------------------------------------------------------------- PSTSCALE ---
#[test]
pub(crate) fn pstscale_scales_paper_text_heights_by_the_viewport_factor() {
    let text = entity(
        30,
        text_geometry(250.0, Some(1000.0)),
        SpaceId::Paper(LayoutId(1)),
        "AcDbMText",
    );
    let (mut app, mut session) = fixture(1, 100.0, vec![text]);
    select(&mut session, &[30]);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PstScale),
                CommandPayload::None,
            ),
        )
        .expect("PSTSCALE writes the stored height");
    assert_eq!(codes(&outcome), vec!["pstscale.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), depth + 1);
    match &drawing(&app).entity(EntityId(30)).unwrap().geometry {
        SemanticGeometry::Text {
            height, wrap_width, ..
        } => {
            assert!((height - 2.5).abs() < 1e-12, "250 × 0.01 = 2.5");
            assert!(
                (wrap_width.expect("the wrap width is kept") - 10.0).abs() < 1e-12,
                "the MTEXT wrap width scales with the height"
            );
        }
        other => panic!("the entity stays TEXT, got {other:?}"),
    }

    undo(&mut app, &mut session);
    match &drawing(&app).entity(EntityId(30)).unwrap().geometry {
        SemanticGeometry::Text {
            height, wrap_width, ..
        } => {
            assert_eq!(*height, 250.0);
            assert_eq!(*wrap_width, Some(1000.0));
        }
        other => panic!("the entity stays TEXT, got {other:?}"),
    }
}
#[test]
pub(crate) fn pstscale_refusals_write_nothing() {
    let line = entity(
        31,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        SpaceId::Paper(LayoutId(1)),
        "AcDbLine",
    );
    let model_text = entity(32, text_geometry(2.5, None), SpaceId::Model, "AcDbText");
    let (mut app, mut session) = fixture(1, 100.0, vec![line, model_text]);
    let before = revision(&app);
    let pstscale = || {
        command(
            CommandId::Extended(ExtendedCommandId::PstScale),
            CommandPayload::None,
        )
    };

    let none = refusal(app.execute(&mut session, pstscale()));
    assert!(none.contains("pstscale.needs_selection"), "{none}");

    select(&mut session, &[31]);
    let not_text = refusal(app.execute(&mut session, pstscale()));
    assert!(not_text.contains("pstscale.not_text"), "{not_text}");

    select(&mut session, &[32]);
    let model = refusal(app.execute(&mut session, pstscale()));
    assert!(model.contains("pstscale.model_space"), "{model}");

    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let text = entity(
        30,
        text_geometry(2.5, None),
        SpaceId::Paper(LayoutId(1)),
        "AcDbText",
    );
    let (mut app, mut session) = fixture(0, 100.0, vec![text]);
    select(&mut session, &[30]);
    let no_viewport = refusal(app.execute(&mut session, pstscale()));
    assert!(
        no_viewport.contains("pstscale.no_viewport"),
        "{no_viewport}"
    );
}

// ---------------------------------------------------------- VPMAX / VPMIN ---
pub(crate) fn camera(app: &Application) -> Camera {
    app.workspace.viewports[&ViewportId(1)].camera
}
pub(crate) fn view_state(app: &Application) -> (Camera, ViewMode2d3d, WorkPlane) {
    let viewport = &app.workspace.viewports[&ViewportId(1)];
    (viewport.camera, viewport.view_mode, viewport.work_plane)
}

#[test]
pub(crate) fn mvsetup_links_a_frame_to_every_grid_viewport_and_undo_removes_them() {
    let (mut app, mut session) = empty_fixture(1);
    let restore_point = viewports(&app);
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::MvSetup),
                tokens(&["2", "2", "1:100"]),
            ),
        )
        .expect("MVSETUP writes a real grid");
    assert_eq!(codes(&outcome), vec!["mvsetup.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let stored = viewports(&app);
    assert_eq!(stored.len(), 4);
    let mut frames = Vec::new();
    for viewport in &stored {
        let frame = viewport.frame.expect("MVSETUP links a frame to every cell");
        frames.push(frame);
        let entity = drawing(&app).entity(frame).expect("frame entity exists");
        assert_eq!(entity.object.type_key, "AcDbViewport");
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(
            entity.geometry,
            SemanticGeometry::Polyline {
                points: viewport.clip.clone(),
                bulges: Vec::new(),
                closed: true,
                width: 0.0,
            }
        );
        assert!(outcome.objects.contains(&ObjectId(frame.0)));
    }
    assert_eq!(outcome.objects.len(), 4);

    undo(&mut app, &mut session);
    assert_eq!(viewports(&app), restore_point, "undo restores the old rows");
    for frame in frames {
        assert!(
            drawing(&app).entity(frame).is_none(),
            "undo removes the frames created with the grid"
        );
    }
    redo(&mut app, &mut session);
    assert_eq!(viewports(&app).len(), 4);
    assert!(viewports(&app)
        .iter()
        .all(|viewport| viewport.frame.is_some()));
}
