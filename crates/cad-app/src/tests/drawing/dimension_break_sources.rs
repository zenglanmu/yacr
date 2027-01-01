//! R62 associative `DIMBREAK`: a recorded gap follows its crossing source.
//!
//! Pinned contracts:
//!
//! * `DIMBREAK` records the selected crossing entity ids on each gap it
//!   computes (an associative gap);
//! * moving/rotating/gripping a crossing source recomputes the gap in the
//!   **same transaction** and **one undo step** as the source edit, with the
//!   named `dimbreak.rebuilt` diagnostic; undo/redo restore both rows together;
//! * erasing a crossing source removes its gaps and reports
//!   `dimbreak.source_lost`; moving it off the drawn lines removes its gaps and
//!   reports `dimbreak.source_no_intersection`; other sources' gaps stay;
//! * moving the dimension together with its source re-derives the gaps at the
//!   transformed crossing (never double-transformed);
//! * a static gap (no recorded source, e.g. a pre-R62 record) is never
//!   recomputed;
//! * `DIMBREAK` with only the dimension selected still clears every break
//!   (associative and static) and reports `dimbreak.removed`;
//! * a dimension on a locked layer is skipped by the automatic rebuild (same
//!   rule as the associative-dimension hook).

#![allow(unused_imports, unused_macros)]
use super::dimension_edit::{ent, p3, standard_style};
use super::*;
use crate::grips::{GripId, GripKind};
use crate::GripStretchCommand;

use cad_domain::{
    DimensionBreak, DimensionBreakSource, DimensionBreakSourceKind, DimensionBreakTarget,
};

const DIM: u128 = 901;
const DIM_LAYER: LayerId = LayerId(5);
const LINE_V: u128 = 910;
const LINE_H: u128 = 911;

fn line_entity(id: u128, a: Point3, b: Point3, order: i64) -> DbEntity {
    ent(id, SemanticGeometry::Line { start: a, end: b }, order)
}

fn vertical_line(x: f64) -> DbEntity {
    line_entity(LINE_V, point(x, -10.0), point(x, 0.0), 3)
}

fn horizontal_line(y: f64) -> DbEntity {
    line_entity(LINE_H, point(-1.0, y), point(11.0, y), 4)
}

fn linear_dimension() -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.0 },
            points: DimensionPoints::Linear {
                first: point(0.0, 0.0),
                second: point(10.0, 0.0),
                dimension_line: point(5.0, -5.0),
            },
            text_middle: point(0.0, 0.0),
            text_rotation: 0.0,
            normal: p3(0.0, 0.0, 1.0),
        },
        "Standard".to_string(),
        standard_style(),
        None,
    )
    .expect("linear dimension fixture")
}

/// One linear dimension on layer 5 and the requested crossings on layer 0.
fn fixture(dim: DimensionGeometry, crossings: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for id in [LayerId(0), DIM_LAYER] {
        b.insert_layer(Layer {
            id,
            name: if id == DIM_LAYER {
                "DIMS".into()
            } else {
                "0".into()
            },
            visible: true,
        })
        .unwrap();
    }
    b.insert_dim_style(cad_db::DimStyle::standard_metric(DimStyleId(0)))
        .unwrap();
    b.insert_layout(cad_db::Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    let mut dim_entity = ent(DIM, SemanticGeometry::Dimension(Box::new(dim)), 0);
    dim_entity.layer = DIM_LAYER;
    b.insert_entity(dim_entity).unwrap();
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

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == code)
}

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-7
}

fn approx_point(a: Point3, b: Point3) -> bool {
    approx(a.x, b.x) && approx(a.y, b.y) && approx(a.z, b.z)
}

/// The horizontal spans `(x_lo, x_hi)` of display lines on `y`.
fn horizontal_spans(dimension: &DimensionGeometry, y: f64) -> Vec<(f64, f64)> {
    let mut spans: Vec<(f64, f64)> = dimension
        .display()
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Line { start, end }
                if approx(start.y, y) && approx(end.y, y) && (start.x - end.x).abs() > 1e-12 =>
            {
                Some((start.x.min(end.x), start.x.max(end.x)))
            }
            _ => None,
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

fn line_source() -> DimensionBreakSource {
    DimensionBreakSource::new(EntityId(LINE_V), DimensionBreakSourceKind::Line).expect("source")
}

fn break_dimension(app: &mut Application, session: &mut SessionState, crossings: &[u128]) {
    let mut ids = vec![DIM];
    ids.extend_from_slice(crossings);
    select_ids(session, &ids);
    execute(app, session, CommandId::DimBreak, CommandPayload::None).expect("DIMBREAK");
}

fn move_entities(
    app: &mut Application,
    session: &mut SessionState,
    ids: &[u128],
    delta: Point3,
) -> CommandOutcome {
    select_ids(session, ids);
    execute(
        app,
        session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: ids.iter().copied().map(ref_of).collect(),
            delta,
        },
    )
    .expect("MOVE")
}

#[test]
fn dimbreak_records_crossing_sources_and_a_moved_source_rebuilds_in_one_transaction() {
    let (mut app, mut session) = fixture(linear_dimension(), vec![vertical_line(5.0)]);
    let before = stored_dimension(&app, DIM);
    break_dimension(&mut app, &mut session, &[LINE_V]);

    let after_command = stored_dimension(&app, DIM);
    assert_eq!(after_command.breaks().len(), 1);
    assert_eq!(after_command.breaks()[0].sources(), &[line_source()]);
    assert_eq!(
        after_command.breaks()[0].target(),
        DimensionBreakTarget::DimensionLine
    );
    assert!(approx_point(
        after_command.breaks()[0].start(),
        point(4.5, -5.0)
    ));
    assert!(approx_point(
        after_command.breaks()[0].end(),
        point(5.5, -5.0)
    ));

    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    let moved = move_entities(&mut app, &mut session, &[LINE_V], p3(2.0, 0.0, 0.0));

    assert!(
        has_diagnostic(&moved, "dimbreak.rebuilt"),
        "{:?}",
        moved.diagnostics
    );
    assert!(!has_diagnostic(&moved, "dimbreak.source_lost"));
    assert!(!has_diagnostic(&moved, "dimbreak.source_no_intersection"));
    assert_eq!(
        moved.changes.as_ref().expect("change set").changes.len(),
        2,
        "the moved crossing and the rebuilt dimension are one transaction"
    );
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    assert_eq!(undo_depth(&app), undo_before + 1);

    let after = stored_dimension(&app, DIM);
    assert_eq!(after.breaks().len(), 1, "{:?}", after.breaks());
    assert!(approx_point(after.breaks()[0].start(), point(6.5, -5.0)));
    assert!(approx_point(after.breaks()[0].end(), point(7.5, -5.0)));
    assert_eq!(after.breaks()[0].sources(), &[line_source()]);
    assert_eq!(after.measurement(), before.measurement());
    let spans = horizontal_spans(&after, -5.0);
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!(
        approx(spans[0].0, 0.0) && approx(spans[0].1, 6.5),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].0, 7.5) && approx(spans[1].1, 10.0),
        "{spans:?}"
    );

    // One undo step restores the source and the old gap together.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_dimension(&app, DIM), after_command);
    match stored_geometry(&app, LINE_V) {
        SemanticGeometry::Line { start, .. } => assert!(approx(start.x, 5.0)),
        other => panic!("expected the restored line, got {other:?}"),
    }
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
fn erasing_a_crossing_source_removes_its_gaps_with_dimbreak_source_lost() {
    let (mut app, mut session) = fixture(linear_dimension(), vec![vertical_line(5.0)]);
    break_dimension(&mut app, &mut session, &[LINE_V]);
    let with_gap = stored_dimension(&app, DIM);
    let undo_before = undo_depth(&app);

    select_ids(&mut session, &[LINE_V]);
    let erased = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE crossing");

    let lost = erased
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "dimbreak.source_lost")
        .expect("the lost source is named");
    assert!(
        lost.message.contains(&format!("entity {}", LINE_V)),
        "the refusal names the source: {}",
        lost.message
    );
    assert!(has_diagnostic(&erased, "dimbreak.rebuilt"));
    assert_eq!(
        erased.changes.as_ref().expect("change set").changes.len(),
        2,
        "the erased source and the gap-free dimension are one transaction"
    );
    assert_eq!(undo_depth(&app), undo_before + 1);
    let after = stored_dimension(&app, DIM);
    assert!(
        after.breaks().is_empty(),
        "the erased source's gap is removed: {:?}",
        after.breaks()
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_dimension(&app, DIM),
        with_gap,
        "undo restores the gap"
    );
    assert!(matches!(
        stored_geometry(&app, LINE_V),
        SemanticGeometry::Line { .. }
    ));
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert!(stored_dimension(&app, DIM).breaks().is_empty());
}

#[test]
fn moving_a_source_off_the_lines_removes_its_gaps_and_keeps_the_others() {
    let (mut app, mut session) = fixture(
        linear_dimension(),
        vec![vertical_line(5.0), horizontal_line(-2.0)],
    );
    break_dimension(&mut app, &mut session, &[LINE_V, LINE_H]);
    let before = stored_dimension(&app, DIM);
    assert_eq!(before.breaks().len(), 3, "{:?}", before.breaks());

    // Move the horizontal line from y = -2 (crossing both extension lines) to
    // y = 8 (crossing nothing). Its two gaps go; the vertical line's gap stays.
    let moved = move_entities(&mut app, &mut session, &[LINE_H], p3(0.0, 10.0, 0.0));
    assert!(
        has_diagnostic(&moved, "dimbreak.source_no_intersection"),
        "{:?}",
        moved.diagnostics
    );
    assert!(has_diagnostic(&moved, "dimbreak.rebuilt"));
    assert_eq!(moved.changes.as_ref().expect("change set").changes.len(), 2);
    let after = stored_dimension(&app, DIM);
    assert_eq!(after.breaks().len(), 1, "{:?}", after.breaks());
    let gap = &after.breaks()[0];
    assert_eq!(gap.target(), DimensionBreakTarget::DimensionLine);
    assert!(approx_point(gap.start(), point(4.5, -5.0)));
    assert!(approx_point(gap.end(), point(5.5, -5.0)));
    assert_eq!(gap.sources(), &[line_source()]);
}

#[test]
fn a_dimension_moved_with_its_source_keeps_the_gaps_at_the_transformed_crossing() {
    let (mut app, mut session) = fixture(linear_dimension(), vec![vertical_line(5.0)]);
    break_dimension(&mut app, &mut session, &[LINE_V]);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let moved = move_entities(&mut app, &mut session, &[DIM, LINE_V], p3(100.0, 0.0, 0.0));
    assert_eq!(
        moved.changes.as_ref().expect("change set").changes.len(),
        2,
        "the dimension and its source are one transaction"
    );
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    assert_eq!(undo_depth(&app), undo_before + 1);

    let after = stored_dimension(&app, DIM);
    assert_eq!(after.breaks().len(), 1, "{:?}", after.breaks());
    let gap = &after.breaks()[0];
    // The gap sits at the transformed crossing (105, -5), not at a
    // double-transformed position.
    assert!(approx_point(gap.start(), point(104.5, -5.0)), "{gap:?}");
    assert!(approx_point(gap.end(), point(105.5, -5.0)), "{gap:?}");
    assert_eq!(gap.sources(), &[line_source()]);
    let spans = horizontal_spans(&after, -5.0);
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!(
        approx(spans[0].0, 100.0) && approx(spans[0].1, 104.5),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].0, 105.5) && approx(spans[1].1, 110.0),
        "{spans:?}"
    );
}

#[test]
fn static_breaks_are_not_recomputed_when_a_crossing_moves() {
    let static_gap = DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        point(4.5, -5.0),
        point(5.5, -5.0),
    )
    .expect("static gap");
    let dim = linear_dimension()
        .with_breaks(vec![static_gap])
        .expect("static break applies");
    let (mut app, mut session) = fixture(dim, vec![vertical_line(5.0)]);
    let before = stored_dimension(&app, DIM);
    assert_eq!(before.breaks().len(), 1);

    let moved = move_entities(&mut app, &mut session, &[LINE_V], p3(2.0, 0.0, 0.0));
    assert!(
        !has_diagnostic(&moved, "dimbreak.rebuilt"),
        "{:?}",
        moved.diagnostics
    );
    assert!(!has_diagnostic(&moved, "dimbreak.source_lost"));
    assert_eq!(
        moved.changes.as_ref().expect("change set").changes.len(),
        1,
        "only the crossing moved; the static break is never touched"
    );
    assert_eq!(
        stored_dimension(&app, DIM),
        before,
        "a source-less gap stays exactly where it was recorded"
    );
}

#[test]
fn dimbreak_with_only_the_dimension_clears_associative_and_static_breaks() {
    let static_gap = DimensionBreak::new(
        DimensionBreakTarget::ExtensionLine1,
        point(0.0, -1.5),
        point(0.0, -2.5),
    )
    .expect("static gap");
    let dim = linear_dimension()
        .with_breaks(vec![static_gap])
        .expect("static break applies");
    let (mut app, mut session) = fixture(dim, vec![vertical_line(5.0)]);
    // Add an associative gap beside the static one.
    break_dimension(&mut app, &mut session, &[LINE_V]);
    let before = stored_dimension(&app, DIM);
    assert_eq!(before.breaks().len(), 2, "{:?}", before.breaks());

    select_ids(&mut session, &[DIM]);
    let removed = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .expect("DIMBREAK remove");
    assert!(
        has_diagnostic(&removed, "dimbreak.removed"),
        "{:?}",
        removed.diagnostics
    );
    assert!(!has_diagnostic(&removed, "dimbreak.source_lost"));
    assert!(!has_diagnostic(&removed, "dimbreak.rebuilt"));
    let after = stored_dimension(&app, DIM);
    assert!(after.breaks().is_empty(), "{:?}", after.breaks());

    // A later source edit does not resurrect a removed gap.
    let moved = move_entities(&mut app, &mut session, &[LINE_V], p3(2.0, 0.0, 0.0));
    assert!(
        !has_diagnostic(&moved, "dimbreak.rebuilt"),
        "{:?}",
        moved.diagnostics
    );
    assert_eq!(
        moved.changes.as_ref().expect("change set").changes.len(),
        1,
        "only the source moves once every break was removed"
    );
    assert!(stored_dimension(&app, DIM).breaks().is_empty());
}

#[test]
fn a_locked_dimension_layer_skips_the_automatic_break_rebuild() {
    let (mut app, mut session) = fixture(linear_dimension(), vec![vertical_line(5.0)]);
    break_dimension(&mut app, &mut session, &[LINE_V]);
    let with_gap = stored_dimension(&app, DIM);

    // Lock the dimension's own layer (the crossing line is on layer 0).
    select_ids(&mut session, &[DIM]);
    execute(
        &mut app,
        &mut session,
        CommandId::LayLck,
        CommandPayload::None,
    )
    .expect("LAYLCK");

    let moved = move_entities(&mut app, &mut session, &[LINE_V], p3(2.0, 0.0, 0.0));
    assert!(
        !has_diagnostic(&moved, "dimbreak.rebuilt"),
        "{:?}",
        moved.diagnostics
    );
    assert_eq!(
        moved.changes.as_ref().expect("change set").changes.len(),
        1,
        "the locked dimension is not rewritten"
    );
    assert_eq!(
        stored_dimension(&app, DIM),
        with_gap,
        "a locked dimension keeps its stored gaps"
    );
}

#[test]
fn a_grip_stretch_of_a_crossing_line_rebuilds_the_gap() {
    let (mut app, mut session) = fixture(linear_dimension(), vec![vertical_line(5.0)]);
    break_dimension(&mut app, &mut session, &[LINE_V]);
    let revision_before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        CommandPayload::GripStretch(Box::new(GripStretchCommand {
            id: GripId {
                entity: EntityId(LINE_V),
                kind: GripKind::Endpoint,
                index: 0,
            },
            to: p3(7.0, -10.0, 0.0),
            others: Vec::new(),
        })),
    )
    .expect("GRIPSTRETCH line endpoint");

    assert!(
        has_diagnostic(&outcome, "dimbreak.rebuilt"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2,
        "the stretched crossing and the rebuilt dimension are one transaction"
    );
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    // The line (7,-10)-(5,0) crosses y = -5 at x = 6.
    let after = stored_dimension(&app, DIM);
    assert_eq!(after.breaks().len(), 1, "{:?}", after.breaks());
    let gap = &after.breaks()[0];
    assert!(approx_point(gap.start(), point(5.5, -5.0)), "{gap:?}");
    assert!(approx_point(gap.end(), point(6.5, -5.0)), "{gap:?}");
    assert_eq!(gap.sources(), &[line_source()]);
}
