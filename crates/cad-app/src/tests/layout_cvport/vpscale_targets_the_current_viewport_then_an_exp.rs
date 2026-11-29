#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn vpscale_targets_the_current_viewport_then_an_explicit_index() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    create_viewports(&mut app, &mut session, 3);
    cvport(&mut app, &mut session, 2);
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
        .expect("VPSCALE rescales the current viewport");
    assert_eq!(codes(&outcome), vec!["vpscale.applied"]);
    assert!(
        outcome.diagnostics[0].message.contains("viewport 1"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    // paper/drawing = 1/50, so the stored paper→model diagonal is 50.
    assert_eq!(layout.viewports[1].model_to_paper.matrix[0][0], 50.0);
    assert_eq!(layout.viewports[1].model_to_paper.matrix[1][1], 50.0);
    assert_eq!(
        layout.viewports[0].model_to_paper.matrix[0][0], 1.0,
        "the other viewports keep their scale"
    );
    assert_eq!(
        layout.viewports[2].model_to_paper.matrix[0][0], 1.0,
        "the other viewports keep their scale"
    );
    // The model anchor of the target is the same one the pre-scale transform
    // showed at its clip centre (a grid cell centred on the model origin).
    let view = cad_representation::viewport_transform(&layout.viewports[1]);
    match view {
        cad_representation::ViewportState::Supported(view) => {
            assert_eq!(view.model_anchor, point(0.0, 0.0));
            assert!((view.paper_per_model - 0.02).abs() < 1e-12);
        }
        other => panic!("the scaled viewport must stay supported, got {other:?}"),
    }

    // An explicit index wins over the marker.
    app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "1:100".into(),
                viewport: Some(2),
            }),
        ),
    )
    .expect("VPSCALE with an explicit index targets that viewport");
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(layout.viewports[2].model_to_paper.matrix[0][0], 100.0);
    assert_eq!(
        layout.viewports[1].model_to_paper.matrix[0][0], 50.0,
        "the current viewport was not retargeted"
    );

    // Out of range refuses by name and writes nothing.
    let after = revision(&app);
    let out_of_range = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "1:100".into(),
                viewport: Some(3),
            }),
        ),
    ));
    assert!(
        out_of_range.contains("vpscale.unknown_viewport"),
        "{out_of_range}"
    );
    assert_eq!(revision(&app), after);
}

// ----------------------------------------------------------------- VPCLIP ---
#[test]
pub(crate) fn vpclip_targets_the_current_viewport_and_an_explicit_index_wins() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    create_viewports(&mut app, &mut session, 3);
    cvport(&mut app, &mut session, 2);
    let before = revision(&app);

    let polygon = vec![
        point(-5.0, -5.0),
        point(5.0, -5.0),
        point(5.0, 5.0),
        point(-5.0, 5.0),
    ];
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::VpClip,
                layout_payload(LayoutPayload::ClipPolygon {
                    points: polygon.clone(),
                    viewport: None,
                }),
            ),
        )
        .expect("VPCLIP clips the current viewport");
    assert_eq!(codes(&outcome), vec!["vpclip.applied_polygon"]);
    assert!(
        outcome.diagnostics[0].message.contains("viewport 1"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(
        layout.viewports[1].clip, polygon,
        "the clip landed on the current viewport only"
    );
    assert_eq!(
        layout.viewports[0].clip.len(),
        4,
        "the other viewports keep their clip"
    );
    assert_eq!(layout.viewports[2].clip.len(), 4);

    // Explicit index overrides the marker.
    let rect_min = point(1.0, 1.0);
    let rect_max = point(3.0, 3.0);
    app.execute(
        &mut session,
        command(
            CommandId::VpClip,
            layout_payload(LayoutPayload::ClipRect {
                min: rect_min,
                max: rect_max,
                viewport: Some(2),
            }),
        ),
    )
    .expect("VPCLIP RECT with an explicit index targets that viewport");
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(
        layout.viewports[2].clip,
        vec![
            point(1.0, 1.0),
            point(3.0, 1.0),
            point(3.0, 3.0),
            point(1.0, 3.0),
        ]
    );
    assert_eq!(
        layout.viewports[1].clip, polygon,
        "current viewport untouched"
    );

    let after = revision(&app);
    let out_of_range = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpClip,
            layout_payload(LayoutPayload::ClipRect {
                min: rect_min,
                max: rect_max,
                viewport: Some(9),
            }),
        ),
    ));
    assert!(
        out_of_range.contains("vpclip.unknown_viewport"),
        "{out_of_range}"
    );
    assert_eq!(revision(&app), after, "a refusal writes nothing");

    undo(&mut app, &mut session);
    let layout = drawing(&app).layout(LayoutId(1)).expect("layout exists");
    assert_eq!(
        layout.viewports[2].clip.len(),
        4,
        "undo restores the explicit-index write"
    );
    assert_eq!(layout.viewports[1].clip, polygon, "the first write stands");
}
/// `LAYVPI <layer>[,...]`: the no-index (every viewport except the current) form.
pub(crate) fn layvpi_command(layers: &[&str]) -> Command {
    command(
        CommandId::LayVpi,
        layout_payload(LayoutPayload::FreezeViewportLayers {
            layers: layers.iter().map(|name| (*name).to_string()).collect(),
        }),
    )
}
#[test]
pub(crate) fn layvpi_without_an_index_excludes_the_current_viewport_and_round_trips() {
    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    create_viewports(&mut app, &mut session, 3);
    // The middle viewport is the current one: it must be the only one left out.
    cvport(&mut app, &mut session, 2);
    let before = revision(&app);
    let depth = undo_depth(&app);

    let outcome = app
        .execute(&mut session, layvpi_command(&["WALLS"]))
        .expect("LAYVPI freezes every viewport except the current one");
    assert_eq!(codes(&outcome), vec!["layvpi.frozen"]);
    assert!(outcome.diagnostics[0].message.contains("WALLS"));
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("except the current one"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "exactly one undo step");
    assert_eq!(viewport_override(&app, 1, 0), Some(true));
    assert_eq!(
        viewport_override(&app, 1, 1),
        None,
        "the current viewport (CVPORT 2) is excluded"
    );
    assert_eq!(viewport_override(&app, 1, 2), Some(true));
    assert_eq!(
        viewport_override(&app, 2, 0),
        None,
        "other layout untouched"
    );
    assert!(drawing(&app).layer(LayerId(1)).unwrap().visible);

    undo(&mut app, &mut session);
    assert_eq!(viewport_override(&app, 1, 0), None, "undo restores the map");
    redo(&mut app, &mut session);
    assert_eq!(
        viewport_override(&app, 1, 0),
        Some(true),
        "redo reapplies it"
    );
}
#[test]
pub(crate) fn layvpi_refusals_and_the_unchanged_case_write_nothing() {
    let (mut empty, mut empty_session) = fixture(&[(1, "Sheet1", false)]);
    switch_to(&mut empty, &mut empty_session, "Sheet1");
    let empty_before = revision(&empty);
    let no_viewport = refusal(empty.execute(&mut empty_session, layvpi_command(&["WALLS"])));
    assert!(no_viewport.contains("layvpi.no_viewport"), "{no_viewport}");
    assert_eq!(revision(&empty), empty_before);
    assert!(!undo_available(&empty), "a refusal records nothing");

    // A single-viewport layout cannot exclude its own only viewport: the
    // no-argument form refuses by name instead of freezing everywhere.
    let (mut single, mut single_session) = standard_fixture();
    switch_to(&mut single, &mut single_session, "Sheet1");
    let single_before = revision(&single);
    let only = refusal(single.execute(&mut single_session, layvpi_command(&["WALLS"])));
    assert!(only.contains("layvpi.no_other_viewport"), "{only}");
    assert_eq!(revision(&single), single_before);
    assert!(!undo_available(&single), "a refusal records nothing");
    // The explicit-index form is the documented way to freeze that viewport.
    let targeted = single
        .execute(
            &mut single_session,
            command(
                CommandId::LayVpi,
                layout_payload(LayoutPayload::FreezeViewportLayersIn {
                    layers: vec!["WALLS".into()],
                    viewport: 0,
                }),
            ),
        )
        .expect("the explicit-index form still freezes one viewport");
    assert_eq!(codes(&targeted), vec!["layvpi.frozen"]);
    assert_eq!(viewport_override(&single, 1, 0), Some(true));

    let (mut app, mut session) = standard_fixture();
    switch_to(&mut app, &mut session, "Sheet1");
    create_viewports(&mut app, &mut session, 3);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let unknown = refusal(app.execute(&mut session, layvpi_command(&["NOPE"])));
    assert!(unknown.contains("layvpi.unknown_layer"), "{unknown}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth, "a refusal records nothing");

    app.execute(&mut session, layvpi_command(&["WALLS"]))
        .expect("the first LAYVPI writes");
    let written = revision(&app);
    let depth = undo_depth(&app);
    let outcome = app
        .execute(&mut session, layvpi_command(&["WALLS"]))
        .expect("a repeated LAYVPI is a declared no-op");
    assert_eq!(codes(&outcome), vec!["layvpi.unchanged"]);
    assert_eq!(revision(&app), written, "no revision bump");
    assert_eq!(undo_depth(&app), depth, "no new undo step");
}
