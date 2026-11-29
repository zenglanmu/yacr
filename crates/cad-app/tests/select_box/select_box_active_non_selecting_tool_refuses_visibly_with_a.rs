#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn active_non_selecting_tool_refuses_visibly_with_a_zero_count() {
    let (mut app, mut session) = fixture(AppMode::Work);
    session.selection = SelectionSet::from_refs([reference(OUTSIDE)]);
    session.begin_draw(cad_app::DrawToolKind::Line).unwrap();
    let before = session.selection.clone();
    let outcome = app
        .execute(
            &mut session,
            box_command(
                logical_rect((0.0, 0.0), (10.0, 10.0)),
                false,
                SelectionMode::Replace,
            ),
        )
        .unwrap();
    assert_eq!(session.selection, before);
    assert!(matches!(session.tool, ToolState::Drawing(_)));
    // The refusal must be visible, not a silent empty success: the same stable
    // diagnostic with `count=0` (ADR 0014 B.8).
    assert_eq!(count(&outcome), 0);
    assert_eq!(precision(&outcome), "none");
    assert!(outcome.changes.is_none());
    assert!(outcome.objects.is_empty());
}
/// A one-entity document whose only geometry is `geometry`, on a visible layer,
/// under the default plan camera. Keeps the reported `precision` unambiguous
/// (a single class, never `mixed`).
pub(crate) fn single_geometry_fixture(geometry: SemanticGeometry) -> (Application, SessionState) {
    const ONLY: EntityId = EntityId(7);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(entity(ONLY, LayerId(0), geometry))
        .unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(builder.finish().unwrap()),
            identity: DocumentIdentity::Temporary(3),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: cad_app::PersistenceState::untitled(),
        },
    );
    app.workspace
        .viewports
        .insert(VIEWPORT, Viewport::new(VIEWPORT, DOC, [800.0, 600.0]));
    (app, SessionState::new(DOC, AppMode::Work))
}
/// Run one CROSSING box over `geometry` and return the reported precision.
pub(crate) fn crossing_precision(geometry: SemanticGeometry) -> String {
    let (mut app, mut session) = single_geometry_fixture(geometry);
    let outcome = app
        .execute(
            &mut session,
            box_command(
                logical_rect((0.0, 0.0), (10.0, 10.0)),
                true,
                SelectionMode::Replace,
            ),
        )
        .unwrap();
    assert_eq!(count(&outcome), 1, "the geometry intersects the rectangle");
    precision(&outcome)
}
#[test]
pub(crate) fn crossing_a_straight_segment_is_reported_exact() {
    // A straight segment has an exact rectangle clip: never approximate.
    assert_eq!(
        crossing_precision(line((5.0, 5.0), (15.0, 5.0))),
        "exact",
        "a straight segment crossing must be reported exact"
    );
}
#[test]
pub(crate) fn crossing_a_circle_or_arc_is_reported_approximate() {
    let circle = SemanticGeometry::Circle {
        center: point(5.0, 5.0),
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        radius: 2.0,
    };
    assert_eq!(
        crossing_precision(circle),
        "approximate",
        "a chord-tessellated circle crossing must be reported approximate"
    );

    let arc = SemanticGeometry::Arc {
        center: point(5.0, 5.0),
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        radius: 2.0,
        start: 0.0,
        sweep: std::f64::consts::PI,
    };
    assert_eq!(
        crossing_precision(arc),
        "approximate",
        "a chord-tessellated arc crossing must be reported approximate"
    );
}
#[test]
pub(crate) fn crossing_a_bulge_polyline_or_spline_falls_back_to_aabb() {
    // A bulge segment is a circular arc, not its chord, and no public
    // segment-wise bulge tessellator is reachable here: the conservative AABB is
    // used and must be reported as such, never as exact/approximate.
    let bulged = SemanticGeometry::Polyline {
        points: vec![point(5.0, 0.0), point(5.0, 10.0)],
        bulges: vec![1.0],
        closed: false,
        width: 0.0,
    };
    assert_eq!(
        crossing_precision(bulged),
        "aabb",
        "a bulge polyline crossing must be reported aabb"
    );

    // Splines likewise have no rectangle tessellator reachable here.
    let spline = SemanticGeometry::Spline {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        control_points: vec![point(2.0, 2.0), point(5.0, 8.0), point(8.0, 2.0)],
        weights: vec![1.0, 1.0, 1.0],
        closed: false,
    };
    assert_eq!(
        crossing_precision(spline),
        "aabb",
        "a spline crossing must be reported aabb"
    );
}
pub(crate) fn hatch_geometry() -> SemanticGeometry {
    let hatch = HatchGeometry::new(
        vec![HatchLoop::new(
            vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
            vec![0.0; 4],
            HatchLoopFlags::default(),
        )],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
    .expect("valid hatch");
    SemanticGeometry::Hatch(Box::new(hatch))
}
/// An app/session with one model-space entity (id 1) holding `geometry`.
pub(crate) fn single_entity_app(geometry: SemanticGeometry) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order: 0,
        })
        .unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(builder.finish().unwrap()),
            identity: DocumentIdentity::Temporary(1),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: cad_app::PersistenceState::untitled(),
        },
    );
    app.workspace
        .viewports
        .insert(VIEWPORT, Viewport::new(VIEWPORT, DOC, [800.0, 600.0]));
    (app, SessionState::new(DOC, AppMode::Work))
}
#[test]
pub(crate) fn hatch_box_select_matches_an_equivalent_compound() {
    // ADR 0018 E: a first-class hatch classifies exactly like the compound of
    // its display children (the previous wildcard degraded it to the item AABB).
    let hatch = hatch_geometry();
    let SemanticGeometry::Hatch(geometry) = &hatch else {
        unreachable!("helper returns a hatch");
    };
    let compound = SemanticGeometry::Compound(geometry.display().to_vec());
    let mut results = Vec::new();
    for geometry in [hatch, compound] {
        let (mut app, mut session) = single_entity_app(geometry);
        for crossing in [false, true] {
            let outcome = app
                .execute(
                    &mut session,
                    box_command(
                        logical_rect((-1.0, -1.0), (5.0, 5.0)),
                        crossing,
                        SelectionMode::Replace,
                    ),
                )
                .unwrap();
            results.push((
                count(&outcome),
                precision(&outcome),
                session.selection.clone(),
            ));
        }
    }
    assert_eq!(results[0], results[2], "window: hatch vs compound differ");
    assert_eq!(results[1], results[3], "crossing: hatch vs compound differ");
    assert_eq!(results[0].0, 1, "the hatch window-selects");
    assert_eq!(
        results[0].2,
        SelectionSet::from_refs([reference(EntityId(1))])
    );
}
/// Layers `0`(0)/WALLS(2, visible); block 7 holds a line inside the box on
/// layer `0`; model INSERT 20 places that block from WALLS.
pub(crate) fn layer_zero_member_fixture(mode: AppMode) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(2), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_block(BlockDefinition {
            id: BlockId(7),
            entities: vec![EntityId(10)],
            dynamic_visibility: None,
        })
        .unwrap();
    let mut member = entity(EntityId(10), LayerId(0), line((1.0, 1.0), (2.0, 2.0)));
    member.space = SpaceId::Block(BlockId(7));
    builder.insert_entity(member).unwrap();
    builder
        .insert_entity(entity(
            EntityId(20),
            LayerId(2),
            SemanticGeometry::Insert {
                block: BlockId(7),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(builder.finish().unwrap()),
            identity: DocumentIdentity::Temporary(1),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: cad_app::PersistenceState::untitled(),
        },
    );
    app.workspace
        .viewports
        .insert(VIEWPORT, Viewport::new(VIEWPORT, DOC, [800.0, 600.0]));
    (app, SessionState::new(DOC, mode))
}
#[test]
pub(crate) fn box_selection_follows_the_insert_layer_of_a_layer_zero_block_member() {
    let (mut app, mut session) = layer_zero_member_fixture(AppMode::Viewer);
    // Layer `0` is off, but the member is drawn on WALLS through its INSERT, so
    // the shared effective-layer walk keeps it selectable.
    session.layer_overrides.set(LayerId(0), false);
    let outcome = app
        .execute(
            &mut session,
            box_command(
                logical_rect((0.0, 0.0), (10.0, 10.0)),
                false,
                SelectionMode::Replace,
            ),
        )
        .unwrap();
    assert_eq!(count(&outcome), 1);
    assert_eq!(
        session.selection,
        SelectionSet::from_refs([SelectionRef {
            document: DOC,
            entity: EntityId(10),
            instance: InstancePath(vec![EntityId(20)]),
            sub_element: None,
        }])
    );

    // Hiding the INSERT's layer removes it, through the same walk.
    session.layer_overrides.set(LayerId(2), false);
    let outcome = app
        .execute(
            &mut session,
            box_command(
                logical_rect((0.0, 0.0), (10.0, 10.0)),
                false,
                SelectionMode::Replace,
            ),
        )
        .unwrap();
    assert_eq!(count(&outcome), 0);
    assert!(session.selection.is_empty());
}
