#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn event_types_are_kebab_case_and_the_envelope_is_frozen() {
    let cases = [
        (
            CadEventKind::CommandAdmitted {
                command: "LINE".to_string(),
            },
            serde_json::json!({"revision": 1, "type": "command-admitted", "command": "LINE"}),
        ),
        (
            CadEventKind::CommandRejected {
                command: "ZOOM".to_string(),
                code: "zoom.argument_required".to_string(),
            },
            serde_json::json!({"revision": 1, "type": "command-rejected", "command": "ZOOM", "code": "zoom.argument_required"}),
        ),
        (
            CadEventKind::SelectionChanged {
                count: 2,
                empty: false,
            },
            serde_json::json!({"revision": 1, "type": "selection-changed", "count": 2, "empty": false}),
        ),
        (
            CadEventKind::ToolStep {
                tool: "line".to_string(),
                step: 2,
            },
            serde_json::json!({"revision": 1, "type": "tool-step", "tool": "line", "step": 2}),
        ),
        (
            CadEventKind::DocumentOpened {
                label: "plan.dwg".to_string(),
            },
            serde_json::json!({"revision": 1, "type": "document-opened", "label": "plan.dwg"}),
        ),
        (
            CadEventKind::DocumentClosed,
            serde_json::json!({"revision": 1, "type": "document-closed"}),
        ),
        (
            CadEventKind::ErrorRaised {
                error: "boom".to_string(),
            },
            serde_json::json!({"revision": 1, "type": "error-raised", "error": "boom"}),
        ),
        (
            CadEventKind::PopupChanged { popup: None },
            serde_json::json!({"revision": 1, "type": "popup-changed", "popup": null}),
        ),
        (
            CadEventKind::EventsDropped { count: 3 },
            serde_json::json!({"revision": 1, "type": "events-dropped", "count": 3}),
        ),
    ];
    for (kind, expected) in cases {
        let event = CadEvent { revision: 1, kind };
        assert_eq!(serde_json::to_value(&event).expect("serializes"), expected);
    }
}
pub(crate) fn cad_tool(key: &str, points: usize) -> super::super::super::status::CadTool {
    super::super::super::status::CadTool {
        key: key.to_string(),
        points,
        ready: false,
        open_ended: false,
        awaiting_text: false,
        text_prefill: None,
        hatch_pick: None,
        slice_plane: None,
        params: super::super::super::status::CadToolParams {
            sides: None,
            fillet_radius: None,
            chamfer_distance_a: None,
            chamfer_distance_b: None,
            array_rows: None,
            array_columns: None,
            array_row_spacing: None,
            array_column_spacing: None,
            array_items: None,
            array_fill_angle: None,
            array_rotate_items: None,
            align_scale: None,
            align_pairs: None,
            break_first_point: None,
            divide_use_block: None,
            divide_align_block: None,
            hatch_pattern_type: None,
            hatch_pattern: None,
            hatch_spacing: None,
            hatch_angle: None,
            hatch_double: None,
            hatch_style: None,
            hatch_gradient_kind: None,
            hatch_gradient_angle: None,
            hatch_gradient_color_a: None,
            hatch_gradient_color_b: None,
            text_height: None,
            text_rotation: None,
            mtext_attachment: None,
            divide_segments: None,
            lengthen_mode: None,
            lengthen_value: None,
            scale_text_factor: None,
            dim_rotation: None,
            polyline_width: None,
            stretch_window: None,
            line_length: None,
            line_angle: None,
            rect_width: None,
            rect_height: None,
            circle_radius: None,
            circle_sides: None,
            rotate_angle: None,
            move_distance: None,
            move_array_count: None,
            move_array_mode: None,
            scale_factor: None,
            offset_distance: None,
            press_pull_distance: None,
            extrude_distance: None,
            extrude_symmetric: None,
        },
    }
}
#[test]
pub(crate) fn volatile_fields_do_not_make_a_status_semantically_different() {
    let previous = status();
    let mut volatile = status();
    volatile.frame_count = 99;
    volatile.cursor_world = Some([1.5, -2.25, 0.0]);
    assert!(same_status_ignoring_volatile(&previous, &volatile));
    assert!(same_status_ignoring_volatile(&volatile, &previous));
    assert!(cursor_changed(&previous, &volatile));
    // A volatile-only diff derives no semantic event.
    assert!(derive_batch(Some(&previous), &volatile).is_empty());

    // Every semantic field is still a difference.
    for mutate in [
        |status: &mut CadStatus| status.loading = true,
        |status: &mut CadStatus| status.error = Some("boom".to_string()),
        |status: &mut CadStatus| status.document_label = Some("plan.dwg".to_string()),
        |status: &mut CadStatus| status.entity_count = Some(4),
        |status: &mut CadStatus| status.selection.count = 2,
    ] {
        let mut next = previous.clone();
        mutate(&mut next);
        if next == previous {
            continue;
        }
        assert!(
            !same_status_ignoring_volatile(&previous, &next),
            "a semantic change must still require a full status: {next:?}"
        );
    }

    // One volatile field alone is enough for cursor-changed.
    let mut frames = previous.clone();
    frames.frame_count += 1;
    assert!(cursor_changed(&previous, &frames));
    let mut moved = previous.clone();
    moved.cursor_world = Some([5.0, 6.0, 7.0]);
    assert!(cursor_changed(&previous, &moved));
    assert!(!cursor_changed(&previous, &previous));
}
#[test]
pub(crate) fn scene_load_progress_is_coalesced_but_phase_changes_are_semantic() {
    let mut previous = status();
    previous.scene_load = Some(crate::session::CadSceneLoad {
        phase: crate::session::SCENE_LOAD_PAGINATING.to_string(),
        done: 11,
        total: Some(100),
        unit: crate::session::SCENE_LOAD_UNIT.to_string(),
        complete: false,
        paused: false,
    });
    // Within the same 10% bucket the per-page `done` change is coalesced.
    let mut same_bucket = previous.clone();
    same_bucket.scene_load.as_mut().unwrap().done = 19;
    assert!(same_status_ignoring_volatile(&previous, &same_bucket));
    // Crossing a bucket is a status update (the payload carries the real value).
    let mut next_bucket = previous.clone();
    next_bucket.scene_load.as_mut().unwrap().done = 21;
    assert!(!same_status_ignoring_volatile(&previous, &next_bucket));
    // A phase change is always semantic even at the same cursor.
    let mut paused = previous.clone();
    paused.scene_load.as_mut().unwrap().phase = crate::session::SCENE_LOAD_PAUSED.to_string();
    paused.scene_load.as_mut().unwrap().paused = true;
    assert!(!same_status_ignoring_volatile(&previous, &paused));
    // Completing is a transition, never missed by the coalescing.
    let mut complete = previous.clone();
    complete.scene_load.as_mut().unwrap().complete = true;
    complete.scene_load.as_mut().unwrap().phase = crate::session::SCENE_LOAD_COMPLETE.to_string();
    assert!(!same_status_ignoring_volatile(&previous, &complete));
}
#[test]
pub(crate) fn document_ready_is_derived_once_from_the_transition_and_never_by_derive_batch() {
    let mut previous = status();
    previous.document_ready = false;
    let mut ready = status();
    ready.document_ready = true;
    ready.document_label = Some("plan.dwg".to_string());
    ready.entity_count = Some(7);
    ready.open_summary = Some(CadOpenSummary::new(
        "plan.dwg".to_string(),
        7,
        CadVendorSummary::new("ok", 3, vec!["vendor.note".to_string()]),
    ));

    let event = derive_open_ready(&previous, &ready).expect("the transition emits once");
    assert!(matches!(
        &event,
        CadEventKind::DocumentReady { label, entities, vendor }
            if label == "plan.dwg"
                && *entities == 7
                && vendor.status == "ok"
                && vendor.applied == 3
                && vendor.diagnostics == vec!["vendor.note".to_string()]
    ));
    assert_eq!(
        serde_json::to_value(CadEvent {
            revision: 1,
            kind: event,
        })
        .expect("serializes"),
        serde_json::json!({
            "revision": 1,
            "type": "document-ready",
            "label": "plan.dwg",
            "entities": 7,
            "vendor": {"status": "ok", "applied": 3, "diagnostics": ["vendor.note"]},
        })
    );

    // A ready document that stays ready never re-emits: one event per install.
    assert!(derive_open_ready(&ready, &ready).is_none());
    // It is never part of the generic diff, so the carrier owns the ordering.
    assert!(!kinds(&derive_batch(Some(&previous), &ready)).contains(&"document-ready"));

    // No retained summary: the fallback reports the honest label/count and that
    // no vendor pass ran, instead of a fabricated `ok`.
    let mut fallback = ready.clone();
    fallback.open_summary = None;
    let event = derive_open_ready(&previous, &fallback).expect("the transition still emits");
    assert!(matches!(
        &event,
        CadEventKind::DocumentReady { label, entities, vendor }
            if label == "plan.dwg" && *entities == 7 && vendor.status == "none"
    ));
}
#[test]
pub(crate) fn an_orbit_is_a_volatile_view_change_not_a_semantic_status_change() {
    let mut previous = status();
    previous.view = Some(CadViewOrientation {
        mode: "3d".to_string(),
        projection: "perspective".to_string(),
        eye: [0.0, -10.0, 5.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
    });
    let mut orbited = previous.clone();
    orbited.view = Some(CadViewOrientation {
        mode: "3d".to_string(),
        projection: "perspective".to_string(),
        eye: [10.0, 0.0, 5.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
    });
    // The orbit must not re-render the whole shell...
    assert!(same_status_ignoring_volatile(&previous, &orbited));
    assert!(derive_batch(Some(&previous), &orbited).is_empty());
    // ...but it must reach the consumer through the volatile frame.
    assert!(cursor_changed(&previous, &orbited));

    // A missing view is just as volatile: a document close/open transition
    // carries the basis change through the same frame.
    let mut no_view = previous.clone();
    no_view.view = None;
    assert!(same_status_ignoring_volatile(&previous, &no_view));
    assert!(cursor_changed(&previous, &no_view));
}
#[test]
pub(crate) fn a_cursor_changed_event_has_the_frozen_field_names_and_tag() {
    let event = CadEvent {
        revision: 17,
        kind: CadEventKind::CursorChanged {
            cursor_world: Some([1.0, 2.0, 0.5]),
            frame_count: 42,
            view: None,
        },
    };
    assert_eq!(
        serde_json::to_value(&event).expect("serializes"),
        serde_json::json!({
            "revision": 17,
            "type": "cursor-changed",
            "cursorWorld": [1.0, 2.0, 0.5],
            "frameCount": 42,
            "view": null,
        })
    );
    let absent = CadEvent {
        revision: 18,
        kind: CadEventKind::CursorChanged {
            cursor_world: None,
            frame_count: 43,
            view: None,
        },
    };
    assert_eq!(
        serde_json::to_value(&absent).expect("serializes"),
        serde_json::json!({
            "revision": 18,
            "type": "cursor-changed",
            "cursorWorld": null,
            "frameCount": 43,
            "view": null,
        })
    );

    // An orbit rides the same frame with the real orientation.
    let orbited = CadEvent {
        revision: 19,
        kind: CadEventKind::CursorChanged {
            cursor_world: None,
            frame_count: 44,
            view: Some(CadViewOrientation {
                mode: "3d".to_string(),
                projection: "perspective".to_string(),
                eye: [1.0, 2.0, 3.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 0.0, 1.0],
            }),
        },
    };
    assert_eq!(
        serde_json::to_value(&orbited).expect("serializes"),
        serde_json::json!({
            "revision": 19,
            "type": "cursor-changed",
            "cursorWorld": null,
            "frameCount": 44,
            "view": {
                "mode": "3d",
                "projection": "perspective",
                "eye": [1.0, 2.0, 3.0],
                "target": [0.0, 0.0, 0.0],
                "up": [0.0, 0.0, 1.0],
            },
        })
    );
}
