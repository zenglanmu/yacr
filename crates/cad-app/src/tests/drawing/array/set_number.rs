#![allow(unused_imports, unused_macros)]
use super::*;

/// Set a numeric session tool parameter (the typed channel validates it).
pub(crate) fn set_number(session: &mut SessionState, parameter: ToolParameter, value: f64) {
    session
        .set_tool_parameter(parameter, ToolValue::Number(value))
        .unwrap_or_else(|error| panic!("{parameter:?} = {value} refused: {error}"));
}
/// A drawing with one LINE (id 1) `(0,0)-(2,0)` on layer 0. Its bounding-box
/// lower-left is the origin, so it is a clean array base point.
pub(crate) fn one_line_app() -> (Application, SessionState) {
    array_app(vec![(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(2.0, 0.0),
        },
    )])
}
/// A drawing with a supported LINE (id 1) and an untransformable Opaque entity
/// (id 2).
pub(crate) fn line_and_opaque_app() -> (Application, SessionState) {
    array_app(vec![
        (
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(2.0, 0.0),
            },
        ),
        (
            2,
            SemanticGeometry::Opaque {
                type_key: "ACAD_PROXY_ENTITY".into(),
                version: 1,
                payload: vec![1, 2, 3],
            },
        ),
    ])
}
/// Build an application with layer 0 and the given model-space entities.
pub(crate) fn array_app(entities: Vec<(u128, SemanticGeometry)>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (index, (id, geometry)) in entities.into_iter().enumerate() {
        b.insert_entity(ent(id, geometry, index as i64)).unwrap();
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
/// Every model-space LINE's `(start, end)`, sorted by `(start, end)` so the array
/// assertions are order-independent.
pub(crate) fn all_lines(app: &Application) -> Vec<(Point3, Point3)> {
    let mut lines: Vec<(Point3, Point3)> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect();
    lines.sort_by(|a, b| {
        (a.0.x, a.0.y, a.1.x, a.1.y)
            .partial_cmp(&(b.0.x, b.0.y, b.1.x, b.1.y))
            .expect("finite coordinates")
    });
    lines
}
/// A LINE whose two endpoints are exactly `a`/`b` (either order).
pub(crate) fn line_at(a: Point3, b: Point3) -> (Point3, Point3) {
    (a, b)
}
/// Whether two line lists match within `1e-9` on every coordinate (polar
/// placement uses trigonometry, so the coordinates are near- but not exactly the
/// declared values).
pub(crate) fn lines_near(actual: &[(Point3, Point3)], expected: &[(Point3, Point3)]) -> bool {
    let near = |a: Point3, b: Point3| {
        (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
    };
    actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|((a0, a1), (e0, e1))| near(*a0, *e0) && near(*a1, *e1))
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn array_rect_payload(refs: Vec<SelectionRef>) -> CommandPayload {
    CommandPayload::ArrayRect { refs }
}
pub(crate) fn array_polar_payload(refs: Vec<SelectionRef>, center: Point3) -> CommandPayload {
    CommandPayload::ArrayPolar { refs, center }
}
#[test]
pub(crate) fn array_rect_spacing_is_the_distance_between_base_points_and_grows_up_and_right() {
    let (mut app, mut session) = one_line_app();
    // 3 rows x 2 columns: cell (row, column) offsets by (column*10, row*5). The
    // grid total counts the source, so 3*2 - 1 = 5 copies are inserted.
    set_number(&mut session, ToolParameter::ArrayRows, 3.0);
    set_number(&mut session, ToolParameter::ArrayColumns, 2.0);
    set_number(&mut session, ToolParameter::ArrayRowSpacing, 5.0);
    set_number(&mut session, ToolParameter::ArrayColumnSpacing, 10.0);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .unwrap();
    // 3*2 - 1 = 5 independent copies (the source's own cell is skipped).
    assert_eq!(outcome.objects.len(), 5);
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    // The source is retained (our rule) plus the five copies at every cell except
    // the source's own (0, 0).
    let mut expected: Vec<(Point3, Point3)> = vec![line_at(point(0.0, 0.0), point(2.0, 0.0))];
    for row in 0..3 {
        for column in 0..2 {
            if row == 0 && column == 0 {
                continue;
            }
            let dx = column as f64 * 10.0;
            let dy = row as f64 * 5.0;
            expected.push(line_at(point(dx, dy), point(dx + 2.0, dy)));
        }
    }
    expected.sort_by(|a, b| {
        (a.0.x, a.0.y, a.1.x, a.1.y)
            .partial_cmp(&(b.0.x, b.0.y, b.1.x, b.1.y))
            .unwrap()
    });
    assert_eq!(
        all_lines(&app),
        expected,
        "spacing is the distance between base points, growing up and to the right"
    );
}
#[test]
pub(crate) fn array_rect_single_cell_produces_no_copies_with_an_explicit_diagnostic() {
    // rows x columns counts the source object, so a 1x1 array inserts nothing and
    // leaves the source in place. 0 is a result, reported explicitly.
    let (mut app, mut session) = one_line_app();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 0, "a 1x1 array produces no copies");
    assert!(outcome.changes.is_none(), "no transaction is opened");
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(entity_count(&app), 1, "the source is retained");
    assert_eq!(undo_depth(&app), 0, "no history entry");
    assert_eq!(
        all_lines(&app),
        vec![line_at(point(0.0, 0.0), point(2.0, 0.0))],
        "the source line is untouched"
    );
    // The explicit diagnostic names the 0-copy result (never a silent success).
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.arrayrect")
        .expect("a no-copy array reports a diagnostic");
    assert!(
        diagnostic.message.contains("0 copies"),
        "{}",
        diagnostic.message
    );
}
#[test]
pub(crate) fn array_rect_rows_or_columns_of_one_produce_no_offset() {
    // 3 rows x 1 column: only row offsets, no column offset (columnSpacing is
    // deliberately non-zero to prove it is never applied).
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayRows, 3.0);
    set_number(&mut session, ToolParameter::ArrayColumns, 1.0);
    set_number(&mut session, ToolParameter::ArrayRowSpacing, 4.0);
    set_number(&mut session, ToolParameter::ArrayColumnSpacing, 99.0);
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .unwrap();
    assert_eq!(entity_count(&app), 3, "source + 2 row copies");
    for (start, _) in all_lines(&app) {
        assert_eq!(start.x, 0.0, "a single column applies no column offset");
    }

    // 1 row x 3 columns: only column offsets, no row offset.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayRows, 1.0);
    set_number(&mut session, ToolParameter::ArrayColumns, 3.0);
    set_number(&mut session, ToolParameter::ArrayRowSpacing, 99.0);
    set_number(&mut session, ToolParameter::ArrayColumnSpacing, 4.0);
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .unwrap();
    assert_eq!(entity_count(&app), 3, "source + 2 column copies");
    for (start, _) in all_lines(&app) {
        assert_eq!(start.y, 0.0, "a single row applies no row offset");
    }
}
#[test]
pub(crate) fn array_count_at_cap_is_accepted_and_cap_plus_one_is_refused() {
    // At the cap: `rows x columns - 1` copies of one source is exactly
    // MAX_ARRAY_ENTITIES, so rows x columns = 100001.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayRows, 100_001.0);
    set_number(&mut session, ToolParameter::ArrayColumns, 1.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .unwrap();
    assert_eq!(
        outcome.objects.len(),
        100_000,
        "the count exactly at the cap is accepted"
    );

    // One above the cap is refused explicitly, never truncated.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayRows, 100_002.0);
    set_number(&mut session, ToolParameter::ArrayColumns, 1.0);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .expect_err("above the cap is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(revision(&app), before, "a refusal changes nothing");
    assert_eq!(entity_count(&app), 1, "only the source remains");
    assert_eq!(undo_depth(&app), 0, "a refusal records no history");
}
#[test]
pub(crate) fn array_rect_negative_spacing_arrays_in_the_negative_direction() {
    // `-ARRAY`'s negative spacing arrays the opposite way: the cell offset *is*
    // `row · rowSpacing` / `column · columnSpacing`, so a negative value needs no
    // separate code path and never mirrors the source.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayRows, 2.0);
    set_number(&mut session, ToolParameter::ArrayColumns, 2.0);
    set_number(&mut session, ToolParameter::ArrayRowSpacing, -5.0);
    set_number(&mut session, ToolParameter::ArrayColumnSpacing, -10.0);
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .unwrap();
    let mut expected: Vec<(Point3, Point3)> = vec![line_at(point(0.0, 0.0), point(2.0, 0.0))];
    for (row, column) in [(0usize, 1usize), (1, 0), (1, 1)] {
        let dx = column as f64 * -10.0;
        let dy = row as f64 * -5.0;
        expected.push(line_at(point(dx, dy), point(dx + 2.0, dy)));
    }
    expected.sort_by(|a, b| {
        (a.0.x, a.0.y, a.1.x, a.1.y)
            .partial_cmp(&(b.0.x, b.0.y, b.1.x, b.1.y))
            .unwrap()
    });
    assert_eq!(
        all_lines(&app),
        expected,
        "a negative spacing arrays down/left without mirroring the source"
    );

    // The channel still refuses a non-finite spacing, so the command's own
    // finite check can only be reached through a bypassed store.
    assert!(
        session_refuses(
            ToolParameter::ArrayColumnSpacing,
            ToolValue::Number(f64::INFINITY)
        ),
        "a non-finite spacing has no direction"
    );
}
#[test]
pub(crate) fn array_rect_refuses_an_empty_selection() {
    let (mut app, mut session) = one_line_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(Vec::new()),
    )
    .expect_err("an empty selection is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 1);
}
#[test]
pub(crate) fn array_rect_refuses_an_untransformable_source_and_writes_nothing() {
    // A supported LINE plus an Opaque entity: the whole command fails rather than
    // dropping the untransformable source from the array. rows = 2 so the array
    // really produces copies (and therefore probes the transform).
    let (mut app, mut session) = line_and_opaque_app();
    set_number(&mut session, ToolParameter::ArrayRows, 2.0);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1), ref_of(2)]),
    )
    .expect_err("an untransformable source refuses the whole command");
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert_eq!(revision(&app), before, "a refusal changes nothing");
    assert_eq!(entity_count(&app), 2, "both sources are retained");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn array_rect_multi_copy_array_is_one_transaction_and_one_undo_step() {
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayRows, 2.0);
    set_number(&mut session, ToolParameter::ArrayColumns, 2.0);
    set_number(&mut session, ToolParameter::ArrayRowSpacing, 3.0);
    set_number(&mut session, ToolParameter::ArrayColumnSpacing, 3.0);
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayRectangular,
        array_rect_payload(vec![ref_of(1)]),
    )
    .unwrap();
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step for a three-copy array");
    assert_eq!(entity_count(&app), 4, "source + three copies (2x2 - 1)");

    // Undo restores the document exactly.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(entity_count(&app), 1, "undo removes every copy");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(
        all_lines(&app),
        vec![line_at(point(0.0, 0.0), point(2.0, 0.0))],
        "the source line is exactly restored"
    );
}
