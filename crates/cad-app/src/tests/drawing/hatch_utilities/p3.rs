#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn hatch_geometry(loops: Vec<HatchLoop>, elevation: f64) -> SemanticGeometry {
    let hatch = HatchGeometry::new(
        loops,
        HatchPlane::new(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            elevation,
        ),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch must be valid");
    SemanticGeometry::Hatch(Box::new(hatch))
}
pub(crate) fn ring(points: &[[f64; 2]], bulges: Vec<f64>) -> HatchLoop {
    HatchLoop::new(
        points.to_vec(),
        bulges,
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
}
pub(crate) fn straight_ring(points: &[[f64; 2]]) -> HatchLoop {
    ring(points, vec![0.0; points.len()])
}
/// A circle of radius 1 around `(5, 3)` in the hatch OCS frame: four quarter
/// arcs, exactly the loop `HATCH` itself writes for a circle boundary.
pub(crate) fn circle_ring() -> HatchLoop {
    ring(
        &[[6.0, 3.0], [5.0, 4.0], [4.0, 3.0], [5.0, 2.0]],
        vec![std::f64::consts::FRAC_PI_8.tan(); 4],
    )
}
pub(crate) fn entity(
    id: u128,
    layer: LayerId,
    space: SpaceId,
    geometry: SemanticGeometry,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: match &geometry {
                SemanticGeometry::Hatch(_) => "AcDbHatch".into(),
                _ => "AcDbEntity".into(),
            },
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn build(entities: Vec<DbEntity>, mode: AppMode) -> (Application, SessionState) {
    build_with_blocks(entities, Vec::new(), mode)
}
/// The same drawing plus block-definition table rows (`(id, member ids)`), so a
/// test can put rows in `SpaceId::Block(_)` and still build a valid database.
pub(crate) fn build_with_blocks(
    entities: Vec<DbEntity>,
    blocks: Vec<(u128, Vec<u128>)>,
    mode: AppMode,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(5), "HATCH")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    // Two layouts: `Sheet1` carries the paper-space fixtures and `Sheet2` is the
    // deliberately hatch-free layout (a no-op scope, never an error).
    for (id, name) in [(LayoutId(1), "Sheet1"), (LayoutId(2), "Sheet2")] {
        builder
            .insert_layout(Layout {
                id,
                name: name.into(),
                viewports: Vec::new(),
            })
            .unwrap();
    }
    for (id, members) in blocks {
        builder
            .insert_block(BlockDefinition {
                id: BlockId(id),
                entities: members.into_iter().map(EntityId).collect(),
                dynamic_visibility: None,
            })
            .unwrap();
    }
    for row in entities {
        builder.insert_entity(row).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([11u8; 32]),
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
    (app, SessionState::new(DocumentId(1), mode))
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn drawing_entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity must exist")
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count()
}
pub(crate) fn polyline(
    app: &Application,
    id: u128,
) -> (Vec<Point3>, Vec<f64>, bool, LayerId, SpaceId) {
    let row = drawing_entity(app, id);
    match row.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => (points, bulges, closed, row.layer, row.space),
        other => panic!("entity {id} is not a polyline: {other:?}"),
    }
}
pub(crate) fn hatch_fixture() -> DbEntity {
    entity(
        1,
        LayerId(5),
        SpaceId::Model,
        hatch_geometry(
            vec![
                straight_ring(&[[0.0, 0.0], [10.0, 0.0], [10.0, 6.0], [0.0, 6.0]]),
                circle_ring(),
            ],
            2.5,
        ),
        20,
    )
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
}

// ---------------------------------------------------------------------------
// HATCHGENERATEBOUNDARY
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hatch_generate_boundary_accepts_a_paper_layout_hatch() {
    let paper_hatch = entity(
        1,
        LayerId(5),
        SpaceId::Paper(LayoutId(1)),
        hatch_geometry(
            vec![straight_ring(&[
                [0.0, 0.0],
                [4.0, 0.0],
                [4.0, 2.0],
                [0.0, 2.0],
            ])],
            0.0,
        ),
        7,
    );
    let model_line = entity(
        2,
        LayerId(0),
        SpaceId::Model,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        3,
    );
    let (mut app, mut session) = build(vec![paper_hatch, model_line], AppMode::Work);
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect("a paper-layout hatch is a valid target");
    assert_eq!(outcome.objects.len(), 1);
    let created = drawing_entity(&app, outcome.objects[0].0);
    assert_eq!(created.space, SpaceId::Paper(LayoutId(1)), "same layout");
    assert_eq!(created.layer, LayerId(5), "same layer");
    assert_eq!(
        created.draw_order, 8,
        "the next order in the paper sequence, not the model sequence"
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn hatch_generate_boundary_keeps_a_block_definition_hatch_refused() {
    let mut entities = vec![entity(
        1,
        LayerId(5),
        SpaceId::Block(BlockId(9)),
        hatch_geometry(
            vec![straight_ring(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
            0.0,
        ),
        0,
    )];
    entities.push(entity(
        2,
        LayerId(0),
        SpaceId::Model,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        0,
    ));
    let (mut app, mut session) = build_with_blocks(entities, vec![(9, vec![1])], AppMode::Work);
    select(&mut session, &[1]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect_err("a block-definition hatch has no layout write path");
    assert!(error
        .to_string()
        .contains("hatchgenerateboundary.not_addressable"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn hatch_generate_boundary_writes_one_closed_polyline_per_loop_on_the_hatch_layer() {
    let mut entities = vec![hatch_fixture()];
    entities.push(entity(
        2,
        LayerId(0),
        SpaceId::Model,
        SemanticGeometry::Line {
            start: p3(-1.0, -1.0, 0.0),
            end: p3(-1.0, 1.0, 0.0),
        },
        0,
    ));
    let (mut app, mut session) = build(entities, AppMode::Work);
    select(&mut session, &[1]);
    let before_revision = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect("HATCHGENERATEBOUNDARY must succeed");
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "hatchgenerateboundary.applied")
        .expect("the success diagnostic names the loop count");
    assert!(diagnostic.message.contains('2'), "{}", diagnostic.message);
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    // Source hatch retained; exactly two new polylines beside the existing line.
    assert!(matches!(
        drawing_entity(&app, 1).geometry,
        SemanticGeometry::Hatch(_)
    ));
    assert_eq!(entity_count(&app), 4);
    let created: Vec<u128> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|row| row.id.0 != 1 && row.id.0 != 2)
        .map(|row| row.id.0)
        .collect();
    assert_eq!(created.len(), 2);

    let mut saw_rectangle = false;
    let mut saw_circle = false;
    for id in created {
        let (points, bulges, closed, layer, space) = polyline(&app, id);
        assert!(closed, "a hatch boundary is a closed polyline");
        assert_eq!(layer, LayerId(5), "it keeps the hatch's layer");
        assert_eq!(space, SpaceId::Model, "it keeps the hatch's space");
        assert_eq!(points.len(), 4);
        assert_eq!(bulges.len(), 4);
        assert!(points.iter().all(|point| point.z == 2.5));
        if points[0] == p3(0.0, 0.0, 2.5) {
            saw_rectangle = true;
            assert_eq!(bulges, vec![0.0; 4], "straight edges stay straight");
        } else {
            saw_circle = true;
            let bulge = std::f64::consts::FRAC_PI_8.tan();
            assert!(bulges.iter().all(|value| (*value - bulge).abs() < 1e-12));
            assert_eq!(points[0], p3(6.0, 3.0, 2.5));
        }
    }
    assert!(saw_rectangle && saw_circle, "one polyline per loop");

    // The whole command is one undo step, and the source hatch survives it.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the boundary creation");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), 2);
    assert!(matches!(
        drawing_entity(&app, 1).geometry,
        SemanticGeometry::Hatch(_)
    ));
}
#[test]
pub(crate) fn hatch_generate_boundary_drops_a_repeated_last_point_and_its_closing_bulge() {
    let repeated = HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0], [0.0, 0.0]],
        vec![0.1, 0.2, 0.3, 0.4, 0.5],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    );
    let (hatch, _) = HatchGeometry::from_import(
        vec![repeated],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    );
    let (mut app, mut session) = build(
        vec![entity(
            1,
            LayerId(5),
            SpaceId::Model,
            SemanticGeometry::Hatch(Box::new(hatch)),
            0,
        )],
        AppMode::Work,
    );
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect("a stored duplicated closure is normalised, not refused");

    let (points, bulges, closed, _, _) = polyline(&app, 2);
    assert!(closed);
    assert_eq!(points.len(), 4, "the repeated last vertex is dropped");
    assert_eq!(bulges, vec![0.1, 0.2, 0.3, 0.4]);
    assert_eq!(points[0], p3(0.0, 0.0, 0.0));
}
