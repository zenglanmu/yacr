#![allow(unused_imports, unused_macros)]
use super::*;

/// A whole-entity and a face selection of the same object: the entity is a
/// flag and the face is the single overlay batch, so neither duplicates.
#[test]
pub(crate) fn a_face_and_its_entity_produce_one_overlay_batch_and_one_flag() {
    let db = mesh_insert_drawing();
    let selection =
        SelectionSet::from_refs([mesh_child_ref(None), mesh_child_ref(Some(face("face-a")))]);
    let overlay = selection_highlight(&db, &selection, DocumentId(2), stamp(), None);
    // Only the face-a batch; the whole entity is a flag, not a batch.
    assert_eq!(overlay.drawn(), 1);
    let scene = selection_entity_flags(&db, &flags_inputs(selection), DocumentId(2));
    assert_eq!(
        scene.flags,
        vec![(mesh_child_ref(None), cad_scene::FLAG_SELECTED)]
    );
}
#[test]
pub(crate) fn empty_preview_yields_no_batches() {
    let overlay = preview_overlay(None, DocumentId(1), true, &PreviewOptions::default());
    assert!(overlay.is_empty());
}
#[test]
pub(crate) fn measurement_preview_produces_n_minus_one_segments_and_markers() {
    let preview = MeasurementPreview {
        kind: crate::measure_tool::MeasurementToolKind::PolylineLength,
        points: vec![p(0.0, 0.0), p(1.0, 0.0), p(2.0, 1.0)],
        cursor: None,
        remaining: 0,
        ready: true,
    };
    let overlay = preview_overlay(
        Some(&preview),
        DocumentId(1),
        true,
        &PreviewOptions::default(),
    );
    // One polyline batch (3 chain points -> 2 segments -> 4 vertices) + one
    // marker batch.
    assert_eq!(overlay.drawn(), 2);
    assert_eq!(overlay.batches[0].vertices.len(), 4);
    assert_eq!(overlay.batches[0].vertices.len() % 2, 0);
    // 3 points -> 3 crosses -> 6 segments -> 12 vertices.
    assert_eq!(overlay.batches[1].vertices.len(), 12);
    assert_eq!(overlay.batches[0].color, MEASUREMENT_PREVIEW_COLOR);
    assert!(overlay.batches[0].draw_order >= PREVIEW_DRAW_ORDER);
    assert!(overlay.batches.iter().all(|b| !b.color_unresolved));
}
#[test]
pub(crate) fn measurement_cursor_extends_the_chain_to_the_last_point() {
    let preview = MeasurementPreview {
        kind: crate::measure_tool::MeasurementToolKind::Distance,
        points: vec![p(0.0, 0.0)],
        cursor: Some(p(5.0, 0.0)),
        remaining: 1,
        ready: false,
    };
    let overlay = preview_overlay(
        Some(&preview),
        DocumentId(1),
        true,
        &PreviewOptions::default(),
    );
    // Chain is [captured, cursor] -> 2 vertices; plus the captured marker.
    assert_eq!(overlay.drawn(), 2);
    assert_eq!(overlay.batches[0].vertices.len(), 2);
    assert_eq!(overlay.batches[0].vertices[1], [5.0, 0.0, 0.0]);
}
#[test]
pub(crate) fn cancelling_a_preview_makes_it_disappear() {
    let preview = MeasurementPreview {
        kind: crate::measure_tool::MeasurementToolKind::Distance,
        points: vec![p(0.0, 0.0), p(1.0, 0.0)],
        cursor: None,
        remaining: 0,
        ready: true,
    };
    let active = preview_overlay(
        Some(&preview),
        DocumentId(1),
        true,
        &PreviewOptions::default(),
    );
    assert!(!active.is_empty());
    let cancelled = preview_overlay(None, DocumentId(1), true, &PreviewOptions::default());
    assert!(cancelled.is_empty());
}
#[test]
pub(crate) fn overlay_fingerprint_tracks_sub_element_selection_and_cursor() {
    let mut a = OverlayInputs::default();
    let base = overlay_fingerprint(&a);
    a.selection = SelectionSet::from_refs([mesh_child_ref(Some(face("face-a")))]);
    let selected = overlay_fingerprint(&a);
    assert_ne!(base, selected);
    a.selection.replace([mesh_child_ref(Some(face("face-b")))]);
    assert_ne!(selected, overlay_fingerprint(&a));

    // An entity-level selection is the flags path: it must NOT change the
    // overlay fingerprint (so no overlay geometry is rebuilt/re-uploaded),
    // only the flags fingerprint.
    let mut entity_only = OverlayInputs::default();
    let overlay_before = overlay_fingerprint(&entity_only);
    let flags_before = entity_flags_fingerprint(&entity_only);
    entity_only.selection = SelectionSet::from_refs([block_child_ref(10)]);
    assert_eq!(overlay_fingerprint(&entity_only), overlay_before);
    assert_ne!(entity_flags_fingerprint(&entity_only), flags_before);

    let mut b = OverlayInputs {
        measurement: Some(MeasurementPreview {
            kind: crate::measure_tool::MeasurementToolKind::Distance,
            points: vec![p(0.0, 0.0)],
            cursor: None,
            remaining: 1,
            ready: false,
        }),
        ..OverlayInputs::default()
    };
    let no_cursor = overlay_fingerprint(&b);
    b.measurement.as_mut().unwrap().cursor = Some(p(1.0, 0.0));
    assert_ne!(no_cursor, overlay_fingerprint(&b));
    // Rebuilding with identical inputs is stable.
    assert_eq!(overlay_fingerprint(&b), overlay_fingerprint(&b));
}
#[test]
pub(crate) fn entity_flags_fingerprint_tracks_hover_and_hidden() {
    let base = entity_flags_fingerprint(&OverlayInputs::default());
    let hovered = OverlayInputs {
        hovered: SelectionSet::from_refs([block_child_ref(10)]),
        ..OverlayInputs::default()
    };
    let hidden = OverlayInputs {
        hidden: SelectionSet::from_refs([block_child_ref(10)]),
        ..OverlayInputs::default()
    };
    assert_ne!(entity_flags_fingerprint(&hovered), base);
    assert_ne!(entity_flags_fingerprint(&hidden), base);
    assert_ne!(
        entity_flags_fingerprint(&hovered),
        entity_flags_fingerprint(&hidden),
        "hover and hidden are distinct flag kinds"
    );
}
#[test]
pub(crate) fn overlay_fingerprint_tracks_each_visibility_flag() {
    let baseline = overlay_fingerprint(&OverlayInputs::default());
    let flips: [fn(&mut OverlayVisibility); 4] = [
        |v| v.axes = false,
        |v| v.grid = false,
        |v| v.selection_highlight = false,
        |v| v.snap_hints = false,
    ];
    for flip in flips {
        let mut inputs = OverlayInputs::default();
        flip(&mut inputs.visibility);
        assert_ne!(
            baseline,
            overlay_fingerprint(&inputs),
            "flipping a visibility flag must invalidate the overlay"
        );
    }
}
pub(crate) fn hint(kind: SnapHintKind, point: Point3) -> SnapHint {
    SnapCandidate {
        kind,
        point,
        space: SpaceId::Model,
        source: model_ref(1),
        secondary: None,
        precision: Precision::Analytic,
        geometry_source: cad_domain::GeometrySource::Analytic,
        logical_pixel_distance: 0.0,
    }
}
pub(crate) fn snap_hint_kinds() -> [SnapHintKind; 6] {
    [
        SnapKind::Endpoint,
        SnapKind::Midpoint,
        SnapKind::Center,
        SnapKind::Quadrant,
        SnapKind::Perpendicular,
        SnapKind::LocalIntersection,
    ]
}
/// Local (origin-relative) segment pairs of a `LineList` batch.
pub(crate) fn segment_pairs(batch: &RenderBatch) -> Vec<([f32; 3], [f32; 3])> {
    batch
        .vertices
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| (pair[0], pair[1]))
        .collect()
}
#[test]
pub(crate) fn empty_snap_hints_yield_no_batch() {
    let overlay = snap_hint_overlay(&[], DocumentId(1), &PreviewOptions::default());
    assert!(overlay.is_empty());
    assert_eq!(overlay.completeness, Completeness::Complete);
    assert!(overlay.diagnostics.is_empty());
}
#[test]
pub(crate) fn snap_hint_overlay_is_one_bounded_batch_above_the_cursor() {
    let hints = [
        hint(SnapKind::Endpoint, p(0.0, 0.0)),
        hint(SnapKind::Center, p(5.0, 0.0)),
    ];
    let overlay = snap_hint_overlay(&hints, DocumentId(1), &PreviewOptions::default());
    assert_eq!(overlay.drawn(), 1, "all hints share one bounded batch");
    let batch = &overlay.batches[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    assert_eq!(batch.color, SNAP_HINT_COLOR);
    assert_eq!(batch.draw_order, SNAP_HINT_DRAW_ORDER);
    // Above the pointer cursor so the pickbox can never paint over the marker.
    assert!(batch.draw_order > CURSOR_DRAW_ORDER);
    assert!(batch.draw_order > PREVIEW_DRAW_ORDER);
    // LineList: segment pairs are explicit; the count is even.
    assert_eq!(batch.vertices.len() % 2, 0);
    // Endpoint square (4) + center circle (12) segments.
    assert_eq!(segment_pairs(batch).len(), 4 + SNAP_HINT_CIRCLE_SEGMENTS);
    assert!(!batch.color_unresolved);
}
#[test]
pub(crate) fn each_snap_kind_produces_a_distinct_marker_shape() {
    let kinds = snap_hint_kinds();
    let mut shapes: Vec<Vec<[f32; 3]>> = Vec::new();
    for kind in kinds {
        let overlay = snap_hint_overlay(
            &[hint(kind, p(1.0, 2.0))],
            DocumentId(1),
            &PreviewOptions::default(),
        );
        assert_eq!(overlay.drawn(), 1, "{kind:?} must draw exactly one batch");
        let batch = &overlay.batches[0];
        let segments = segment_pairs(batch);
        assert!(!segments.is_empty(), "{kind:?} must emit segments");
        // Every marker is drawn around the hint point, not at the origin.
        for (a, b) in &segments {
            for vertex in [a, b] {
                let x = batch.local_origin.x + vertex[0] as f64;
                let y = batch.local_origin.y + vertex[1] as f64;
                assert!(
                    (x - 1.0).abs() <= 0.5 + 1e-9 && (y - 2.0).abs() <= 0.5 + 1e-9,
                    "{kind:?} vertex {vertex:?} off the marker centre"
                );
            }
        }
        // Local (origin-relative) vertices, directly comparable per kind.
        shapes.push(batch.vertices.clone());
    }
    for i in 0..shapes.len() {
        for j in (i + 1)..shapes.len() {
            assert_ne!(
                shapes[i],
                shapes[j],
                "snap kinds {} and {} must not share a marker shape",
                kinds[i].as_str(),
                kinds[j].as_str()
            );
        }
    }
}
#[test]
pub(crate) fn snap_hint_markers_scale_with_the_marker_size() {
    let small = snap_hint_overlay(
        &[hint(SnapKind::Endpoint, p(0.0, 0.0))],
        DocumentId(1),
        &PreviewOptions {
            marker_size: 0.25,
            ..PreviewOptions::default()
        },
    );
    let large = snap_hint_overlay(
        &[hint(SnapKind::Endpoint, p(0.0, 0.0))],
        DocumentId(1),
        &PreviewOptions {
            marker_size: 1.0,
            ..PreviewOptions::default()
        },
    );
    let extent = |overlay: &VisualOverlay| {
        overlay.batches[0]
            .vertices
            .iter()
            .map(|v| v[0].abs().max(v[1].abs()))
            .fold(0.0f32, f32::max)
    };
    assert!(extent(&large) > extent(&small));
}
#[test]
pub(crate) fn overlay_fingerprint_tracks_snap_hints() {
    let baseline = overlay_fingerprint(&OverlayInputs::default());
    let with_hint = OverlayInputs {
        snap_hints_input: vec![hint(SnapKind::Endpoint, p(0.0, 0.0))],
        ..OverlayInputs::default()
    };
    let hashed = overlay_fingerprint(&with_hint);
    assert_ne!(baseline, hashed);
    // The kind is part of the fingerprint even at the same point.
    let other_kind = OverlayInputs {
        snap_hints_input: vec![hint(SnapKind::Midpoint, p(0.0, 0.0))],
        ..OverlayInputs::default()
    };
    assert_ne!(hashed, overlay_fingerprint(&other_kind));
    // The point is part of the fingerprint even at the same kind.
    let other_point = OverlayInputs {
        snap_hints_input: vec![hint(SnapKind::Endpoint, p(1.0, 0.0))],
        ..OverlayInputs::default()
    };
    assert_ne!(hashed, overlay_fingerprint(&other_point));
    // Rebuilding with identical hints is stable.
    assert_eq!(hashed, overlay_fingerprint(&with_hint));
}
#[test]
pub(crate) fn axes_overlay_draws_a_symmetric_origin_cross_below_the_highlight() {
    let overlay = axes_overlay((p(-2.0, -3.0), p(4.0, 5.0)), DocumentId(1));
    assert_eq!(overlay.drawn(), 1);
    let batch = &overlay.batches[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    // Each axis is symmetric about the origin: X spans |-4|..|4| (the larger
    // absolute x bound), Y spans |-5|..|5|, so both arms of each axis are
    // equal regardless of which side the drawing sits on.
    assert_eq!(batch.vertices.len(), 4);
    assert_eq!(batch.local_origin, p(-4.0, 0.0));
    assert_eq!(batch.vertices[0], [0.0, 0.0, 0.0]);
    assert_eq!(batch.vertices[1], [8.0, 0.0, 0.0]);
    assert_eq!(batch.vertices[2], [4.0, -5.0, 0.0]);
    assert_eq!(batch.vertices[3], [4.0, 5.0, 0.0]);
    assert_eq!(batch.color, AXES_COLOR);
    assert!(batch.draw_order < 900_000);
    assert!(!batch.color_unresolved);
}
#[test]
pub(crate) fn snap_hints_false_suppresses_measurement_markers_but_keeps_the_chain() {
    let preview = MeasurementPreview {
        kind: crate::measure_tool::MeasurementToolKind::Distance,
        points: vec![p(0.0, 0.0), p(1.0, 0.0)],
        cursor: None,
        remaining: 0,
        ready: true,
    };
    let with = preview_overlay(
        Some(&preview),
        DocumentId(1),
        true,
        &PreviewOptions::default(),
    );
    // Rubber-band chain + point-marker crosses.
    assert_eq!(with.drawn(), 2);
    let without = preview_overlay(
        Some(&preview),
        DocumentId(1),
        false,
        &PreviewOptions::default(),
    );
    // The chain stays; only the cursor/snap crosses disappear.
    assert_eq!(without.drawn(), 1);
    assert_eq!(without.batches[0].topology, RenderTopology::Lines);
}
/// A four-segment rectangle on the work plane (the shape the host tessellates).
pub(crate) fn selection_box(crossing: bool) -> BoxSelectionPreview {
    BoxSelectionPreview {
        segments: vec![
            [p(0.0, 0.0), p(4.0, 0.0)],
            [p(4.0, 0.0), p(4.0, 3.0)],
            [p(4.0, 3.0), p(0.0, 3.0)],
            [p(0.0, 3.0), p(0.0, 0.0)],
        ],
        crossing,
    }
}
#[test]
pub(crate) fn window_box_is_one_blue_batch_at_the_box_selection_draw_order() {
    let selection = selection_box(false);
    let overlay = box_selection_overlay(&selection, DocumentId(1));
    assert_eq!(overlay.drawn(), 1, "the box shares one bounded batch");
    let batch = &overlay.batches[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    assert_eq!(batch.draw_order, BOX_SELECT_DRAW_ORDER);
    assert_eq!(batch.color, BOX_SELECT_WINDOW_COLOR);
    assert!(!batch.color_unresolved);
    // Segment count is preserved: two vertices per host segment, no markers.
    assert_eq!(segment_pairs(batch).len(), selection.segments.len());
    assert_eq!(
        batch.vertices.len(),
        selection.segments.len() * 2,
        "no point markers are invented"
    );
    assert!(
        batch.draw_order > cad_scene::HIGHLIGHT_DRAW_ORDER && batch.draw_order < PREVIEW_DRAW_ORDER,
        "the box band sits above the highlight and below the live preview"
    );
}
#[test]
pub(crate) fn crossing_box_is_green_at_the_same_draw_order() {
    let overlay = box_selection_overlay(&selection_box(true), DocumentId(1));
    assert_eq!(overlay.drawn(), 1);
    let batch = &overlay.batches[0];
    assert_eq!(batch.draw_order, BOX_SELECT_DRAW_ORDER);
    assert_eq!(batch.color, BOX_SELECT_CROSSING_COLOR);
    assert!(!batch.color_unresolved);
    assert_eq!(batch.vertices.len(), 8);
}
