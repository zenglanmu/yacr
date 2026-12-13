//! HATCH creation contract tests (ADR 0018 decision D, P6b).
//!
//! Pins the pre-selection boundary shape (one loop per selected entity), the
//! numeric solid/pattern results, the style dispatch by **filled area**, the named
//! refusal surface (no transaction on any refusal), the one-transaction/one-undo
//! shape, and the first **export round trip of a created hatch**.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

// ---------------------------------------------------------------------------
// Fixtures and helpers
// ---------------------------------------------------------------------------

mod a_polyline_with_bulges_is_one_loop_with_its_bulg;
mod hatch_app;
pub(crate) use a_polyline_with_bulges_is_one_loop_with_its_bulg::{
    a_block_instance_or_sub_element_boundary_is_refused,
    a_clockwise_z_flat_polyline_keeps_the_plane_and_the_bulge_side,
    a_created_user_defined_hatch_exports_and_reimports_as_a_hatch,
    a_missing_active_layer_is_refused_without_a_transaction,
    a_polyline_with_bulges_is_one_loop_with_its_bulges_preserved,
    a_selection_that_is_not_coplanar_with_one_normal_is_refused,
    an_empty_selection_is_refused_by_name,
    an_out_of_range_parameter_is_refused_by_name_before_any_write,
    hatch_inserts_one_entity_in_one_transaction_and_one_undo_step,
    hatch_is_work_only_and_refused_in_viewer_mode,
    the_creation_path_boundary_defects_refuse_the_whole_command,
    unsupported_boundary_kinds_are_refused_by_name,
};
pub(crate) use hatch_app::{
    a_full_ellipse_is_one_sampled_loop_and_fills_its_area,
    a_rotated_user_defined_pattern_stays_perpendicular_to_its_angle,
    a_selected_circle_becomes_one_exact_arc_loop_and_a_solid_fill,
    a_three_level_nesting_separates_outer_from_normal,
    a_user_defined_pattern_synthesizes_the_expected_line_count_and_length, assert_refused, circle,
    entity_count, filled_area, hatch_app, hatch_payload,
    nested_boundaries_dispatch_the_style_by_filled_area, pattern_lines, run, set_flag, set_number,
    set_style, square, the_hatch, undo_depth, user_defined,
};

/// Selecting a boundary **after** `HATCH` started feeds the running capture
/// instead of discarding it (the AutoCAD "Select objects" phase).
#[test]
fn selection_after_hatch_starts_keeps_the_capture_and_becomes_its_input() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session
        .begin_draw(DrawToolKind::Hatch)
        .expect("HATCH starts with an empty pre-selection");
    assert!(session.selection_waiting());
    assert!(session.draw_preview().unwrap().awaits_selection());
    assert!(
        !session.draw_preview().unwrap().can_confirm(),
        "no boundary selected yet"
    );

    let boundary = ref_of(1);
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![boundary.clone()]),
    )
    .expect("selection is admitted");

    assert!(
        matches!(session.tool, ToolState::Drawing(_)),
        "a selection during the pre-selection wait must not discard HATCH"
    );
    assert!(
        session.selection_waiting(),
        "the capture is still waiting for boundary/object picks"
    );
    assert_eq!(
        session.draw_selection_snapshot(),
        Some(&[boundary][..]),
        "the capture adopted the selected boundary"
    );
    let preview = session.draw_preview().unwrap();
    assert_eq!(preview.selection_count, 1);
    assert!(
        preview.can_confirm(),
        "one boundary makes HATCH confirmable"
    );
    // A zero-point pre-selection command never runs a point phase: Enter is
    // the confirmation itself, so the host's phase transition is a no-op here.
    assert!(
        !session.finish_preselection(),
        "HATCH has no Select-objects-then-points phase"
    );
    assert_eq!(session.draw_intent().unwrap(), DrawIntent::Hatch);
}

/// `SELECTALL` (the same `apply_selection` funnel a box select uses) also feeds
/// the waiting capture instead of cancelling it.
#[test]
fn select_all_during_hatch_wait_feeds_the_capture_without_cancelling() {
    let (mut app, mut session) = hatch_app(vec![
        circle(1, 0.0, 0.0, 0.0, 5.0),
        square(2, -4.0, 4.0, 0.0),
    ]);
    session.begin_draw(DrawToolKind::Hatch).unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::SelectAll,
        CommandPayload::None,
    )
    .expect("SELECTALL is admitted");
    assert!(
        matches!(session.tool, ToolState::Drawing(_)),
        "SELECTALL during the pre-selection wait must not discard HATCH"
    );
    let snapshot = session.draw_selection_snapshot().unwrap();
    assert_eq!(snapshot.len(), 2, "both visible boundaries were adopted");
    assert!(session.draw_preview().unwrap().can_confirm());
}
