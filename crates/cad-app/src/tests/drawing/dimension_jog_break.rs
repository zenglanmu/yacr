//! R60 `DIMJOGLINE` / `DIMBREAK` contracts: real bounded writes on a linear or
//! aligned dimension, the persisted records, the derived display geometry and
//! every named refusal.
//!
//! Pinned here:
//!
//! * `DIMJOGLINE ADD <x> <y>` projects the point onto the dimension line and
//!   stores one jog (height = the style arrow size; fallback `1.0`); the display
//!   gains a raised rectangular jog symbol; measurement and text are unchanged;
//!   a repeated ADD overwrites, an identical ADD / REMOVE-without-jog is the
//!   named no-op; a point outside the dimension line is `dimjogline.outside`;
//! * `DIMJOGLINE REMOVE` clears the record; undo/redo restore it;
//! * `DIMBREAK` with one dimension + crossing LINE/POLYLINE/CIRCLE/ARC records a
//!   fixed-width gap (1.0 drawing unit) on the drawn dimension/extension lines
//!   and the display lines are split at the gap; the crossing entities are never
//!   modified; measurement/text are unchanged; multiple crossings and multiple
//!   target lines accumulate; a new overlapping gap replaces the old one on its
//!   target line; with only the dimension selected every break is removed;
//! * no intersection (`dimbreak.no_intersection`), an unsupported crossing type
//!   (`dimbreak.unsupported_object`), another space (`dimbreak.space`), two
//!   dimensions (`dimbreak.selection`) and a non-linear dimension
//!   (`dimbreak.unsupported_kind`) are named refusals that write nothing;
//! * both commands are Work-only (Viewer is refused by the shared gate);
//! * the decoration records survive a snapshot → reopen round trip and a MOVE
//!   transform.

#![allow(unused_imports, unused_macros)]
use super::dimension_edit::{ent, p3, standard_style, synthesized};
use super::*;

use cad_domain::{DimensionBreakTarget, DimensionJog, LayoutId, SpaceId};

const DIM: u128 = 901;
const DIM_RADIAL: u128 = 902;
const DIM_ALIGNED: u128 = 903;
const LINE_V: u128 = 910;
const LINE_H: u128 = 911;
const LINE_FAR: u128 = 912;
const CIRCLE_CROSS: u128 = 913;
const ARC_CROSS: u128 = 914;
const POLYLINE_CROSS: u128 = 915;
const POINT_CROSS: u128 = 916;
const LINE_PAPER: u128 = 917;

fn jog_payload(command: DimJogLineCommand) -> CommandPayload {
    CommandPayload::Dimension(Box::new(DimensionBatchPayload::JogLine(command)))
}

fn line_entity(id: u128, a: Point3, b: Point3, order: i64) -> DbEntity {
    ent(id, SemanticGeometry::Line { start: a, end: b }, order)
}

fn dim_linear() -> SemanticGeometry {
    synthesized(
        DimensionKind::Linear { rotation: 0.0 },
        DimensionPoints::Linear {
            first: point(0.0, 0.0),
            second: point(10.0, 0.0),
            dimension_line: point(5.0, -5.0),
        },
    )
}

fn dim_aligned() -> SemanticGeometry {
    synthesized(
        DimensionKind::Aligned,
        DimensionPoints::Linear {
            first: point(0.0, 10.0),
            second: point(10.0, 20.0),
            dimension_line: point(0.0, 0.0),
        },
    )
}

fn dim_radial() -> SemanticGeometry {
    synthesized(
        DimensionKind::Radius,
        DimensionPoints::Radial {
            center: point(500.0, 0.0),
            point_on_arc: point(505.0, 0.0),
            leader_length: 0.0,
        },
    )
}

/// The common fixture: one linear dimension, one radial dimension, one aligned
/// dimension and the requested crossing entities.
fn fixture(crossings: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_dim_style(cad_db::DimStyle::standard_metric(DimStyleId(0)))
        .unwrap();
    b.insert_entity(ent(DIM, dim_linear(), 0)).unwrap();
    b.insert_entity(ent(DIM_RADIAL, dim_radial(), 1)).unwrap();
    b.insert_entity(ent(DIM_ALIGNED, dim_aligned(), 2)).unwrap();
    for entity in crossings {
        b.insert_entity(entity).unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([9u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}

fn select_ids(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().copied().map(ref_of));
}

fn stored_dimension(app: &Application, id: u128) -> DimensionGeometry {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("entity exists");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => (**dimension).clone(),
        other => panic!("expected a dimension, got {other:?}"),
    }
}

fn stored_geometry(app: &Application, id: u128) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("entity exists")
        .geometry
        .clone()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-7
}

fn approx_point(a: Point3, b: Point3) -> bool {
    approx(a.x, b.x) && approx(a.y, b.y) && approx(a.z, b.z)
}

fn line_children(dimension: &DimensionGeometry) -> Vec<(Point3, Point3)> {
    dimension
        .display()
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect()
}

fn text_child(dimension: &DimensionGeometry) -> Option<SemanticGeometry> {
    dimension
        .display()
        .iter()
        .find(|child| matches!(child, SemanticGeometry::Text { .. }))
        .cloned()
}

/// The horizontal spans `(x_lo, x_hi)` of display lines on `y`.
fn horizontal_spans(dimension: &DimensionGeometry, y: f64) -> Vec<(f64, f64)> {
    let mut spans: Vec<(f64, f64)> = line_children(dimension)
        .into_iter()
        .filter(|(a, b)| approx(a.y, y) && approx(b.y, y) && (a.x - b.x).abs() > 1e-12)
        .map(|(a, b)| (a.x.min(b.x), a.x.max(b.x)))
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

/// The vertical spans `(y_lo, y_hi)` of display lines on `x`.
fn vertical_spans(dimension: &DimensionGeometry, x: f64) -> Vec<(f64, f64)> {
    let mut spans: Vec<(f64, f64)> = line_children(dimension)
        .into_iter()
        .filter(|(a, b)| approx(a.x, x) && approx(b.x, x) && (a.y - b.y).abs() > 1e-12)
        .map(|(a, b)| (a.y.min(b.y), a.y.max(b.y)))
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

#[test]
fn dimjogline_add_records_a_jog_and_keeps_measurement_and_text() {
    let (mut app, mut session) = fixture(Vec::new());
    select_ids(&mut session, &[DIM]);
    let before = stored_dimension(&app, DIM);
    let before_lines = line_children(&before).len();
    let before_revision = revision(&app);

    // The typed point is projected onto the dimension line (y = -5): the y
    // coordinate only needs to be finite.
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 5.0, y: 100.0 }),
    )
    .unwrap();
    assert!(
        out.diagnostics
            .iter()
            .any(|d| d.code == "dimjogline.applied"),
        "{:?}",
        out.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    let after = stored_dimension(&app, DIM);
    let jog = after.jog().expect("the jog record is stored");
    assert!(approx_point(jog.position(), point(5.0, -5.0)), "{jog:?}");
    assert!(approx(jog.height(), after.style().arrow_size));
    assert_eq!(after.measurement(), before.measurement());
    assert_eq!(before.measurement(), 10.0);
    assert_eq!(
        text_child(&after),
        text_child(&before),
        "the measurement text is unchanged by a jog"
    );
    // The dimension line is split at the jog and three raised segments are
    // added: the straight parts [0, 3.75] and [6.25, 10] remain on y = -5.
    assert_eq!(
        line_children(&after).len(),
        before_lines + 4,
        "jog splits the line and adds three symbol segments"
    );
    let spans = horizontal_spans(&after, -5.0);
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!(
        approx(spans[0].0, 0.0) && approx(spans[0].1, 3.75),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].0, 6.25) && approx(spans[1].1, 10.0),
        "{spans:?}"
    );
    // The raised horizontal jog segment sits at y = -5 + arrow_size.
    let raised = after.style().arrow_size;
    assert!(
        line_children(&after)
            .iter()
            .any(|(a, b)| approx(a.y, -5.0 + raised) && approx(b.y, -5.0 + raised)),
        "the raised jog segment is drawn"
    );

    // Undo restores the plain dimension, redo re-applies the jog.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_dimension(&app, DIM), before);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_dimension(&app, DIM), after);
}

#[test]
fn dimjogline_add_overwrites_and_remove_clears_with_named_noops() {
    let (mut app, mut session) = fixture(Vec::new());
    select_ids(&mut session, &[DIM]);

    execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 3.0, y: -5.0 }),
    )
    .unwrap();
    let first = stored_dimension(&app, DIM);
    assert!(approx_point(
        first.jog().unwrap().position(),
        point(3.0, -5.0)
    ));
    let undo_after_first = undo_depth(&app);

    // An identical ADD is the named no-op: no transaction, no revision, no undo.
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 3.0, y: -5.0 }),
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimjogline.unchanged");
    assert!(out.changes.is_none());
    assert_eq!(undo_depth(&app), undo_after_first);

    // A different ADD overwrites the single jog record.
    execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 7.0, y: -5.0 }),
    )
    .unwrap();
    let second = stored_dimension(&app, DIM);
    assert!(approx_point(
        second.jog().unwrap().position(),
        point(7.0, -5.0)
    ));
    assert_eq!(undo_depth(&app), undo_after_first + 1);

    // REMOVE clears the record.
    execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Remove),
    )
    .unwrap();
    let cleared = stored_dimension(&app, DIM);
    assert!(cleared.jog().is_none());
    assert_eq!(undo_depth(&app), undo_after_first + 2);

    // REMOVE with no jog is the named no-op.
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Remove),
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimjogline.unchanged");
    assert!(out.changes.is_none());

    // Undo/redo of the REMOVE restores the jog at x = 7 and clears it again.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert!(approx_point(
        stored_dimension(&app, DIM).jog().unwrap().position(),
        point(7.0, -5.0)
    ));
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert!(stored_dimension(&app, DIM).jog().is_none());
}

#[test]
fn dimjogline_refuses_non_linear_outside_positions_and_bad_inputs_by_name() {
    let (mut app, mut session) = fixture(Vec::new());
    let before = revision(&app);
    let undo_before = undo_depth(&app);

    // Non-linear dimension: angular/radial kinds have no dimension line to jog.
    select_ids(&mut session, &[DIM_RADIAL]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 500.0, y: 0.0 }),
    )
    .unwrap_err();
    let text = format!("{error}");
    assert!(text.contains("dimjogline.unsupported_kind"), "{text}");
    assert!(text.contains("radius dimension"), "{text}");

    // A point projecting outside the drawn dimension line is refused.
    select_ids(&mut session, &[DIM]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 20.0, y: -5.0 }),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimjogline.outside"), "{error}");

    // Non-finite position.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add {
            x: f64::NAN,
            y: 0.0,
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimjogline.bad_position"),
        "{error}"
    );

    // No payload / wrong selection count / non-dimension target.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimjogline.needs_option"),
        "{error}"
    );
    select_ids(&mut session, &[]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Remove),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimjogline.selection"),
        "{error}"
    );
    let line = line_entity(LINE_V, point(5.0, -10.0), point(5.0, 0.0), 3);
    let (mut app2, mut session2) = fixture(vec![line]);
    select_ids(&mut session2, &[DIM, DIM_ALIGNED]);
    let error = execute(
        &mut app2,
        &mut session2,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Remove),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimjogline.selection"),
        "{error}"
    );
    select_ids(&mut session2, &[LINE_V]);
    let error = execute(
        &mut app2,
        &mut session2,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Remove),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimjogline.not_dimension"),
        "{error}"
    );

    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), undo_before);
    assert!(stored_dimension(&app, DIM).jog().is_none());
}

#[test]
fn dimjogline_works_on_an_aligned_dimension_and_the_jog_survives_a_move() {
    let (mut app, mut session) = fixture(Vec::new());
    select_ids(&mut session, &[DIM_ALIGNED]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 10.0, y: 10.0 }),
    )
    .expect("aligned jog");
    let after = stored_dimension(&app, DIM_ALIGNED);
    let jog = after.jog().expect("the aligned jog is stored");
    assert!(approx_point(jog.position(), point(10.0, 10.0)));

    // MOVE transforms the definition, display and the jog record together.
    let moved = after
        .transformed(&Transform3::translation(point(100.0, 0.0)))
        .expect("translate");
    let moved_jog = moved.jog().expect("the jog survives the transform");
    assert!(approx_point(moved_jog.position(), point(110.0, 10.0)));
    assert!(approx(moved_jog.height(), jog.height()));
    assert_eq!(moved.measurement(), after.measurement());
}

#[test]
fn dimbreak_records_a_gap_at_a_line_crossing_and_splits_the_dimension_line() {
    let crossing = line_entity(LINE_V, point(5.0, -10.0), point(5.0, 0.0), 3);
    let (mut app, mut session) = fixture(vec![crossing]);
    let before = stored_dimension(&app, DIM);
    let crossing_before = stored_geometry(&app, LINE_V);
    let before_revision = revision(&app);
    select_ids(&mut session, &[DIM, LINE_V]);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert!(
        out.diagnostics.iter().any(|d| d.code == "dimbreak.applied"),
        "{:?}",
        out.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    let after = stored_dimension(&app, DIM);
    let breaks = after.breaks();
    assert_eq!(breaks.len(), 1, "{breaks:?}");
    assert_eq!(breaks[0].target(), DimensionBreakTarget::DimensionLine);
    // Fixed gap width 1.0 centred at (5, -5).
    assert!(approx(breaks[0].width(), 1.0));
    assert!(approx_point(breaks[0].start(), point(4.5, -5.0)));
    assert!(approx_point(breaks[0].end(), point(5.5, -5.0)));
    assert_eq!(after.measurement(), before.measurement());
    assert_eq!(text_child(&after), text_child(&before));

    // The dimension line is split at the gap; [0,4.5] and [5.5,10] remain.
    let spans = horizontal_spans(&after, -5.0);
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!(
        approx(spans[0].0, 0.0) && approx(spans[0].1, 4.5),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].0, 5.5) && approx(spans[1].1, 10.0),
        "{spans:?}"
    );
    // The crossing entity is never modified.
    assert_eq!(stored_geometry(&app, LINE_V), crossing_before);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_dimension(&app, DIM), before);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_dimension(&app, DIM), after);
}

#[test]
fn dimbreak_covers_multiple_target_lines_and_multiple_crossing_types() {
    // LINE_V crosses the dimension line at (5,-5); LINE_H crosses both
    // extension lines at (0,-2) and (10,-2).
    let crossing_v = line_entity(LINE_V, point(5.0, -10.0), point(5.0, 0.0), 3);
    let crossing_h = line_entity(LINE_H, point(-1.0, -2.0), point(11.0, -2.0), 4);
    let (mut app, mut session) = fixture(vec![crossing_v, crossing_h]);
    let before = stored_dimension(&app, DIM);
    select_ids(&mut session, &[DIM, LINE_V, LINE_H]);

    execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    let after = stored_dimension(&app, DIM);
    let breaks = after.breaks();
    assert_eq!(breaks.len(), 3, "{breaks:?}");
    let dim_break = breaks
        .iter()
        .find(|gap| gap.target() == DimensionBreakTarget::DimensionLine)
        .expect("dimension line break");
    assert!(approx_point(dim_break.start(), point(4.5, -5.0)));
    assert!(approx_point(dim_break.end(), point(5.5, -5.0)));
    let ext1 = breaks
        .iter()
        .find(|gap| gap.target() == DimensionBreakTarget::ExtensionLine1)
        .expect("extension line 1 break");
    assert!(approx_point(ext1.start(), point(0.0, -1.5)), "{ext1:?}");
    assert!(approx_point(ext1.end(), point(0.0, -2.5)), "{ext1:?}");
    let ext2 = breaks
        .iter()
        .find(|gap| gap.target() == DimensionBreakTarget::ExtensionLine2)
        .expect("extension line 2 break");
    assert!(approx_point(ext2.start(), point(10.0, -1.5)), "{ext2:?}");
    assert!(approx_point(ext2.end(), point(10.0, -2.5)), "{ext2:?}");

    // Both extension lines are split around the gap (y in [-2.5,-1.5]).
    let ext1_spans = vertical_spans(&after, 0.0);
    assert_eq!(ext1_spans.len(), 2, "{ext1_spans:?}");
    assert!(
        approx(ext1_spans[0].1, -2.5) && approx(ext1_spans[1].0, -1.5),
        "{ext1_spans:?}"
    );
    assert_eq!(after.measurement(), before.measurement());
    assert_eq!(text_child(&after), text_child(&before));

    // A CIRCLE crossing the dimension line twice yields two disjoint gaps.
    let circle = ent(
        CIRCLE_CROSS,
        SemanticGeometry::Circle {
            center: point(5.0, -5.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 1.0,
        },
        5,
    );
    let (mut app2, mut session2) = fixture(vec![circle]);
    select_ids(&mut session2, &[DIM, CIRCLE_CROSS]);
    execute(
        &mut app2,
        &mut session2,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    let after2 = stored_dimension(&app2, DIM);
    assert_eq!(after2.breaks().len(), 2, "{:?}", after2.breaks());
    let spans2 = horizontal_spans(&after2, -5.0);
    assert_eq!(spans2.len(), 3, "{spans2:?}");
    assert!(
        approx(spans2[0].1, 3.5) && approx(spans2[1].0, 4.5),
        "{spans2:?}"
    );
    assert!(
        approx(spans2[1].1, 5.5) && approx(spans2[2].0, 6.5),
        "{spans2:?}"
    );

    // ARC and POLYLINE crossings are understood too.
    let arc = ent(
        ARC_CROSS,
        SemanticGeometry::Arc {
            center: point(5.0, -5.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 1.0,
            start: 0.0,
            sweep: std::f64::consts::PI,
        },
        6,
    );
    let polyline = ent(
        POLYLINE_CROSS,
        SemanticGeometry::Polyline {
            points: vec![point(5.0, -10.0), point(5.0, 0.0)],
            bulges: vec![0.0],
            closed: false,
            width: 0.0,
        },
        7,
    );
    let (mut app3, mut session3) = fixture(vec![arc, polyline]);
    select_ids(&mut session3, &[DIM, ARC_CROSS]);
    execute(
        &mut app3,
        &mut session3,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_dimension(&app3, DIM).breaks().len(), 2);
    // The polyline crossing at x=5 yields one gap; a repeated DIMBREAK with the
    // same crossing is the named no-op.
    select_ids(&mut session3, &[DIM, POLYLINE_CROSS]);
    execute(
        &mut app3,
        &mut session3,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    let with_polyline = stored_dimension(&app3, DIM);
    assert_eq!(
        with_polyline.breaks().len(),
        3,
        "{:?}",
        with_polyline.breaks()
    );
    let undo_after = undo_depth(&app3);
    let out = execute(
        &mut app3,
        &mut session3,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimbreak.unchanged");
    assert!(out.changes.is_none());
    assert_eq!(undo_depth(&app3), undo_after);
}

#[test]
fn dimbreak_with_only_the_dimension_removes_all_breaks_and_rejects_bad_inputs_by_name() {
    let crossing = line_entity(LINE_V, point(5.0, -10.0), point(5.0, 0.0), 3);
    let far = line_entity(LINE_FAR, point(-5.0, 100.0), point(20.0, 100.0), 4);
    let point_entity = ent(POINT_CROSS, SemanticGeometry::Point(point(5.0, -5.0)), 5);
    let mut paper = line_entity(LINE_PAPER, point(5.0, -10.0), point(5.0, 0.0), 6);
    paper.space = SpaceId::Paper(LayoutId(1));
    let (mut app, mut session) = fixture(vec![crossing, far, point_entity, paper]);

    // No intersection: nothing is written.
    let before_revision = revision(&app);
    select_ids(&mut session, &[DIM, LINE_FAR]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap_err();
    let text = format!("{error}");
    assert!(text.contains("dimbreak.no_intersection"), "{text}");

    // Unsupported crossing type.
    select_ids(&mut session, &[DIM, POINT_CROSS]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap_err();
    let text = format!("{error}");
    assert!(text.contains("dimbreak.unsupported_object"), "{text}");
    assert!(text.contains("POINT"), "{text}");

    // Crossing in another space.
    select_ids(&mut session, &[DIM, LINE_PAPER]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimbreak.space"), "{error}");

    // Two dimensions / no dimension / a non-linear dimension.
    select_ids(&mut session, &[DIM, DIM_ALIGNED]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimbreak.selection"), "{error}");
    select_ids(&mut session, &[LINE_V]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimbreak.selection"), "{error}");
    select_ids(&mut session, &[DIM_RADIAL]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimbreak.unsupported_kind"),
        "{error}"
    );
    // Payload supplied.
    select_ids(&mut session, &[DIM]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::Points(Vec::new()),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimbreak.payload"), "{error}");

    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);

    // With only the dimension selected, DIMBREAK removes every break; with no
    // breaks it is the named no-op.
    select_ids(&mut session, &[DIM, LINE_V]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_dimension(&app, DIM).breaks().len(), 1);
    select_ids(&mut session, &[DIM]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert!(
        out.diagnostics.iter().any(|d| d.code == "dimbreak.removed"),
        "{:?}",
        out.diagnostics
    );
    assert!(stored_dimension(&app, DIM).breaks().is_empty());
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimbreak.unchanged");
    assert!(out.changes.is_none());
}

#[test]
fn dimbreak_replaces_an_overlapping_gap_and_keeps_disjoint_existing_gaps() {
    let first = line_entity(LINE_V, point(5.0, -10.0), point(5.0, 0.0), 3);
    let (mut app, mut session) = fixture(vec![first]);
    select_ids(&mut session, &[DIM, LINE_V]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_dimension(&app, DIM).breaks().len(), 1);

    // A second crossing at x = 6 (disjoint gap [5.5, 6.5] vs [4.5, 5.5] would
    // touch; use x = 8 for a truly disjoint gap) is added beside the first.
    let second = line_entity(LINE_H, point(8.0, -10.0), point(8.0, 0.0), 4);
    let (mut app2, mut session2) = {
        drop((app, session));
        fixture(vec![
            line_entity(LINE_V, point(5.0, -10.0), point(5.0, 0.0), 3),
            second,
        ])
    };
    select_ids(&mut session2, &[DIM, LINE_V]);
    execute(
        &mut app2,
        &mut session2,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    select_ids(&mut session2, &[DIM, LINE_H]);
    execute(
        &mut app2,
        &mut session2,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    let disjoint = stored_dimension(&app2, DIM);
    assert_eq!(disjoint.breaks().len(), 2, "{:?}", disjoint.breaks());
    let spans = horizontal_spans(&disjoint, -5.0);
    assert_eq!(spans.len(), 3, "{spans:?}");
    assert!(
        approx(spans[0].1, 4.5) && approx(spans[1].0, 5.5),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].1, 7.5) && approx(spans[2].0, 8.5),
        "{spans:?}"
    );

    // A moved crossing at x = 4.7 overlaps the first gap [4.5, 5.5]: the new
    // gap replaces it, the disjoint second gap at x = 8 stays.
    let moved = line_entity(LINE_V, point(4.7, -10.0), point(4.7, 0.0), 3);
    let (mut app3, mut session3) = fixture(vec![
        moved,
        line_entity(LINE_H, point(8.0, -10.0), point(8.0, 0.0), 4),
    ]);
    select_ids(&mut session3, &[DIM, LINE_V, LINE_H]);
    execute(
        &mut app3,
        &mut session3,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    let merged = stored_dimension(&app3, DIM);
    assert_eq!(merged.breaks().len(), 2, "{:?}", merged.breaks());
    let spans = horizontal_spans(&merged, -5.0);
    assert_eq!(spans.len(), 3, "{spans:?}");
    assert!(
        approx(spans[0].1, 4.2) && approx(spans[1].0, 5.2),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].1, 7.5) && approx(spans[2].0, 8.5),
        "{spans:?}"
    );
}

#[test]
fn dimjogline_and_dimbreak_are_work_only() {
    let (mut app, mut session) = fixture(Vec::new());
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    select_ids(&mut session, &[DIM]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 5.0, y: -5.0 }),
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
}

#[test]
fn the_jog_and_break_records_survive_a_snapshot_reopen_round_trip() {
    let crossing = line_entity(LINE_V, point(5.0, -10.0), point(5.0, 0.0), 3);
    let (mut app, mut session) = fixture(vec![crossing]);
    select_ids(&mut session, &[DIM]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 3.0, y: -5.0 }),
    )
    .unwrap();
    // Add a break on the same dimension; the two records coexist.
    let crossing2 = line_entity(LINE_H, point(-1.0, -2.0), point(11.0, -2.0), 4);
    let (mut app, mut session) = {
        drop((app, session));
        fixture(vec![crossing2])
    };
    select_ids(&mut session, &[DIM]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 3.0, y: -5.0 }),
    )
    .unwrap();
    select_ids(&mut session, &[DIM, LINE_H]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    let saved = stored_dimension(&app, DIM);
    assert!(saved.jog().is_some());
    assert_eq!(saved.breaks().len(), 2);

    let document = &app.workspace.documents[&DocumentId(1)];
    let snapshot = document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot");
    let reopened = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let entity = reopened.entity(EntityId(DIM)).expect("dimension entity");
    let SemanticGeometry::Dimension(dimension) = &entity.geometry else {
        panic!("expected a dimension");
    };
    assert_eq!(dimension.jog(), saved.jog());
    assert_eq!(dimension.breaks(), saved.breaks());
    assert_eq!(dimension.display(), saved.display());
    assert_eq!(dimension.measurement(), saved.measurement());
}
