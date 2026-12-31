//! The draw-selector routing table and its one routing contract.
//!
//! Split out of `tests_tools.rs` (which is at the code-size limit) so the table
//! can grow without pushing that file over 1000 lines. The contract is unchanged:
//! every selector in the table must start the `cad-app` draw kind with the
//! matching machine key, capture no point yet and not be ready.

use super::super::*;
use super::test_support::*;

/// The draw selectors mapped to their `cad-app` machine keys.
///
/// ALIGN/STRETCH have their own dedicated tests; this table covers the rest.
const DRAW_SELECTORS: &[(&str, &str)] = &[
    ("LINE", "draw.line"),
    ("CIRCLE", "draw.circle"),
    // The three CIRCLE construction options are their own multi-word selectors and
    // their own captures (2P: diameter endpoints, 3P: three points, D: centre +
    // diameter point).
    ("CIRCLE 2P", "draw.circle2p"),
    ("CIRCLE 3P", "draw.circle3p"),
    ("CIRCLE D", "draw.circlediameter"),
    ("ARC", "draw.arc"),
    ("PLINE", "draw.polyline"),
    // WIPEOUT is its own open-ended polygon capture (first point, then every
    // further boundary point, Enter finishes); it starts with no captured point
    // and is never ready before three vertices exist.
    ("WIPEOUT", "draw.wipeout"),
    ("RECTANG", "draw.rectang"),
    ("ELLIPSE", "draw.ellipse"),
    ("POLYGON", "draw.polygon"),
    // POLYGON CIRCUMSCRIBED is the tangent variant: its own two-point capture and
    // its own machine key, never an alias row for POLYGON.
    ("POLYGON CIRCUMSCRIBED", "draw.polygoncircumscribed"),
    ("POINT", "draw.point"),
    ("SPLINE", "draw.spline"),
    ("TEXT", "draw.text"),
    ("MTEXT", "draw.mtext"),
    ("MLEADER", "draw.mleader"),
    ("MOVE", "draw.move"),
    ("TRIM", "draw.trim"),
    ("COPY", "draw.copy"),
    ("EXTEND", "draw.extend"),
    ("ROTATE", "draw.rotate"),
    ("SCALE", "draw.scale"),
    ("MIRROR", "draw.mirror"),
    ("OFFSET", "draw.offset"),
    ("CHAMFER", "draw.chamfer"),
    ("FILLET", "draw.fillet"),
    ("ARRAYRECT", "draw.arrayrect"),
    ("ARRAYPOLAR", "draw.arraypolar"),
    ("DIMLINEAR", "draw.dimlinear"),
    ("DIMALIGNED", "draw.dimaligned"),
    // DIMROTATED shares the three-pick shape; the angle is the session parameter,
    // so the capture starts with no point and is not ready.
    ("DIMROTATED", "draw.dimrotated"),
    ("DIMRADIUS", "draw.dimradius"),
    ("DIMDIAMETER", "draw.dimdiameter"),
    ("DIMCENTER", "draw.dimcenter"),
    ("DIMANGULAR", "draw.dimangular"),
    ("DIMORDINATE", "draw.dimordinate"),
    // Bare HATCH starts the official *Pick points* capture (`HatchPick`), not the
    // zero-point pre-selection form: the boundary is discovered from the picked
    // internal point(s), so the host tool key is `draw.hatchpick`.
    ("HATCH", "draw.hatchpick"),
    // HATCHPOINT captures one internal point (no selection; the boundary is
    // discovered from the point).
    ("HATCHPOINT", "draw.hatchpoint"),
    // BOUNDARY shares that one-internal-point capture shape but its own machine
    // key and command: it creates closed polylines, not a hatch.
    ("BOUNDARY", "draw.boundary"),
    // The clipboard cluster's capture tools (`PASTECLIP` is insertion-point based
    // and `COPYBASE`/`CUTBASE` capture a base point over the selection).
    ("COPYBASE", "draw.copybase"),
    ("CUTBASE", "draw.cutbase"),
    ("PASTECLIP", "draw.pasteclip"),
    ("PASTEBLOCK", "draw.pasteblock"),
    // DIVIDE/LENGTHEN are the zero-point pre-selection edits: the one selected
    // curve is the whole input, so they start with no captured point and are not
    // ready until a selection exists.
    ("DIVIDE", "draw.divide"),
    ("LENGTHEN", "draw.lengthen"),
    // SCALETEXT is the zero-point pre-selection text edit: the selected text
    // entities are the whole input and the factor is the typed parameter channel.
    ("SCALETEXT", "draw.scaletext"),
    // INSERT is point-then-name: one insertion point, then the existing block
    // name through the terminal text channel (Work-only, no block-table write).
    ("INSERT", "draw.insertblock"),
    // BLOCK is selection-then-base-then-name: define a block from the selection.
    ("BLOCK", "draw.blockdefine"),
    // XLINE/RAY are the two-point construction-line pair (base, then a through
    // point). Both are Work-only and store one finite clipped segment.
    ("XLINE", "draw.xline"),
    ("RAY", "draw.ray"),
    // BREAKATPOINT is its own capture: entity pick, then a projected break point
    // (not BREAK's "first click is also the first break point" shape).
    ("BREAKATPOINT", "draw.breakatpoint"),
    // WELDSYMBOL is the zero-point pre-selection shape over one weld bead; the
    // kind/length/angle are the typed parameter channel. The typed argument form
    // (`WELDSYMBOL FILLET 40 45`) is handled before routing and still dispatches.
    ("WELDSYMBOL", "draw.weldsymbol"),
    // FOLLOWME is the kernel-free sweep over a closed profile plus an open path;
    // SWEEP is the exact solid sweep over one straight path (two selections).
    ("FOLLOWME", "draw.followme"),
    ("SWEEP", "draw.sweep"),
    // SLICE captures three plane points over one selected exact closed solid.
    ("SLICE", "draw.slice"),
];

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn command_routing_starts_every_draw_tool_with_its_cad_app_key() {
    for (selector, key) in DRAW_SELECTORS {
        let session = fresh_session();
        session
            .command(selector)
            .unwrap_or_else(|error| panic!("{selector} refused: {error}"));
        let tool = session
            .snapshot(None, None, 0)
            .tool
            .unwrap_or_else(|| panic!("{selector} started no tool"));
        assert_eq!(&tool.key, key, "{selector}");
        assert_eq!(tool.points, 0, "{selector} starts with no captured point");
        assert!(!tool.ready, "{selector} must not be ready before any point");
    }
}

#[test]
fn the_typed_weldsymbol_argument_does_not_start_the_weld_symbol_tool() {
    let session = fresh_session();
    let outcome = session.command("WELDSYMBOL FILLET 40 45");
    assert!(
        outcome.is_err(),
        "the app must refuse without a selected weld bead"
    );
    assert!(
        session.snapshot(None, None, 0).tool.is_none(),
        "the typed payload form dispatches directly, never through the tool"
    );
}

#[test]
fn the_typed_datumplane_argument_dispatches_instead_of_starting_the_tool() {
    let session = fresh_session();
    for refused in [
        "DATUMPLANE Z",
        "DATUMPLANE W 0",
        "DATUMPLANE Z not-a-number",
    ] {
        let text = match session.command(refused) {
            Err(text) => text,
            Ok(()) => panic!("{refused} must be refused"),
        };
        assert!(text.contains("datum."), "{refused}: {text}");
    }
    session
        .command("DATUMPLANE Z 10 Top")
        .expect("the typed line is admitted");
    assert!(
        session.snapshot(None, None, 0).tool.is_none(),
        "the typed payload form dispatches directly, never through the tool"
    );
}

#[test]
fn the_datumplane_selector_starts_the_zero_point_reference_plane_tool() {
    let session = fresh_session();
    session
        .command("DATUMPLANE")
        .expect("the bare selector starts the tool");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("DATUMPLANE started a tool");
    assert_eq!(tool.key, "draw.datumplane");
    assert_eq!(tool.points, 0, "a zero-point tool");
    assert!(
        tool.ready,
        "a world-plane tool needs no selection or captured point"
    );
}

#[test]
fn the_datumaxis_selector_starts_the_zero_point_reference_axis_tool() {
    let session = fresh_session();
    session
        .command("DATUMAXIS")
        .expect("the bare selector starts the tool");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("DATUMAXIS started a tool");
    assert_eq!(tool.key, "draw.datumaxis");
    assert_eq!(tool.points, 0, "a zero-point tool");
    assert!(
        tool.ready,
        "a world-axis tool needs no selection or captured point"
    );
}

#[test]
fn the_typed_datumaxis_argument_dispatches_instead_of_starting_the_tool() {
    let session = fresh_session();
    for refused in ["DATUMAXIS Z", "DATUMAXIS W 0", "DATUMAXIS Z not-a-number"] {
        let text = match session.command(refused) {
            Err(text) => text,
            Ok(()) => panic!("{refused} must be refused"),
        };
        assert!(text.contains("datum."), "{refused}: {text}");
    }
    session
        .command("DATUMAXIS X 5 Axis 1")
        .expect("the typed line is admitted");
    assert!(
        session.snapshot(None, None, 0).tool.is_none(),
        "the typed payload form dispatches directly, never through the tool"
    );
}

#[test]
fn the_draftcheck_selector_starts_the_zero_point_draft_tool() {
    let session = fresh_session();
    session
        .command("DRAFTCHECK")
        .expect("the bare selector starts the tool");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("DRAFTCHECK started a tool");
    assert_eq!(tool.key, "draw.draftcheck");
    assert_eq!(tool.points, 0, "a zero-point tool");
    assert!(
        !tool.ready,
        "a body must be selected before the draft check is ready"
    );
}

#[test]
fn the_typed_draftcheck_argument_dispatches_instead_of_starting_the_tool() {
    let session = fresh_session();
    for refused in ["DRAFTCHECK W", "DRAFTCHECK Z 91"] {
        let text = match session.command(refused) {
            Err(text) => text,
            Ok(()) => panic!("{refused} must be refused"),
        };
        assert!(text.contains("draftcheck."), "{refused}: {text}");
    }
    let outcome = session.command("DRAFTCHECK Z 1");
    assert!(
        matches!(outcome, Err(ref text) if text.contains("draftcheck.selection")),
        "the typed form reaches the command layer (and refuses the empty selection)"
    );
    assert!(
        session.snapshot(None, None, 0).tool.is_none(),
        "the typed payload form dispatches directly, never through the tool"
    );
}
