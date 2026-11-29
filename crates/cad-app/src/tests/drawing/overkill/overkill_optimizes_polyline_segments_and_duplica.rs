#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn overkill_optimizes_polyline_segments_and_duplicate_standalone_segments() {
    let fixture = || {
        vec![
            ent(
                1,
                LayerId(0),
                SemanticGeometry::Polyline {
                    // One zero-length segment: the middle point is repeated.
                    points: vec![
                        p3(0.0, 0.0, 0.0),
                        p3(5.0, 0.0, 0.0),
                        p3(5.0, 0.0, 0.0),
                        p3(10.0, 0.0, 0.0),
                    ],
                    bulges: vec![0.0; 4],
                    closed: false,
                    width: 0.0,
                },
                0,
            ),
            // Exactly the polyline's first segment.
            ent(2, LayerId(0), line(0.0, 0.0, 5.0, 0.0), 1),
        ]
    };
    let polyline_points = |app: &Application| match geometry(app, 1).unwrap() {
        SemanticGeometry::Polyline { points, .. } => points.len(),
        other => panic!("expected a polyline, got {other:?}"),
    };

    let (mut app, mut session) = build(fixture());
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, OverkillSettings::default()).unwrap();
    assert_eq!(
        entity_count(&app),
        1,
        "the duplicate standalone line is gone"
    );
    assert_eq!(
        polyline_points(&app),
        3,
        "the zero-length segment was removed"
    );
    assert_eq!(undo_depth(&app), 1);

    // `Do Not Break Polylines` leaves the polyline object unchanged, while the
    // cross-object segment comparison still removes the standalone duplicate.
    let (mut app, mut session) = build(fixture());
    select(&mut session, &[1, 2]);
    let settings = OverkillSettings {
        do_not_break_polylines: true,
        ..OverkillSettings::default()
    };
    run(&mut app, &mut session, settings).unwrap();
    assert_eq!(entity_count(&app), 1);
    assert_eq!(polyline_points(&app), 4);

    // Optimisation off: neither pass runs.
    let (mut app, mut session) = build(fixture());
    select(&mut session, &[1, 2]);
    let settings = OverkillSettings {
        optimize_segments: false,
        ..OverkillSettings::default()
    };
    let outcome = run(&mut app, &mut session, settings).unwrap();
    assert!(codes(&outcome).contains(&"overkill.unchanged"));
    assert_eq!(entity_count(&app), 2);
    assert_eq!(polyline_points(&app), 4);
}
#[test]
pub(crate) fn overkill_reports_a_per_segment_bulge_layout_without_guessing() {
    let (mut app, mut session) = build(vec![ent(
        1,
        LayerId(0),
        SemanticGeometry::Polyline {
            points: vec![p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0), p3(5.0, 5.0, 0.0)],
            // Per-segment layout (n - 1 entries): not rewritten, reported.
            bulges: vec![0.5, 0.5],
            closed: false,
            width: 0.0,
        },
        0,
    )]);
    select(&mut session, &[1]);
    let outcome = run(&mut app, &mut session, OverkillSettings::default()).unwrap();
    assert!(codes(&outcome).contains(&"overkill.polyline_bulge_layout"));
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn overkill_refuses_unmodelled_comparisons_and_reports_the_named_noops() {
    for (mutate, code) in [
        (
            (|settings: &mut OverkillSettings| settings.ignore_thickness = false)
                as fn(&mut OverkillSettings),
            "overkill.thickness_not_modelled",
        ),
        (
            (|settings: &mut OverkillSettings| settings.ignore_plot_style = false)
                as fn(&mut OverkillSettings),
            "overkill.plot_style_not_modelled",
        ),
        (
            (|settings: &mut OverkillSettings| settings.ignore_material = false)
                as fn(&mut OverkillSettings),
            "overkill.material_not_modelled",
        ),
    ] {
        let (mut app, mut session) = build(vec![
            ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
            ent(2, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 1),
        ]);
        select(&mut session, &[1, 2]);
        let before = revision(&app);
        let mut settings = OverkillSettings::default();
        mutate(&mut settings);
        let error = run(&mut app, &mut session, settings).unwrap_err();
        assert!(
            matches!(error, CadError::Unsupported(ref reason) if reason.starts_with(code)),
            "expected {code}, got {error:?}"
        );
        assert_eq!(entity_count(&app), 2);
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
    }

    // `Maintain associative objects` is a named no-op, not a failure.
    let (mut app, mut session) = build(vec![
        ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
        ent(2, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 1),
    ]);
    select(&mut session, &[1, 2]);
    let settings = OverkillSettings {
        maintain_associative: true,
        ..OverkillSettings::default()
    };
    let outcome = run(&mut app, &mut session, settings).unwrap();
    assert!(codes(&outcome).contains(&"overkill.associative_noop"));
    assert!(codes(&outcome).contains(&"overkill.segment_width_not_modelled"));
    assert_eq!(entity_count(&app), 1);
}
#[test]
pub(crate) fn overkill_refuses_empty_selection_bad_tolerance_and_foreign_payloads() {
    let (mut app, mut session) = build(vec![ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0)]);
    let before = revision(&app);
    let error = run(&mut app, &mut session, OverkillSettings::default()).unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("overkill.selection"))
    );

    select(&mut session, &[1]);
    let settings = OverkillSettings {
        tolerance: -1.0,
        ..OverkillSettings::default()
    };
    let error = run(&mut app, &mut session, settings).unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("overkill.tolerance"))
    );

    // A ref that does not resolve is a named refusal, not a silent skip.
    select(&mut session, &[999]);
    let error = run(&mut app, &mut session, OverkillSettings::default()).unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("overkill.target_missing"))
    );

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Overkill,
                CommandPayload::SelectionTool(Box::new(SelectionToolPayload::SetByLayer(
                    SetByLayerSettings::default(),
                ))),
            ),
        )
        .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("overkill.invalid_payload"))
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn overkill_is_refused_in_viewer_mode() {
    let (mut app, mut session) = build(vec![
        ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
        ent(2, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 1),
    ]);
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    select(&mut viewer, &[1, 2]);
    let before = revision(&app);
    let error = run(&mut app, &mut viewer, OverkillSettings::default()).unwrap_err();
    assert_eq!(error, CadError::PermissionDenied);
    assert_eq!(entity_count(&app), 2);
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    let _ = &mut session;
}
