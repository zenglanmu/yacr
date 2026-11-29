#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn empty_box_segments_yield_no_batch_and_empty_inputs() {
    let empty = BoxSelectionPreview {
        segments: Vec::new(),
        crossing: false,
    };
    let overlay = box_selection_overlay(&empty, DocumentId(1));
    assert!(overlay.is_empty(), "not an empty batch");
    assert!(overlay.diagnostics.is_empty());
    let inputs = OverlayInputs {
        selection_box: Some(empty),
        ..OverlayInputs::default()
    };
    assert!(
        !inputs.is_empty(),
        "a present box input participates in `OverlayInputs::is_empty`"
    );
}
#[test]
pub(crate) fn overlay_fingerprint_tracks_every_box_endpoint() {
    let baseline = overlay_fingerprint(&OverlayInputs::default());
    let with_box = OverlayInputs {
        selection_box: Some(selection_box(false)),
        ..OverlayInputs::default()
    };
    let hashed = overlay_fingerprint(&with_box);
    assert_ne!(baseline, hashed);

    // Moving exactly one endpoint (the live cursor while dragging) must
    // invalidate the transient overlay.
    let mut moved = selection_box(false);
    moved.segments[1][1].x += 0.5;
    let moved_inputs = OverlayInputs {
        selection_box: Some(moved),
        ..OverlayInputs::default()
    };
    assert_ne!(hashed, overlay_fingerprint(&moved_inputs));

    // Crossing vs WINDOW is a colour change, so it is part of the fingerprint.
    let crossing = OverlayInputs {
        selection_box: Some(selection_box(true)),
        ..OverlayInputs::default()
    };
    assert_ne!(hashed, overlay_fingerprint(&crossing));

    // Rebuilding with identical inputs is stable.
    assert_eq!(hashed, overlay_fingerprint(&with_box));
}
#[test]
pub(crate) fn entity_flags_fingerprint_ignores_the_box_selection() {
    let baseline = entity_flags_fingerprint(&OverlayInputs::default());
    let with_box = OverlayInputs {
        selection_box: Some(selection_box(true)),
        ..OverlayInputs::default()
    };
    assert_eq!(
        baseline,
        entity_flags_fingerprint(&with_box),
        "the box is live gesture feedback, not an entity flag"
    );
}
