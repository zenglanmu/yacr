#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn default_osm_mode_4133_keeps_endpoint_and_filters_midpoint() {
    let controller = controller_with_single_line();
    assert_eq!(controller.osnap_mode(), 4133);
    assert_eq!(controller.session.osnap_mode(), 4133);
    // Endpoint (bit 1) is on in AutoCAD 2024's initial 4133.
    let candidate = controller
        .resolve_snap(p(0.0, 5.0))
        .unwrap()
        .expect("endpoint is enabled by default");
    assert_eq!(candidate.kind, cad_measure::SnapKind::Endpoint);
    assert_eq!(candidate.point, p(0.0, 0.0));
    // At the midpoint the raw candidate set contains Midpoint/Perpendicular,
    // but neither bit (2 / 128) is on in 4133.
    let drawing = controller.drawing().unwrap();
    let raw = snap_candidates_near(
        &drawing,
        controller.document_id,
        p(50.0, 5.0),
        1.0,
        SpaceId::Model,
    )
    .unwrap();
    assert!(
        raw.iter()
            .any(|candidate| candidate.kind == cad_measure::SnapKind::Midpoint),
        "{raw:?}"
    );
    assert!(controller.resolve_snap(p(50.0, 5.0)).unwrap().is_none());
}

#[test]
pub(crate) fn turning_on_the_midpoint_bit_makes_midpoint_resolve_and_hint() {
    let mut controller = controller_with_single_line();
    controller
        .set_osnap_mode(4133 | crate::SessionState::OSMODE_MIDPOINT)
        .unwrap();
    let candidate = controller
        .resolve_snap(p(50.0, 5.0))
        .unwrap()
        .expect("midpoint is enabled by bit 2");
    assert_eq!(candidate.kind, cad_measure::SnapKind::Midpoint);
    assert_eq!(candidate.point, p(50.0, 0.0));

    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.move_tool_cursor(p(50.0, 5.0)).unwrap();
    let hints = controller.snap_hints_near_cursor().unwrap();
    assert!(
        hints.iter().any(|candidate| {
            candidate.kind == cad_measure::SnapKind::Midpoint && candidate.point == p(50.0, 0.0)
        }),
        "{hints:?}"
    );
    controller.capture_tool_point(p(50.0, 5.0)).unwrap();
    assert_eq!(
        controller.session.draw_preview().unwrap().points[0],
        p(50.0, 0.0)
    );
}

#[test]
pub(crate) fn hints_follow_the_current_mode_without_a_second_resolution() {
    let mut controller = controller_with_single_line();
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.move_tool_cursor(p(50.0, 5.0)).unwrap();
    assert!(controller.snap_hints_near_cursor().unwrap().is_empty());
    // The cached candidate set is filtered by the current bitcode, so enabling
    // the bit is reflected by the hint overlay on the next read.
    controller
        .set_osnap_mode(4133 | crate::SessionState::OSMODE_MIDPOINT)
        .unwrap();
    let hints = controller.snap_hints_near_cursor().unwrap();
    assert!(
        hints
            .iter()
            .any(|candidate| candidate.kind == cad_measure::SnapKind::Midpoint),
        "{hints:?}"
    );
}

#[test]
pub(crate) fn clearing_every_modelled_bit_returns_no_candidates_or_hints() {
    let mut controller = controller_with_single_line();
    // Only the unmodelled extension bit (4096) is stored and preserved; it
    // produces no candidate kind, so no modelled snap is active.
    controller.set_osnap_mode(4096).unwrap();
    assert!(controller.resolve_snap(p(0.0, 5.0)).unwrap().is_none());
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.move_tool_cursor(p(0.0, 5.0)).unwrap();
    assert!(controller.snap_hints_near_cursor().unwrap().is_empty());
    assert_eq!(controller.snap_hint_kind().unwrap(), None);

    controller.set_osnap_mode(0).unwrap();
    assert!(controller.resolve_snap(p(0.0, 5.0)).unwrap().is_none());
}

#[test]
pub(crate) fn unmodelled_bits_are_stored_preserved_and_never_filter_or_crash() {
    let mut controller = controller_with_single_line();
    controller.set_osnap_mode(32767).unwrap();
    assert_eq!(controller.session.osnap_mode(), 32767);
    assert!(controller.resolve_snap(p(50.0, 5.0)).unwrap().is_some());

    // 4096 (extension, unmodelled) + 1 (endpoint): the stored value keeps both,
    // endpoint still resolves and a midpoint-only query stays filtered.
    controller.set_osnap_mode(4097).unwrap();
    assert_eq!(controller.session.osnap_mode(), 4097);
    assert!(controller.resolve_snap(p(0.0, 5.0)).unwrap().is_some());
    assert!(controller.resolve_snap(p(50.0, 5.0)).unwrap().is_none());

    // The setter refuses out-of-range values and changes nothing.
    assert!(controller.set_osnap_mode(32768).is_err());
    assert_eq!(controller.session.osnap_mode(), 4097);

    // One strict grammar for SETVAR and SYSVDLG.
    assert_eq!(crate::SessionState::parse_osnap_mode("4133"), Some(4133));
    assert_eq!(crate::SessionState::parse_osnap_mode(" 0 "), Some(0));
    assert_eq!(crate::SessionState::parse_osnap_mode("32767"), Some(32767));
    for bad in [
        "",
        "-1",
        "+1",
        "32768",
        "1.5",
        "1 2",
        "ON",
        "0x10",
        "99999999999999999999",
    ] {
        assert_eq!(crate::SessionState::parse_osnap_mode(bad), None, "{bad}");
    }
}

#[test]
pub(crate) fn snap_enabled_master_off_overrides_enabled_mode_bits() {
    let mut controller = controller_with_single_line();
    controller.set_osnap_mode(32767).unwrap();
    controller.set_snap_enabled(false);
    assert!(controller.resolve_snap(p(0.0, 5.0)).unwrap().is_none());
    controller.set_snap_enabled(true);
    assert!(controller.resolve_snap(p(0.0, 5.0)).unwrap().is_some());
}
