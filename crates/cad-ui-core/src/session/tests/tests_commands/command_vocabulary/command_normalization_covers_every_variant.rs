#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn command_normalization_covers_every_variant() {
    assert_eq!(normalize_command(" open "), Some(CommandId::OpenDrawing));
    assert_eq!(normalize_command("FIT"), Some(CommandId::FitDrawing));
    assert_eq!(normalize_command("fit\n"), Some(CommandId::FitDrawing));
    assert_eq!(normalize_command("line"), Some(CommandId::CreateLine));
    // EXPORT is a canonical command of its own since ADR-0041 D2 (it used to be
    // a PLOT alias); PLOT/PRINT keep the vector plot.
    assert_eq!(normalize_command("export"), Some(CommandId::Export));
    assert_eq!(normalize_command("PLOT"), Some(CommandId::PlotDrawing));
    assert_eq!(normalize_command("PRINT"), Some(CommandId::PlotDrawing));
    assert_eq!(normalize_command("CAPTURE"), Some(CommandId::CaptureFrame));
    // Contract: `canonical_selector` is an exhaustive `match` over `CommandId` with no wildcard arm, so a new variant cannot be added
    // without a selector here. Each variant must then appear in
    // `COMMAND_TABLE` exactly once (no missing row, no duplicate mapping).
    assert_eq!(
        EXPECTED_COMMAND_COUNT, 369,
        "the cad_app CommandId set changed; update COMMAND_TABLE and this contract"
    );
    assert_eq!(ALL_COMMAND_IDS.len(), EXPECTED_COMMAND_COUNT);
    for id in ALL_COMMAND_IDS {
        let name = canonical_selector(*id);
        assert_eq!(normalize_command(name), Some(*id), "{name}");
        assert_eq!(canonical_command_name(name), Some(name), "{name}");
        assert_eq!(
            COMMAND_TABLE
                .iter()
                .filter(|(_, mapped)| *mapped == *id)
                .count(),
            1,
            "{name} ({id:?}) must appear exactly once in COMMAND_TABLE"
        );
    }
    assert_eq!(COMMAND_TABLE.len() + REFUSAL_TABLE.len(), EXPECTED_LEN);
    // Every canonical selector maps to its command and is stable.
    for (name, id) in COMMAND_TABLE {
        assert_eq!(normalize_command(name), Some(*id), "{name}");
        assert_eq!(canonical_command_name(name), Some(*name), "{name}");
    }
    for rejected in ["", "BOGUS", "open fit", "OPENX", "SNAPX"] {
        assert_eq!(normalize_command(rejected), None, "{rejected:?}");
        assert_eq!(canonical_command_name(rejected), None, "{rejected:?}");
    }
}
#[test]
pub(crate) fn unknown_command_is_refused_before_any_host_change() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let before = session.snapshot(None, None, 0);
    let error = session.command("BOGUS").unwrap_err();
    assert!(error.contains("BOGUS"), "{error}");
    assert_eq!(session.snapshot(None, None, 0), before);
}
#[test]
pub(crate) fn payload_requiring_command_is_refused_explicitly_not_silently() {
    // A mapped command whose variant needs a payload still goes through the
    // funnel; the application layer refuses it explicitly (never a silent
    // empty success). `LINE` now starts the interactive tool, so this contract
    // is asserted with a command that is still payload-requiring.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("STANDARDVIEW").unwrap_err();
    assert!(!error.is_empty(), "an explicit refusal, not empty success");
}
#[test]
pub(crate) fn mtext_selector_is_admitted_and_starts_the_two_corner_tool() {
    // MTEXT is a real selector **and** a real interactive tool (2026-10-26): the
    // bare selector starts the two-corner capture — first corner (insertion
    // point), opposite corner (wrap width), then the terminal text step — exactly
    // like TEXT's bare selector starts its one-point tool. The payload path
    // (`CommandPayload::MText`) stays available for CLI/host IPC.
    assert_eq!(normalize_command("MTEXT"), Some(CommandId::CreateMText));
    assert_eq!(normalize_command(" mtext "), Some(CommandId::CreateMText));
    assert_eq!(canonical_command_name("MTEXT"), Some("MTEXT"));
    assert!(admissible_names().contains(&"MTEXT"));
    assert!(
        CommandId::CreateMText.requires_work_mode(),
        "MTEXT writes the database, so Viewer must refuse it"
    );
    // No `MT` abbreviation is admitted.
    assert_eq!(normalize_command("MT"), None);
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    session.command("MTEXT").expect("MTEXT starts the tool");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("the bare MTEXT selector starts a tool");
    assert_eq!(tool.key, "draw.mtext");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready, "no corner captured yet");
    assert!(
        !tool.awaiting_text,
        "the text prompt opens only once both corners are captured"
    );
    // Starting a tool writes nothing and opens no undo entry.
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
    }
}
#[test]
pub(crate) fn object_snap_selector_toggles_the_projected_session_flag_only() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    assert!(
        session.snapshot(None, None, 0).snap_enabled,
        "object snapping defaults on and is projected"
    );
    // The canonical selector flips the session flag. `SNAP` is AutoCAD's grid
    // snap (F9), a different feature with its own selector, so it must NOT flip
    // the object-snap switch.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    session.command("OSNAP").expect("OSNAP is admitted");
    assert!(!session.snapshot(None, None, 0).snap_enabled);
    assert!(
        session.command("snap").is_ok(),
        "SNAP is admitted, but as the grid-snap selector"
    );
    assert!(
        !session.snapshot(None, None, 0).snap_enabled,
        "SNAP must not be accepted as an object-snap selector"
    );
    assert!(
        session.snapshot(None, None, 0).snap_grid_enabled,
        "SNAP flips its own grid-snap flag instead"
    );
    // Session state only: no database revision, no undo entry.
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
}
#[test]
pub(crate) fn grid_selector_toggles_the_projected_display_flag_only() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    assert!(
        !session.snapshot(None, None, 0).grid_enabled,
        "display grid defaults off"
    );
    // The canonical selector flips the session flag. `SNAP` is AutoCAD's grid
    // snap (F9), a different feature with its own selector, so it must NOT be
    // accepted as the display-grid selector.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    session.command("GRID").expect("GRID is admitted");
    assert!(session.snapshot(None, None, 0).grid_enabled);
    assert!(
        session.command("snap").is_ok(),
        "SNAP is admitted, but as the grid-snap selector"
    );
    assert!(
        session.snapshot(None, None, 0).grid_enabled,
        "SNAP must not be accepted as the display-grid selector"
    );
    assert!(
        session.snapshot(None, None, 0).snap_grid_enabled,
        "SNAP flips its own grid-snap flag instead"
    );
    // GRID and OSNAP are independent session switches.
    assert!(
        session.snapshot(None, None, 0).snap_enabled,
        "flipping the grid must not flip object snapping"
    );
    // Session state only: no database revision, no undo entry and no write to
    // the persisted `view.overlays.grid` preference (the second gate).
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
    assert!(
        !session.settings().grid,
        "GRID is session state; the persisted overlay preference is untouched"
    );
}
#[test]
pub(crate) fn ortho_selector_toggles_the_projected_drafting_flag_only() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    assert!(
        !session.snapshot(None, None, 0).ortho_enabled,
        "ORTHO defaults off (AutoCAD's initial state) and is projected"
    );
    // The effective config's interaction leaves are what a preference write would
    // change; the settings snapshot also projects live session state, so it can no
    // longer stand in for "nothing was persisted".
    let interaction_before = session.core.config_snapshot().effective.interaction;
    // The canonical selector flips the session flag. `SNAP` is AutoCAD's grid
    // snap (F9), a different feature with its own selector, so it must NOT be
    // accepted as the ORTHO selector either.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    session.command("ORTHO").expect("ORTHO is admitted");
    assert!(session.snapshot(None, None, 0).ortho_enabled);
    assert!(
        session.command("snap").is_ok(),
        "SNAP is admitted, but as the grid-snap selector"
    );
    assert!(
        session.snapshot(None, None, 0).ortho_enabled,
        "SNAP must not be accepted as the ORTHO selector"
    );
    assert!(
        session.snapshot(None, None, 0).snap_grid_enabled,
        "SNAP flips its own grid-snap flag instead"
    );
    // ORTHO is independent of the other drafting switches.
    let status = session.snapshot(None, None, 0);
    assert!(status.snap_enabled, "flipping ORTHO must not flip OSNAP");
    assert!(!status.grid_enabled, "ORTHO must not flip grid (off)");
    // Session state only: no database revision, no undo entry and no persisted
    // preference write (there is no ORTHO preference at all).
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
    assert_eq!(
        session.core.config_snapshot().effective.interaction,
        interaction_before,
        "ORTHO is session state; the selector writes no persisted preference"
    );
    // ...and it toggles back off with the same selector.
    session.command("ortho").expect("ORTHO is case-insensitive");
    assert!(!session.snapshot(None, None, 0).ortho_enabled);
}
#[test]
pub(crate) fn matchprop_is_admitted_with_its_autocad_alias() {
    // MATCHPROP is the selection-based property painter: the bare selector is
    // its whole input (`CommandPayload::None`), so it is admitted like any other
    // name-only command and advertised through `admissible_names()` — the list
    // the chrome reads instead of a hand-written mirror.
    assert_eq!(normalize_command("MATCHPROP"), Some(CommandId::MatchProp));
    assert_eq!(canonical_command_name("matchprop"), Some("MATCHPROP"));
    // AutoCAD's default abbreviation resolves onto the same `CommandId`.
    assert_eq!(normalize_command("MA"), Some(CommandId::MatchProp));
    assert_eq!(canonical_command_name(" ma "), Some("MATCHPROP"));
    assert!(admissible_names().contains(&"MATCHPROP"));
    assert!(admissible_names().contains(&"MA"));
    // It is neither a measurement selector nor a zoom step, so no earlier lookup
    // table can shadow it.
    assert_eq!(measurement_selector_kind("MATCHPROP"), None);
    assert_eq!(zoom_step_factor("MATCHPROP"), None);
    // Work-only like the other edits: Viewer refuses it at the command layer.
    assert!(CommandId::MatchProp.requires_work_mode());
}
#[test]
pub(crate) fn fillet_polyline_and_chamfer_polyline_are_selection_based_work_only_selectors() {
    // AutoCAD reaches the two **Polyline modes** through the `Polyline`
    // sub-option of the FILLET/CHAMFER object prompt. The fixed-step capture
    // cannot express "pick the first object *or* the Polyline option", so each
    // mode is its own multi-word, selection-based selector with
    // `CommandPayload::None` and no interactive tool.
    for (selector, id) in [
        ("FILLET POLYLINE", CommandId::FilletPolyline),
        ("CHAMFER POLYLINE", CommandId::ChamferPolyline),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            normalize_command(&selector.to_ascii_lowercase()),
            Some(id),
            "{selector} is case-insensitive"
        );
        assert_eq!(canonical_command_name(selector), Some(selector));
        assert_eq!(command_name(id), Some(selector));
        assert!(admissible_names().contains(&selector), "{selector}");
        // Neither a measurement selector nor a zoom step can shadow it.
        assert_eq!(measurement_selector_kind(selector), None, "{selector}");
        assert_eq!(zoom_step_factor(selector), None, "{selector}");
        // A canonical selector, never an alias of the two-line command.
        assert!(
            !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == selector),
            "{selector} must be canonical, not an alias"
        );
        // The multi-word name is not an argument form either: the vocabulary
        // must not split it into `FILLET`/`CHAMFER` + `POLYLINE`.
        assert_eq!(typed_command_argument(selector), None, "{selector}");
        // It writes the database, so Viewer must refuse it.
        assert!(id.requires_work_mode(), "{selector} must be Work-only");
    }
    // The two-line commands keep their own selectors: the polyline modes are
    // distinct names, never aliases that would reroute a two-line edit.
    assert_eq!(normalize_command("FILLET"), Some(CommandId::FilletLines));
    assert_eq!(normalize_command("CHAMFER"), Some(CommandId::ChamferLines));
    // The bare selector is a real, advertised name whose whole input is the
    // selection: an empty selection is an explicit refusal (never a silent
    // success) and no draw tool is started.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("FILLET POLYLINE").unwrap_err();
    assert!(
        error.contains("fillet.polyline_"),
        "the refusal names its code: {error}"
    );
    assert_eq!(session.snapshot(None, None, 0).tool, None);
}
#[test]
pub(crate) fn gripstretch_is_admitted_but_its_bare_form_is_refused_without_a_fabricated_drag() {
    // GRIPSTRETCH is the **payload path of a pointer gesture**: `GripStretch
    // { id, to }` carries the handle resolved at pick time and the world point the
    // drag resolved to. No gesture exists yet (no grip markers, no host arming,
    // no pointer routing), so nothing produces that payload — and the typed
    // command line cannot either: the bare selector carries no handle.
    assert_eq!(
        normalize_command("GRIPSTRETCH"),
        Some(CommandId::GripStretch)
    );
    assert_eq!(canonical_command_name(" gripstretch "), Some("GRIPSTRETCH"));
    assert!(admissible_names().contains(&"GRIPSTRETCH"));
    // Neither a measurement selector nor a zoom step can shadow it, and it is
    // Work-only because it writes the database and records history.
    assert_eq!(measurement_selector_kind("GRIPSTRETCH"), None);
    assert_eq!(zoom_step_factor("GRIPSTRETCH"), None);
    assert!(CommandId::GripStretch.requires_work_mode());
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    // The bare selector is a real, advertised name, and the application refuses it
    // **explicitly**: no drag is fabricated from a missing payload.
    let error = session.command("GRIPSTRETCH").unwrap_err();
    assert!(!error.is_empty(), "an explicit refusal, not empty success");
    assert!(error.contains("GRIPSTRETCH"), "{error}");
    // It must not start a draw tool either (a `BeginDraw` route would fabricate
    // the missing handle through a capture no gesture asked for).
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "GRIPSTRETCH must not start a draw tool"
    );
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
}
#[test]
pub(crate) fn chamfer_edge_routes_to_its_one_pick_tool_and_the_host_refuses_without_a_modeler() {
    // ADR-0036 P2.0: CHAMFEREDGE is a real one-pick tool now, routed through
    // `BeginDraw(ChamferEdge)`. This synthetic session has no solid modeler, so
    // the host's tool-start gate answers the stable capability refusal **before**
    // any capture is armed — the proof that the route reached the host instead of
    // the old named-refusal arm.
    assert_eq!(
        normalize_command("CHAMFEREDGE"),
        Some(CommandId::Extended(ExtendedCommandId::ChamferEdge))
    );
    assert!(admissible_names().contains(&"CHAMFEREDGE"));
    assert!(CommandId::Extended(ExtendedCommandId::ChamferEdge).requires_work_mode());
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("CHAMFEREDGE").unwrap_err();
    assert!(
        error.contains("unsupported-runtime: solid-modeler"),
        "the router started the tool, whose start gate refused by name: {error}"
    );
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "a refused start arms no capture"
    );
}

#[test]
pub(crate) fn fillet_edge_routes_to_its_one_pick_tool_and_the_host_refuses_without_a_modeler() {
    // ADR-0036 P2.1c-2: FILLETEDGE is the same one-pick shape as CHAMFEREDGE.
    // This synthetic session has no solid modeler, so the host's tool-start gate
    // answers the stable capability refusal before any capture is armed.
    assert_eq!(
        normalize_command("FILLETEDGE"),
        Some(CommandId::Extended(ExtendedCommandId::FilletEdge))
    );
    assert!(admissible_names().contains(&"FILLETEDGE"));
    assert!(CommandId::Extended(ExtendedCommandId::FilletEdge).requires_work_mode());
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("FILLETEDGE").unwrap_err();
    assert!(
        error.contains("unsupported-runtime: solid-modeler"),
        "the router started the tool, whose start gate refused by name: {error}"
    );
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "a refused start arms no capture"
    );
}

#[test]
pub(crate) fn drawview_standard_passes_argument_validation_and_reaches_the_sheet_gate() {
    // The parser accepts STANDARD; a blank session has no paper sheet, so the
    // command must stop at the sheet gate rather than the direction refusal.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session
        .drawview_argument("STANDARD", "DRAWVIEW STANDARD")
        .unwrap_err();
    assert!(
        !error.contains("drawing.view_unsupported"),
        "STANDARD is a supported DRAWVIEW argument: {error}"
    );
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the typed line reached the drawing command's sheet gate: {error}"
    );
    // Every sibling direction still parses; an unknown one is refused by name.
    for direction in [
        "FRONT",
        "RIGHT",
        "LEFT",
        "BACK",
        "BOTTOM",
        "ISO",
        "DIMETRIC",
        "TRIMETRIC",
    ] {
        let error = session
            .drawview_argument(direction, &format!("DRAWVIEW {direction}"))
            .unwrap_err();
        assert!(
            !error.contains("drawing.view_unsupported"),
            "{direction}: {error}"
        );
    }
    let error = session
        .drawview_argument("SIDE", "DRAWVIEW SIDE")
        .unwrap_err();
    assert!(
        error.contains("drawing.view_unsupported"),
        "an unknown direction is refused by name: {error}"
    );
}

#[test]
pub(crate) fn drawview_scale_argument_accepts_the_optional_scale_and_refuses_bad_forms() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // Valid direction + optional SCALE (case-insensitive keyword) reach the
    // drawing command's sheet gate.
    for (argument, text) in [
        ("FRONT SCALE 2", "DRAWVIEW FRONT SCALE 2"),
        ("front scale 0.5", "DRAWVIEW front scale 0.5"),
        ("STANDARD SCALE 0.5", "DRAWVIEW STANDARD SCALE 0.5"),
        ("RIGHT SCALE 1000", "DRAWVIEW RIGHT SCALE 1000"),
        ("BOTTOM SCALE 1.25", "DRAWVIEW BOTTOM SCALE 1.25"),
        ("ISO SCALE 2", "DRAWVIEW ISO SCALE 2"),
        ("iso", "DRAWVIEW iso"),
        ("iso scale 0.5", "DRAWVIEW iso scale 0.5"),
        ("DIMETRIC", "DRAWVIEW DIMETRIC"),
        ("dimetric", "DRAWVIEW dimetric"),
        ("DIMETRIC SCALE 2", "DRAWVIEW DIMETRIC SCALE 2"),
        ("dimetric scale 0.5", "DRAWVIEW dimetric scale 0.5"),
        ("TRIMETRIC", "DRAWVIEW TRIMETRIC"),
        ("trimetric", "DRAWVIEW trimetric"),
        ("TRIMETRIC SCALE 2", "DRAWVIEW TRIMETRIC SCALE 2"),
        ("trimetric scale 0.5", "DRAWVIEW trimetric scale 0.5"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            !error.contains("drawing.view_scale") && !error.contains("drawing.view_argument"),
            "{text}: the optional scale parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "{text}: reached the drawing command's sheet gate: {error}"
        );
    }
    // A non-numeric, non-finite, non-positive or out-of-range scale is refused
    // by the stable `drawing.view_scale` code.
    for (argument, text) in [
        ("FRONT SCALE 0", "DRAWVIEW FRONT SCALE 0"),
        ("FRONT SCALE -1", "DRAWVIEW FRONT SCALE -1"),
        ("FRONT SCALE NaN", "DRAWVIEW FRONT SCALE NaN"),
        ("FRONT SCALE inf", "DRAWVIEW FRONT SCALE inf"),
        ("FRONT SCALE 1000.5", "DRAWVIEW FRONT SCALE 1000.5"),
        ("STANDARD SCALE abc", "DRAWVIEW STANDARD SCALE abc"),
        ("ISO SCALE 0", "DRAWVIEW ISO SCALE 0"),
        ("DIMETRIC SCALE 0", "DRAWVIEW DIMETRIC SCALE 0"),
        ("TRIMETRIC SCALE 0", "DRAWVIEW TRIMETRIC SCALE 0"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_scale"),
            "{text}: expected drawing.view_scale, got {error}"
        );
    }
    // Extra or missing tokens are refused as an argument-form error.
    for (argument, text) in [
        ("FRONT SCALE", "DRAWVIEW FRONT SCALE"),
        ("FRONT SCALE 2 EXTRA", "DRAWVIEW FRONT SCALE 2 EXTRA"),
        ("FRONT 2", "DRAWVIEW FRONT 2"),
        ("FRONT bogus 2", "DRAWVIEW FRONT bogus 2"),
        ("FRONT SCALE 2 SCALE 3", "DRAWVIEW FRONT SCALE 2 SCALE 3"),
        ("ISO X", "DRAWVIEW ISO X"),
        ("DIMETRIC X", "DRAWVIEW DIMETRIC X"),
        ("TRIMETRIC SCALE", "DRAWVIEW TRIMETRIC SCALE"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_argument"),
            "{text}: expected drawing.view_argument, got {error}"
        );
    }
    // The unknown-direction wording names the nine accepted directions
    // (including ISO/DIMETRIC/TRIMETRIC) and still refuses TOP/ISOMETRIC by
    // name, with or without a scale.
    for (argument, text) in [
        ("SIDE", "DRAWVIEW SIDE"),
        ("SIDE SCALE 2", "DRAWVIEW SIDE SCALE 2"),
        ("TOP", "DRAWVIEW TOP"),
        ("ISOMETRIC", "DRAWVIEW ISOMETRIC"),
        ("ISOMETRIC SCALE 2", "DRAWVIEW ISOMETRIC SCALE 2"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_unsupported"),
            "{text}: an unknown direction is refused by name: {error}"
        );
        assert!(
            error.contains("BOTTOM, ISO, DIMETRIC, TRIMETRIC and STANDARD"),
            "{text}: the refusal lists the axonometric directions: {error}"
        );
    }
}

#[test]
pub(crate) fn drawview_rotate_argument_accepts_finite_degrees_and_refuses_bad_forms() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A finite ROTATE, alone or paired with SCALE in either order, parses and
    // reaches the drawing command (a blank session stops at the sheet gate).
    for (argument, text) in [
        ("FRONT ROTATE 90", "DRAWVIEW FRONT ROTATE 90"),
        ("front rotate 90", "DRAWVIEW front rotate 90"),
        (
            "RIGHT ROTATE -30 SCALE 0.5",
            "DRAWVIEW RIGHT ROTATE -30 SCALE 0.5",
        ),
        ("ISO SCALE 2 ROTATE 45", "DRAWVIEW ISO SCALE 2 ROTATE 45"),
        (
            "DIMETRIC rotate 12.5 scale 1000",
            "DRAWVIEW DIMETRIC rotate 12.5 scale 1000",
        ),
        ("TRIMETRIC ROTATE -0", "DRAWVIEW TRIMETRIC ROTATE -0"),
        ("BOTTOM ROTATE 0", "DRAWVIEW BOTTOM ROTATE 0"),
        ("BACK ROTATE 1e3", "DRAWVIEW BACK ROTATE 1e3"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            !error.contains("drawing.view_rotate") && !error.contains("drawing.view_argument"),
            "{text}: ROTATE parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "{text}: reached the drawing command's sheet gate: {error}"
        );
    }
    // STANDARD with ROTATE is syntactically accepted and refused by the host's
    // stable `drawing.view_rotate` code (including ROTATE 0).
    for (argument, text) in [
        ("STANDARD ROTATE 30", "DRAWVIEW STANDARD ROTATE 30"),
        ("STANDARD ROTATE 0", "DRAWVIEW STANDARD ROTATE 0"),
        (
            "STANDARD SCALE 2 ROTATE 45",
            "DRAWVIEW STANDARD SCALE 2 ROTATE 45",
        ),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_rotate")
                && error.contains("DRAWVIEW STANDARD does not take ROTATE"),
            "{text}: STANDARD refuses ROTATE at the host: {error}"
        );
    }
    // A missing, non-numeric or non-finite degree value is refused by name.
    for (argument, text) in [
        ("FRONT ROTATE abc", "DRAWVIEW FRONT ROTATE abc"),
        ("FRONT ROTATE NaN", "DRAWVIEW FRONT ROTATE NaN"),
        ("FRONT ROTATE inf", "DRAWVIEW FRONT ROTATE inf"),
        ("FRONT ROTATE -inf", "DRAWVIEW FRONT ROTATE -inf"),
        ("FRONT ROTATE 1e999", "DRAWVIEW FRONT ROTATE 1e999"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_rotate") && error.contains("finite number of degrees"),
            "{text}: expected drawing.view_rotate, got {error}"
        );
    }
    // Missing operands, duplicate keywords and unknown/extra tokens keep the
    // argument-form refusal with the updated syntax wording.
    for (argument, text) in [
        ("FRONT ROTATE", "DRAWVIEW FRONT ROTATE"),
        (
            "FRONT ROTATE 1 ROTATE 2",
            "DRAWVIEW FRONT ROTATE 1 ROTATE 2",
        ),
        ("FRONT ROTATE 90 SCALE", "DRAWVIEW FRONT ROTATE 90 SCALE"),
        (
            "FRONT ROTATE 90 EXTRA 1",
            "DRAWVIEW FRONT ROTATE 90 EXTRA 1",
        ),
        ("FRONT ROTATE 90 EXTRA", "DRAWVIEW FRONT ROTATE 90 EXTRA"),
        (
            "FRONT SCALE 2 ROTATE 90 SCALE 3",
            "DRAWVIEW FRONT SCALE 2 ROTATE 90 SCALE 3",
        ),
        ("FRONT BOGUS 2", "DRAWVIEW FRONT BOGUS 2"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_argument") && error.contains("[ROTATE <deg>]"),
            "{text}: expected drawing.view_argument with ROTATE syntax, got {error}"
        );
    }
}

#[test]
pub(crate) fn drawview_hidden_argument_is_projected_and_at_most_once() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A standalone HIDDEN token is accepted anywhere among the optional
    // keyword/value pairs; the projected forms (five orthographic and three
    // axonometric directions) reach the sheet gate.
    for (argument, text) in [
        ("FRONT HIDDEN", "DRAWVIEW FRONT HIDDEN"),
        ("front hidden", "DRAWVIEW front hidden"),
        ("RIGHT HIDDEN SCALE 2", "DRAWVIEW RIGHT HIDDEN SCALE 2"),
        ("BACK SCALE 0.5 HIDDEN", "DRAWVIEW BACK SCALE 0.5 HIDDEN"),
        ("BOTTOM HIDDEN", "DRAWVIEW BOTTOM HIDDEN"),
        ("ISO HIDDEN", "DRAWVIEW ISO HIDDEN"),
        ("DIMETRIC HIDDEN", "DRAWVIEW DIMETRIC HIDDEN"),
        (
            "TRIMETRIC HIDDEN SCALE 2",
            "DRAWVIEW TRIMETRIC HIDDEN SCALE 2",
        ),
        ("FRONT HIDDEN ROTATE 90", "DRAWVIEW FRONT HIDDEN ROTATE 90"),
        ("FRONT ROTATE 0 HIDDEN", "DRAWVIEW FRONT ROTATE 0 HIDDEN"),
        ("ISO HIDDEN ROTATE 45", "DRAWVIEW ISO HIDDEN ROTATE 45"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            !error.contains("drawing.view_argument") && !error.contains("drawing.view_hidden"),
            "{text}: HIDDEN parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "{text}: reached the drawing command's sheet gate: {error}"
        );
    }
    // `STANDARD` HIDDEN is syntactically accepted and refused by the host's
    // stable `drawing.view_hidden` code.
    let error = session
        .drawview_argument("STANDARD HIDDEN", "DRAWVIEW STANDARD HIDDEN")
        .unwrap_err();
    assert!(
        error.contains("drawing.view_hidden"),
        "DRAWVIEW STANDARD HIDDEN: expected drawing.view_hidden, got {error}"
    );
    // Duplicate HIDDEN and malformed trailing tokens stay argument-form errors.
    for (argument, text) in [
        ("FRONT HIDDEN HIDDEN", "DRAWVIEW FRONT HIDDEN HIDDEN"),
        ("FRONT HIDDEN 2", "DRAWVIEW FRONT HIDDEN 2"),
        ("FRONT HIDDEN SCALE", "DRAWVIEW FRONT HIDDEN SCALE"),
        (
            "FRONT SCALE 2 HIDDEN SCALE 3",
            "DRAWVIEW FRONT SCALE 2 HIDDEN SCALE 3",
        ),
        (
            "FRONT HIDDEN ROTATE 90 ROTATE 1",
            "DRAWVIEW FRONT HIDDEN ROTATE 90 ROTATE 1",
        ),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_argument"),
            "{text}: expected drawing.view_argument, got {error}"
        );
    }
}

#[test]
pub(crate) fn make2d_accepts_the_six_views_and_refuses_a_bad_form() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    for direction in ["TOP", "BOTTOM", "FRONT", "BACK", "RIGHT", "LEFT"] {
        session
            .make2d_argument(direction, &format!("MAKE2D {direction}"))
            .unwrap_or_else(|error| panic!("{direction} must parse: {error}"));
    }
    session
        .make2d_argument("TOP CUT 2.5 HIDDEN", "MAKE2D TOP CUT 2.5 HIDDEN")
        .unwrap_or_else(|error| panic!("cut/visibility words must parse: {error}"));
    for text in ["SIDE", "TOP CUT nope", "TOP CUT", "TOP BOGUS"] {
        let argument = text.strip_prefix("MAKE2D ").unwrap_or(text);
        let error = session
            .make2d_argument(argument, &format!("MAKE2D {argument}"))
            .unwrap_err();
        assert!(
            error.contains("make2d."),
            "a malformed form is refused by name: {text}: {error}"
        );
    }
}
