#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const BASE_ID: u128 = 701;
pub(crate) const TARGET_A: u128 = 702;
pub(crate) const TARGET_B: u128 = 703;
pub(crate) const ALIGNED_ID: u128 = 704;
pub(crate) const RADIAL_ID: u128 = 705;
pub(crate) const LINE_ID: u128 = 706;
pub(crate) const PAPER_ID: u128 = 707;
pub(crate) fn standard_style(dimdli: f64) -> DimensionStyleValues {
    // `DimStyle::resolved` substitutes the documented 3.75 default for a
    // non-positive DIMDLI, so the **stored snapshot** is set directly here: the
    // bad-spacing guard must be reachable from a degenerate snapshot.
    let mut values = cad_db::DimStyle::standard_metric(DimStyleId(0)).resolved(
        "Standard".to_string(),
        StyleId(0),
        None,
    );
    values.dim_line_increment = dimdli;
    values
}
pub(crate) fn synthesized(
    kind: DimensionKind,
    points: DimensionPoints,
    dimdli: f64,
) -> DimensionGeometry {
    synthesized_with_style(kind, points, standard_style(dimdli))
}
pub(crate) fn synthesized_with_style(
    kind: DimensionKind,
    points: DimensionPoints,
    style: DimensionStyleValues,
) -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind,
            points,
            text_middle: point(0.0, 0.0),
            text_rotation: 0.0,
            normal: p3(0.0, 0.0, 1.0),
        },
        "Standard".to_string(),
        style,
        None,
    )
    .expect("the fixture dimension synthesizes")
}
pub(crate) fn linear_entity(
    first: Point3,
    second: Point3,
    location: Point3,
    rotation: f64,
    dimdli: f64,
) -> SemanticGeometry {
    SemanticGeometry::Dimension(Box::new(synthesized(
        DimensionKind::Linear { rotation },
        DimensionPoints::Linear {
            first,
            second,
            dimension_line: location,
        },
        dimdli,
    )))
}
pub(crate) fn ent_in_space(
    id: u128,
    geometry: SemanticGeometry,
    order: i64,
    space: SpaceId,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: order,
    }
}
/// A drawing whose base dimension line is 10 units below its measured segment,
/// plus two targets at arbitrary dimension lines and one object of every shape
/// DIMSPACE must refuse.
pub(crate) fn space_app(
    dimdli: f64,
    base_location: Point3,
    base_text_height: f64,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    let mut base_style = standard_style(dimdli);
    base_style.text_height = base_text_height;
    b.insert_entity(ent(
        BASE_ID,
        SemanticGeometry::Dimension(Box::new(synthesized_with_style(
            DimensionKind::Linear { rotation: 0.0 },
            DimensionPoints::Linear {
                first: point(0.0, 0.0),
                second: point(10.0, 0.0),
                dimension_line: base_location,
            },
            base_style,
        ))),
        0,
    ))
    .unwrap();
    // Target A: its own measured segment, deliberately off any row.
    b.insert_entity(ent_in_space(
        TARGET_A,
        linear_entity(
            point(20.0, 5.0),
            point(30.0, 5.0),
            point(25.0, -3.0),
            0.0,
            dimdli,
        ),
        1,
        SpaceId::Model,
    ))
    .unwrap();
    // Target B: another rotation and dimension line.
    b.insert_entity(ent_in_space(
        TARGET_B,
        linear_entity(
            point(40.0, 0.0),
            point(50.0, 0.0),
            point(45.0, -20.0),
            0.0,
            dimdli,
        ),
        2,
        SpaceId::Model,
    ))
    .unwrap();
    b.insert_entity(ent_in_space(
        ALIGNED_ID,
        SemanticGeometry::Dimension(Box::new(synthesized(
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first: point(0.0, 60.0),
                second: point(10.0, 70.0),
                dimension_line: point(0.0, 70.0),
            },
            dimdli,
        ))),
        3,
        SpaceId::Model,
    ))
    .unwrap();
    b.insert_entity(ent_in_space(
        RADIAL_ID,
        SemanticGeometry::Dimension(Box::new(synthesized(
            DimensionKind::Radius,
            DimensionPoints::Radial {
                center: point(40.0, 0.0),
                point_on_arc: point(45.0, 0.0),
                leader_length: 0.0,
            },
            dimdli,
        ))),
        4,
        SpaceId::Model,
    ))
    .unwrap();
    b.insert_entity(ent_in_space(
        LINE_ID,
        SemanticGeometry::Line {
            start: point(0.0, 50.0),
            end: point(10.0, 50.0),
        },
        5,
        SpaceId::Model,
    ))
    .unwrap();
    b.insert_entity(ent_in_space(
        PAPER_ID,
        linear_entity(
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(5.0, -10.0),
            0.0,
            dimdli,
        ),
        6,
        SpaceId::Paper(LayoutId(1)),
    ))
    .unwrap();
    let mut style = cad_db::DimStyle::standard_metric(DimStyleId(0));
    style.dim_line_increment = dimdli;
    b.insert_dim_style(style).unwrap();
    let drawing = b.finish().unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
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
pub(crate) fn default_app() -> (Application, SessionState) {
    space_app(4.0, point(5.0, -10.0), 2.5)
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().copied().map(ref_of));
}
pub(crate) fn stored(app: &Application, id: u128) -> DimensionGeometry {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the dimension entity");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => (**dimension).clone(),
        other => panic!("expected a dimension, got {other:?}"),
    }
}
pub(crate) fn linear_points(dimension: &DimensionGeometry) -> (Point3, Point3, Point3) {
    match &dimension.definition().points {
        DimensionPoints::Linear {
            first,
            second,
            dimension_line,
        } => (*first, *second, *dimension_line),
        other => panic!("expected Linear points, got {other:?}"),
    }
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
#[test]
pub(crate) fn targets_are_spaced_at_repeated_base_measurement_away_from_the_measured_geometry() {
    let (mut app, mut session) = default_app();
    select(&mut session, &[BASE_ID, TARGET_A, TARGET_B]);
    let before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(out.objects.len(), 2, "the base is never rewritten");
    let changes = out.changes.expect("change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1, "one revision bump");
    assert_eq!(
        out.diagnostics[0].code, "dimspace.applied",
        "the success diagnostic names the applied state"
    );

    // Auto = twice the base dimension's style text height (2 x 2.5 = 5), along
    // -Y (the base line is below its geometry), at
    // `base.location + n̂ · (i · 5)`.
    let (first, second, line) = linear_points(&stored(&app, TARGET_A));
    assert_eq!((first, second), (point(20.0, 5.0), point(30.0, 5.0)));
    assert_eq!(line, point(5.0, -15.0), "target A row 1");
    assert!(approx(stored(&app, TARGET_A).measurement(), 10.0));
    let (first, second, line) = linear_points(&stored(&app, TARGET_B));
    assert_eq!((first, second), (point(40.0, 0.0), point(50.0, 0.0)));
    assert_eq!(line, point(5.0, -20.0), "target B row 2");
    assert!(approx(stored(&app, TARGET_B).measurement(), 10.0));
    // The base is untouched.
    assert_eq!(linear_points(&stored(&app, BASE_ID)).2, point(5.0, -10.0));
}
#[test]
pub(crate) fn explicit_spacing_produces_exact_offsets_in_one_undo_step() {
    let (mut app, mut session) = default_app();
    select(&mut session, &[BASE_ID, TARGET_A, TARGET_B]);
    let before_undo = undo_depth(&app);
    let before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::DimSpace(Some(2.5)),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 2);
    assert_eq!(out.changes.as_ref().unwrap().after.0, before.0 + 1);
    // Explicit 2.5: rows at -12.5 and -15, independent of the style DIMDLI (4).
    assert_eq!(linear_points(&stored(&app, TARGET_A)).2, point(5.0, -12.5));
    assert_eq!(linear_points(&stored(&app, TARGET_B)).2, point(5.0, -15.0));
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(linear_points(&stored(&app, TARGET_A)).2, point(25.0, -3.0));
    assert_eq!(linear_points(&stored(&app, TARGET_B)).2, point(45.0, -20.0));
}
#[test]
pub(crate) fn aligned_dimensions_work_as_base_and_keep_their_subtype_as_targets() {
    // Aligned base: direction 45° from (0,60) -> (10,70), dimension line at
    // (0,70). Explicit spacing 2 moves target A along the base's away normal.
    let (mut app, mut session) = default_app();
    select(&mut session, &[ALIGNED_ID, TARGET_A]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::DimSpace(Some(2.0)),
    )
    .unwrap();
    let (_, _, line) = linear_points(&stored(&app, TARGET_A));
    let expected = point(
        0.0 - 2.0 * (std::f64::consts::FRAC_1_SQRT_2),
        70.0 + 2.0 * (std::f64::consts::FRAC_1_SQRT_2),
    );
    assert!(
        approx(line.x, expected.x) && approx(line.y, expected.y),
        "got {line:?}"
    );

    // Aligned target: subtype and measured points are preserved; only the
    // dimension line moves down one explicit row.
    let (mut app, mut session) = default_app();
    select(&mut session, &[BASE_ID, ALIGNED_ID]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::DimSpace(Some(2.0)),
    )
    .unwrap();
    let aligned = stored(&app, ALIGNED_ID);
    assert_eq!(aligned.kind(), DimensionKind::Aligned, "subtype preserved");
    let (first, second, line) = linear_points(&aligned);
    assert_eq!((first, second), (point(0.0, 60.0), point(10.0, 70.0)));
    // The row is measured from the **base** dimension line (5, -10) along the
    // base's away normal (0, -1), not from the target's old line.
    assert_eq!(line, point(5.0, -12.0), "aligned target row 1");
    assert!(approx(aligned.measurement(), 200.0f64.sqrt()));
}
#[test]
pub(crate) fn one_transaction_one_undo_step_and_all_targets_restore() {
    let (mut app, mut session) = default_app();
    select(&mut session, &[BASE_ID, TARGET_A, TARGET_B]);
    let before_undo = undo_depth(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(app.can_undo(&DocumentId(1)));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        linear_points(&stored(&app, TARGET_A)).2,
        point(25.0, -3.0),
        "one undo restores every staged target"
    );
    assert_eq!(linear_points(&stored(&app, TARGET_B)).2, point(45.0, -20.0));
}
