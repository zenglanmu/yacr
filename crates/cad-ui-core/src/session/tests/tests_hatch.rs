//! HATCH selector, routing and `CadTool.params` projection contracts
//! (ADR 0018 decision D, P6b).
//!
//! Split out of `tests_tools.rs` to keep that file under the code-size limit.

use super::super::*;
use super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_hatch_selector_is_admitted_once_and_disjoint_from_other_selector_families() {
    let selector = "HATCH";
    assert_eq!(normalize_command(selector), Some(CommandId::Hatch));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(_, mapped)| *mapped == CommandId::Hatch)
            .count(),
        1,
        "HATCH must appear exactly once in COMMAND_TABLE"
    );
    assert!(admissible_names().contains(&selector));
    assert_eq!(measurement_selector_kind(selector), None);
    assert!(zoom_step_factor(selector).is_none());
    assert!(!COMMAND_ALIASES.iter().any(|(alias, _)| *alias == selector));
    // An abbreviation *may* target this selector (`H` -> HATCH); the alias table's
    // own invariants are contract-tested once in `tests_commands::alias_table`.
}

#[test]
fn the_hatch_selector_starts_the_internal_point_pick_capture() {
    let session = fresh_session();
    session.command("HATCH").expect("HATCH is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("HATCH is active");
    // Bare HATCH is the official *Pick points* form: the capture is `HatchPick`,
    // whose arity is `AtLeast(1)` (one internal point minimum, more accepted).
    assert_eq!(tool.key, "draw.hatchpick");
    assert_eq!(tool.points, 0, "no internal point captured yet");
    // Nothing captured yet: the capture is honestly not ready and reports no
    // fabricated point count.
    assert!(!tool.ready);
    assert_eq!(tool.params.hatch_pattern_type, Some(0.0));
    assert_eq!(
        tool.params.hatch_pattern,
        Some(1.0),
        "the default predefined pattern is the first table entry (ANSI31)"
    );
    assert_eq!(tool.params.hatch_spacing, Some(1.0));
    assert_eq!(tool.params.hatch_angle, Some(0.0));
    assert_eq!(tool.params.hatch_double, Some(false));
    assert_eq!(tool.params.hatch_style, Some(0.0));
    // The gradient parameters are part of the same HATCH capture; their defaults
    // are the documented Linear kind, a 0 degree angle and the red/blue ACI pair.
    assert_eq!(tool.params.hatch_gradient_kind, Some(0.0));
    assert_eq!(tool.params.hatch_gradient_angle, Some(0.0));
    assert_eq!(tool.params.hatch_gradient_color_a, Some(1.0));
    assert_eq!(tool.params.hatch_gradient_color_b, Some(5.0));
}

#[test]
fn cad_tool_params_project_hatch_values_only_for_the_hatch_tool() {
    let hatch = fresh_session();
    hatch.command("HATCH").expect("HATCH is admitted");
    // The typed channel is the authority: the session validates and stores.
    hatch
        .set_tool_parameter(
            ToolParameter::HatchPatternType,
            ToolValue::Number(cad_app::HATCH_PATTERN_TYPE_PREDEFINED),
        )
        .expect("the predefined type is admitted");
    hatch
        .set_tool_parameter(ToolParameter::HatchPattern, ToolValue::Number(3.0))
        .expect("the ANSI37 index is admitted");
    hatch
        .set_tool_parameter(ToolParameter::HatchSpacing, ToolValue::Number(2.5))
        .expect("a positive spacing is admitted");
    hatch
        .set_tool_parameter(ToolParameter::HatchAngle, ToolValue::Number(45.0))
        .expect("a finite angle is admitted");
    hatch
        .set_tool_parameter(ToolParameter::HatchDouble, ToolValue::Flag(true))
        .expect("the double flag is admitted");
    hatch
        .set_tool_parameter(
            ToolParameter::HatchStyle,
            ToolValue::Number(cad_app::HATCH_STYLE_IGNORE),
        )
        .expect("the Ignore style is admitted");
    let tool = hatch.snapshot(None, None, 0).tool.expect("HATCH is active");
    assert_eq!(tool.params.hatch_pattern_type, Some(2.0));
    assert_eq!(tool.params.hatch_pattern, Some(3.0));
    assert_eq!(tool.params.hatch_spacing, Some(2.5));
    assert_eq!(tool.params.hatch_angle, Some(45.0));
    assert_eq!(tool.params.hatch_double, Some(true));
    assert_eq!(tool.params.hatch_style, Some(2.0));

    // A gradient parameter round-trips through the same channel and the same
    // projection (the type code `3` is admitted exactly like `0..=2`).
    hatch
        .set_tool_parameter(
            ToolParameter::HatchPatternType,
            ToolValue::Number(cad_app::HATCH_PATTERN_TYPE_GRADIENT),
        )
        .expect("the gradient type is admitted");
    hatch
        .set_tool_parameter(
            ToolParameter::HatchGradientKind,
            ToolValue::Number(cad_app::HATCH_GRADIENT_SPHERICAL),
        )
        .expect("the spherical kind is admitted");
    hatch
        .set_tool_parameter(ToolParameter::HatchGradientAngle, ToolValue::Number(30.0))
        .expect("a finite gradient angle is admitted");
    hatch
        .set_tool_parameter(ToolParameter::HatchGradientColorB, ToolValue::Number(255.0))
        .expect("a valid ACI index is admitted");
    let tool = hatch.snapshot(None, None, 0).tool.expect("HATCH is active");
    assert_eq!(tool.params.hatch_pattern_type, Some(3.0));
    assert_eq!(tool.params.hatch_gradient_kind, Some(1.0));
    assert_eq!(tool.params.hatch_gradient_angle, Some(30.0));
    assert_eq!(tool.params.hatch_gradient_color_a, Some(1.0));
    assert_eq!(tool.params.hatch_gradient_color_b, Some(255.0));

    // Every other tool reports none of the hatch parameters (never a carried-over
    // value), and HATCH reports none of theirs.
    let line = fresh_session();
    line.command("LINE").expect("LINE is admitted");
    let tool = line.snapshot(None, None, 0).tool.expect("LINE is active");
    assert_eq!(tool.params.hatch_pattern_type, None);
    assert_eq!(tool.params.hatch_pattern, None);
    assert_eq!(tool.params.hatch_spacing, None);
    assert_eq!(tool.params.hatch_angle, None);
    assert_eq!(tool.params.hatch_double, None);
    assert_eq!(tool.params.hatch_style, None);
    assert_eq!(tool.params.hatch_gradient_kind, None);
    assert_eq!(tool.params.hatch_gradient_angle, None);
    assert_eq!(tool.params.hatch_gradient_color_a, None);
    assert_eq!(tool.params.hatch_gradient_color_b, None);
    assert_eq!(tool.params.array_rows, None);
    assert_eq!(tool.params.align_scale, None);
}

#[test]
fn the_hatch_capture_routes_clicks_as_capture_points_not_a_selection_sweep() {
    // Bare HATCH starts the official *Pick points* capture: the boundary is
    // discovered from the picked internal point(s), so a click is a capture point
    // and never an additive selection of boundary objects.
    let hatch = fresh_session();
    hatch.command("HATCH").expect("HATCH is admitted");
    assert_eq!(
        hatch.click_intent(),
        ClickIntent::CapturePoint,
        "HATCH picks internal points, so a click must capture a point"
    );
    assert!(
        hatch.capturing(),
        "the point capture still owns the cancel/tool phase"
    );

    let line = fresh_session();
    line.command("LINE").expect("LINE is admitted");
    assert_eq!(
        line.click_intent(),
        ClickIntent::CapturePoint,
        "a point capture still turns a click into a capture point"
    );

    // The additive-selection rule belongs to the zero-point pre-selection tools
    // (ARRAYRECT captures no point and consumes the selection), not to HATCH.
    let arrayrect = fresh_session();
    arrayrect
        .command("ARRAYRECT")
        .expect("ARRAYRECT is admitted");
    assert_eq!(
        arrayrect.click_intent(),
        ClickIntent::SelectAdd,
        "ARRAYRECT waits for its objects, so a click must select"
    );

    // `PICKADD` defaults to 2 (add mode): an ordinary idle click adds to the
    // selection set, and setting PICKADD 0 switches the same state to replace.
    let idle = fresh_session();
    assert_eq!(idle.click_intent(), ClickIntent::SelectAdd);
    idle.command("SETVAR PICKADD 0")
        .expect("PICKADD 0 is a valid session write");
    assert_eq!(idle.click_intent(), ClickIntent::SelectReplace);
}

#[test]
fn a_move_capture_started_empty_routes_clicks_as_additive_selection() {
    // The HATCH rule is not HATCH-specific: a point-capturing edit started with
    // nothing selected is in the same "Select objects" phase, so a click adds to
    // the set the command will consume instead of becoming its base point.
    let move_session = fresh_session();
    move_session.command("MOVE").expect("MOVE is admitted");
    assert_eq!(
        move_session.click_intent(),
        ClickIntent::SelectAdd,
        "MOVE waits for its objects, so a click must select"
    );
    assert!(move_session.capturing());
    let tool = move_session
        .snapshot(None, None, 0)
        .tool
        .expect("MOVE is active");
    assert_eq!(tool.key, "draw.move");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);
}

#[test]
fn a_hatch_parameter_set_is_refused_in_viewer_mode() {
    let session = fresh_session();
    session.command("HATCH").expect("HATCH is admitted");
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .set_tool_parameter(ToolParameter::HatchSpacing, ToolValue::Number(2.0))
        .expect_err("a Viewer-mode set is refused");
    assert!(
        !error.is_empty(),
        "an explicit refusal, not an empty success"
    );
    // The predefined pattern index is authorized against the same create command,
    // so a Viewer-mode set is refused too (never a silent write).
    let error = session
        .set_tool_parameter(ToolParameter::HatchPattern, ToolValue::Number(2.0))
        .expect_err("a Viewer-mode pattern-index set is refused");
    assert!(
        !error.is_empty(),
        "an explicit refusal, not an empty success"
    );
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .tool_parameter(ToolParameter::HatchPattern),
        ToolValue::Number(1.0),
        "the refusal left the default predefined pattern untouched"
    );
    // The refusal left the stored default untouched.
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .tool_parameter(ToolParameter::HatchSpacing),
        ToolValue::Number(1.0)
    );
}

/// HATCH *Pick points* (`DrawToolKind::HatchPick`) is the HATCH command's
/// internal-point capture, so the frozen `cad_status.tool` projection must carry
/// the same ten fill parameters the selection form and HATCHPOINT carry — the
/// projection reads the capture kind, never the command selector.
#[test]
fn hatch_pick_capture_projects_the_shared_hatch_parameter_channel() {
    use cad_app::{DrawTool, DrawToolKind, SessionState, ToolSnapshot};
    let state = SessionState::new(cad_domain::DocumentId(1), cad_app::AppMode::Work);
    let mut tool = DrawTool::new(DrawToolKind::HatchPick, 0);
    tool.push_point(cad_domain::Point3 {
        x: 1.0,
        y: 2.0,
        z: 0.0,
    })
    .expect("one internal point");
    let preview = tool.preview();
    assert_eq!(preview.kind.key(), "hatchpick");
    assert_eq!(preview.kind.command(), cad_app::CommandId::Hatch);
    assert!(!preview.kind.requires_selection());

    let projected = cad_tool(&ToolSnapshot::Drawing(preview), &state).expect("an active capture");
    assert_eq!(projected.key, "draw.hatchpick");
    assert_eq!(projected.points, 1);
    assert!(projected.ready, "one point is the AtLeast(1) minimum");
    assert_eq!(projected.params.hatch_pattern_type, Some(0.0));
    assert_eq!(projected.params.hatch_pattern, Some(1.0));
    assert_eq!(projected.params.hatch_spacing, Some(1.0));
    assert_eq!(projected.params.hatch_angle, Some(0.0));
    assert_eq!(projected.params.hatch_double, Some(false));
    assert_eq!(projected.params.hatch_style, Some(0.0));
    assert_eq!(projected.params.hatch_gradient_kind, Some(0.0));
    assert_eq!(projected.params.hatch_gradient_angle, Some(0.0));
    assert_eq!(projected.params.hatch_gradient_color_a, Some(1.0));
    assert_eq!(projected.params.hatch_gradient_color_b, Some(5.0));
}

/// The HATCH *Pick points* capture's `Undo` option on the session lane: the
/// prompt's `U`/`Undo` (wire `cad_tool_option undo`) drops the **last** internal
/// point, the projection counts what is left, and an undo with nothing captured
/// refuses by name instead of silently succeeding.
#[test]
fn undo_tool_point_drops_the_last_hatchpick_seed_and_refuses_when_empty() {
    let session = fresh_session();
    session.core.controller.borrow_mut().set_snap_enabled(false);
    session.command("HATCH").expect("HATCH is admitted");
    for (x, y) in [(1.0, 2.0), (5.0, 6.0), (9.0, 10.0)] {
        session
            .core
            .controller
            .borrow_mut()
            .capture_tool_point(cad_domain::Point3 { x, y, z: 0.0 })
            .expect("the open-ended capture takes every point");
    }
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("capture live")
            .points,
        3
    );

    session
        .undo_tool_point()
        .expect("U removes the last internal point");
    let tool = session.snapshot(None, None, 0).tool.expect("capture live");
    assert_eq!(tool.points, 2, "one seed was dropped");
    assert!(tool.ready, "two seeds are still past the one-point minimum");

    session
        .undo_tool_point()
        .expect("the second seed is removed");
    session
        .undo_tool_point()
        .expect("the minimum seed may be removed");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("the capture stays live at zero points");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready, "0 captured points cannot apply the hatch");

    let error = session
        .undo_tool_point()
        .expect_err("nothing is left to remove");
    assert!(error.contains("draw.undo"), "{error}");
}

/// The three creation-time boundary option selectors are session-only
/// vocabulary (no `CommandId`, no transaction): `HATCHBOUNDARYSET`,
/// `HATCHREMOVEBOUNDARIES`, `HATCHADDBOUNDARIES`.
#[test]
fn the_hatch_boundary_option_selectors_are_admitted_session_selectors() {
    let names = admissible_names();
    for selector in HATCH_PICK_OPTION_SELECTORS {
        assert!(names.contains(selector), "{selector} must be advertised");
        assert_eq!(canonical_command_name(selector), Some(*selector));
        assert_eq!(normalize_command(selector), None, "no CommandId");
        assert!(
            COMMAND_TABLE.iter().all(|(name, _)| name != selector),
            "{selector} is not a drawing command"
        );
        assert!(measurement_selector_kind(selector).is_none());
        assert!(zoom_step_factor(selector).is_none());
    }
    assert_eq!(
        HATCH_PICK_OPTION_SELECTORS,
        &[
            HATCH_BOUNDARY_SET_SELECTOR,
            HATCH_REMOVE_BOUNDARIES_SELECTOR,
            HATCH_ADD_BOUNDARIES_SELECTOR,
        ]
    );
}

/// The option selectors consume the session's **real current selection** and
/// project the real counts onto `cad_status.tool.hatchPick`; no document write,
/// no transaction, named refusals, and Esc drops the options with the capture.
#[test]
fn hatchpick_boundary_option_commands_fill_and_project_the_capture_options() {
    let session = fresh_session();
    session.command("HATCH").expect("HATCH is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("the HatchPick capture is live");
    let summary = tool
        .hatch_pick
        .expect("HatchPick projects its option summary");
    assert_eq!(
        summary.boundary_set, None,
        "whole-drawing discovery by default"
    );
    assert_eq!(summary.removed, 0);
    assert_eq!(summary.added, 0);

    // Nothing selected: each selector refuses by its own name and changes
    // nothing (no transaction, no revision bump).
    let revision = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the demo document")
        .revision();
    for (selector, code) in [
        (HATCH_BOUNDARY_SET_SELECTOR, "hatch.set_empty"),
        (HATCH_REMOVE_BOUNDARIES_SELECTOR, "hatch.remove_empty"),
        (HATCH_ADD_BOUNDARIES_SELECTOR, "hatch.add_empty"),
    ] {
        let error = session
            .command(selector)
            .expect_err("empty selection refuses");
        assert!(error.contains(code), "{selector}: {error}");
        assert_eq!(
            session
                .core
                .controller
                .borrow()
                .drawing()
                .expect("the demo document")
                .revision(),
            revision
        );
        let summary = session
            .snapshot(None, None, 0)
            .tool
            .expect("capture stays live")
            .hatch_pick
            .expect("summary stays");
        assert_eq!(
            (summary.boundary_set, summary.removed, summary.added),
            (None, 0, 0),
            "a refusal leaves the summary untouched"
        );
    }

    // Boundary Set: the real selection (the demo room's four LINE entities).
    session
        .select_entities(&[EntityId(1), EntityId(2), EntityId(3), EntityId(4)])
        .expect("select real entities");
    session
        .command(HATCH_BOUNDARY_SET_SELECTOR)
        .expect("Boundary Set applies the current selection");
    let summary = session
        .snapshot(None, None, 0)
        .tool
        .unwrap()
        .hatch_pick
        .unwrap();
    assert_eq!(summary.boundary_set, Some(4));
    assert_eq!((summary.removed, summary.added), (0, 0));

    // Remove and Add each consume the new current selection, appending counts.
    session
        .select_entities(&[EntityId(5)])
        .expect("select inner circle");
    session
        .command(HATCH_REMOVE_BOUNDARIES_SELECTOR)
        .expect("Remove Boundaries applies the current selection");
    session
        .select_entities(&[EntityId(6)])
        .expect("select another entity");
    session
        .command(HATCH_ADD_BOUNDARIES_SELECTOR)
        .expect("Add Boundaries applies the current selection");
    let summary = session
        .snapshot(None, None, 0)
        .tool
        .unwrap()
        .hatch_pick
        .unwrap();
    assert_eq!(
        (summary.boundary_set, summary.removed, summary.added),
        (Some(4), 1, 1)
    );
    // The wire shape is camelCase `tool.hatchPick` with the three real counts.
    let tool_json = serde_json::to_value(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("capture stays live"),
    )
    .expect("tool serializes");
    assert_eq!(tool_json["hatchPick"]["boundarySet"], 4);
    assert_eq!(tool_json["hatchPick"]["removed"], 1);
    assert_eq!(tool_json["hatchPick"]["added"], 1);
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .drawing()
            .expect("the demo document")
            .revision(),
        revision,
        "option selectors never write the document"
    );

    // Another capture kind refuses the selector by name.
    session.command("CANCEL").expect("Esc drops the capture");
    assert!(
        session.snapshot(None, None, 0).tool.is_none(),
        "the capture and its options are gone"
    );
    session.command("LINE").expect("LINE is admitted");
    // A tool that is not HatchPick omits the block entirely (byte-identical
    // status for every other capture).
    let line_tool_json = serde_json::to_value(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("LINE is active"),
    )
    .expect("tool serializes");
    assert!(line_tool_json.get("hatchPick").is_none());
    let error = session
        .command(HATCH_BOUNDARY_SET_SELECTOR)
        .expect_err("LINE is not HatchPick");
    assert!(error.contains("hatch.pick_not_active"), "{error}");
    session.command("CANCEL").expect("cancel LINE");

    // A fresh HATCH capture starts from the whole-drawing default again.
    session.command("HATCH").expect("HATCH is admitted");
    let summary = session
        .snapshot(None, None, 0)
        .tool
        .unwrap()
        .hatch_pick
        .unwrap();
    assert_eq!(
        (summary.boundary_set, summary.removed, summary.added),
        (None, 0, 0)
    );
}

/// End-to-end session path: the options set by the selectors reach the
/// confirmed `HatchPoints` payload and create one hatch (one entity, one undo
/// step), then the capture and its options are gone.
#[test]
fn hatchpick_boundary_set_from_selection_reaches_the_commit_pipeline() {
    let session = fresh_session();
    session
        .select_entities(&[EntityId(1), EntityId(2), EntityId(3), EntityId(4)])
        .expect("select the demo room edges");
    session.command("HATCH").expect("HATCH is admitted");
    session
        .command(HATCH_BOUNDARY_SET_SELECTOR)
        .expect("Boundary Set applies");
    session
        .capture_tool_point(100.0, 100.0, 0.0, false)
        .expect("one internal point inside the room");
    let before = session.snapshot(None, None, 0).entity_count;
    session.command("CONFIRM").expect("Enter applies the fill");
    let after = session.snapshot(None, None, 0);
    assert_eq!(after.tool, None, "the capture ended after the commit");
    assert_eq!(
        after.entity_count,
        before.map(|count| count + 1),
        "exactly one hatch entity was created"
    );
}
