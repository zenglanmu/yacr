#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn flags_only_refresh_republishes_flags_without_touching_the_scene() {
    use crate::selection::{model_ref, SelectionSet};
    let db = db_with_line();
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    let empty = overlays_without_reference();
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &empty,
        )
        .unwrap();
    let before = controller.ready.as_ref().unwrap().clone();
    assert!(before.entity_flags.is_empty());

    let overlays = OverlayInputs {
        selection: SelectionSet::from_refs([model_ref(DocumentId(73), cad_domain::EntityId(1))]),
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    };
    assert!(
        controller.refresh_flags_only(Some(&db), DocumentId(73), &overlays),
        "a selection change re-resolves the flags"
    );
    let after = controller.ready.as_ref().unwrap();
    assert_eq!(
        after.entity_flags,
        vec![(
            model_ref(DocumentId(73), cad_domain::EntityId(1)),
            cad_scene::FLAG_SELECTED
        )]
    );
    assert_eq!(
        after.revision, before.revision,
        "a flags-only refresh must not advance the scene revision"
    );
    assert_eq!(after.base_revision, before.base_revision);
    assert!(after.base.same_as(&before.base));
    assert!(Arc::ptr_eq(&after.highlight, &before.highlight));
    assert!(
        after.flags_revision > before.flags_revision,
        "the flags revision advances on a flags-only refresh"
    );

    // The same inputs are a no-op (nothing is republished).
    let revision = controller.ready.as_ref().unwrap().flags_revision;
    assert!(!controller.refresh_flags_only(Some(&db), DocumentId(73), &overlays));
    assert_eq!(controller.ready.as_ref().unwrap().flags_revision, revision);
}
#[test]
pub(crate) fn preview_change_rebuilds_only_the_highlight_overlay_and_cancel_clears_it() {
    use crate::measure_tool::{MeasurementPreview, MeasurementToolKind};
    let db = db_with_line();
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    let overlays = overlays_without_reference();
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    let base = controller.ready.as_ref().unwrap().base.clone();

    let active = OverlayInputs {
        measurement: Some(MeasurementPreview {
            kind: MeasurementToolKind::Distance,
            points: vec![cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }],
            cursor: Some(cad_domain::Point3 {
                x: 4.0,
                y: 0.0,
                z: 0.0,
            }),
            remaining: 1,
            ready: false,
        }),
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    };
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &active,
        )
        .unwrap();
    let with_preview = controller.ready.as_ref().unwrap();
    assert!(base.same_as(&with_preview.base));
    // One rubber-band chain (2 vertices) + one marker batch (4 vertices).
    assert_eq!(with_preview.highlight.added.len(), 2);

    // Cancelling (None) makes the preview overlay disappear.
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays_without_reference(),
        )
        .unwrap();
    assert!(controller
        .ready
        .as_ref()
        .unwrap()
        .highlight
        .added
        .is_empty());
}
pub(crate) fn snap_hint(kind: cad_measure::SnapKind, point: cad_domain::Point3) -> SnapHint {
    cad_measure::SnapCandidate {
        kind,
        point,
        space: cad_domain::SpaceId::Model,
        source: cad_domain::SelectionRef {
            document: DocumentId(73),
            entity: cad_domain::EntityId(1),
            instance: cad_domain::InstancePath::default(),
            sub_element: None,
        },
        secondary: None,
        precision: cad_domain::Precision::Analytic,
        geometry_source: cad_domain::GeometrySource::Analytic,
        logical_pixel_distance: 0.0,
    }
}
#[test]
pub(crate) fn snap_hints_draw_only_when_enabled_and_keep_the_base() {
    let db = db_with_line();
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();

    let off = OverlayInputs {
        snap_hints_input: vec![snap_hint(
            cad_measure::SnapKind::Endpoint,
            cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )],
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            snap_hints: false,
            selection_highlight: false,
        },
        ..OverlayInputs::default()
    };
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &off,
        )
        .unwrap();
    let base = controller.ready.as_ref().unwrap().base.clone();
    assert!(
        controller
            .ready
            .as_ref()
            .unwrap()
            .highlight
            .added
            .is_empty(),
        "snap_hints off must draw no snap-hint batch even when hints are fed"
    );

    let on = OverlayInputs {
        snap_hints_input: vec![
            snap_hint(
                cad_measure::SnapKind::Endpoint,
                cad_domain::Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
            snap_hint(
                cad_measure::SnapKind::Center,
                cad_domain::Point3 {
                    x: 5.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
        ],
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            snap_hints: true,
            selection_highlight: false,
        },
        ..OverlayInputs::default()
    };
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &on,
        )
        .unwrap();
    let after = controller.ready.as_ref().unwrap();
    assert!(
        base.same_as(&after.base),
        "snap hints must not rebuild the base drawing"
    );
    assert_eq!(
        after.highlight.added.len(),
        1,
        "one bounded snap-hint batch"
    );
    assert_eq!(
        after.highlight.added[0].draw_order,
        crate::render_scene::SNAP_HINT_DRAW_ORDER
    );
    assert!(
        after.highlight.added[0].draw_order > crate::render_scene::CURSOR_DRAW_ORDER,
        "the snap marker draws above the pointer cursor so the pickbox cannot hide it"
    );

    // Clearing the hints removes the batch but keeps the base.
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays_without_reference(),
        )
        .unwrap();
    let cleared = controller.ready.as_ref().unwrap();
    assert!(cleared.highlight.added.is_empty());
    assert!(base.same_as(&cleared.base));
}
#[test]
pub(crate) fn disabling_the_selection_highlight_omits_the_selection_flags() {
    use crate::selection::{model_ref, SelectionSet};
    let db = db_with_line();
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    let hidden = OverlayInputs {
        selection: SelectionSet::from_refs([model_ref(DocumentId(73), cad_domain::EntityId(1))]),
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            selection_highlight: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    };
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &hidden,
        )
        .unwrap();
    let ready = controller.ready.as_ref().unwrap();
    assert!(
        ready.highlight.added.is_empty(),
        "a non-empty selection with selection_highlight off must draw nothing"
    );
    assert!(
        ready.entity_flags.is_empty(),
        "selection_highlight off must also clear the selected flags"
    );
}
#[test]
pub(crate) fn axes_and_grid_appear_only_when_enabled_and_keep_the_base() {
    let db = db_with_line();
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    let off = overlays_without_reference();
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &off,
        )
        .unwrap();
    let base = controller.ready.as_ref().unwrap().base.clone();
    assert!(controller
        .ready
        .as_ref()
        .unwrap()
        .highlight
        .added
        .is_empty());

    let on = OverlayInputs {
        visibility: OverlayVisibility {
            selection_highlight: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    };
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &on,
        )
        .unwrap();
    let after = controller.ready.as_ref().unwrap();
    assert!(
        base.same_as(&after.base),
        "reference overlays must not rebuild the base drawing"
    );
    assert!(!after.highlight.added.is_empty());
    assert!(after
        .highlight
        .added
        .iter()
        .all(|b| b.draw_order > 0 && b.draw_order < 900_000));
    assert!(after
        .highlight
        .added
        .iter()
        .any(|b| b.draw_order == AXES_GRID_DRAW_ORDER));
}
#[test]
pub(crate) fn axes_without_bounds_report_a_diagnostic_instead_of_pretending() {
    let db = DrawingDatabaseBuilder::new(DatabaseId(9)).finish().unwrap();
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    let on = OverlayInputs {
        visibility: OverlayVisibility {
            selection_highlight: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    };
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &on,
        )
        .unwrap();
    let ready = controller.ready.as_ref().unwrap();
    assert!(ready.highlight.added.is_empty());
    assert!(ready
        .highlight_diagnostics
        .iter()
        .any(|d| d.code == "overlay.bounds-unavailable"));
    assert!(matches!(
        ready.highlight_completeness,
        cad_domain::Completeness::Partial(_)
    ));
}
