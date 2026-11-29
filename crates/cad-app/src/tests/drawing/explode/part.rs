#![allow(unused_imports, unused_macros)]
use super::*;

/// A `DbEntity` with an explicit layer, space and type key.
pub(crate) fn part(
    id: u128,
    geometry: SemanticGeometry,
    layer: LayerId,
    space: SpaceId,
    type_key: &str,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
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
pub(crate) fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point(x0, y0),
        end: point(x1, y1),
    }
}
pub(crate) fn polyline(points: Vec<Point3>, bulges: Vec<f64>, closed: bool) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width: 0.0,
    }
}
pub(crate) fn insert(block: u128, transform: Transform3) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block: cad_domain::BlockId(block),
        transform,
        attributes: Vec::new(),
    }
}
/// A non-uniform scale transform (a shear-free but anisotropic linear part).
pub(crate) fn non_uniform(scale_x: f64, scale_y: f64) -> Transform3 {
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = scale_x;
    matrix[1][1] = scale_y;
    Transform3 { matrix }
}
pub(crate) fn text_geometry() -> SemanticGeometry {
    SemanticGeometry::Text {
        text: "x".into(),
        position: point(0.0, 0.0),
        style: StyleId(0),
        height: 1.0,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    }
}
pub(crate) fn image_geometry() -> SemanticGeometry {
    SemanticGeometry::Image {
        origin: point(0.0, 0.0),
        u: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        v: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        pixels: [1.0, 1.0],
        file: None,
        clip: None,
        visible: true,
        adjust: ImageAdjust::default(),
    }
}
pub(crate) fn mask_geometry() -> SemanticGeometry {
    SemanticGeometry::Mask {
        boundary: vec![point(0.0, 0.0), point(1.0, 0.0), point(1.0, 1.0)],
        inverted: false,
    }
}
/// Wrap a finished builder into a Work-mode app/session pair.
pub(crate) fn app_from(drawing: cad_db::DrawingDatabase) -> (Application, SessionState) {
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([21u8; 32]),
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
/// A drawing with layer 0 (and optionally layer 7) plus the given model entities.
pub(crate) fn app_with_layers(
    extra_layer: bool,
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    if extra_layer {
        b.insert_layer(Layer {
            id: LayerId(7),
            name: "MEMBERS".into(),
            visible: true,
        })
        .unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    app_from(b.finish().unwrap())
}
/// An app with one model-space entity of the given geometry/type key.
pub(crate) fn single_app(
    geometry: SemanticGeometry,
    type_key: &str,
) -> (Application, SessionState) {
    app_with_layers(
        false,
        vec![part(1, geometry, LayerId(0), SpaceId::Model, type_key, 0)],
    )
}
/// An app with one model-space polyline (entity 1).
pub(crate) fn polyline_app(
    points: Vec<Point3>,
    bulges: Vec<f64>,
    closed: bool,
) -> (Application, SessionState) {
    single_app(polyline(points, bulges, closed), "AcDbPolyline")
}
pub(crate) fn select_one(app: &mut Application, session: &mut SessionState, entity: u128) {
    execute(
        app,
        session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(entity)]),
    )
    .unwrap();
}
pub(crate) fn explode(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::ExplodeEntities,
        CommandPayload::None,
    )
}
pub(crate) fn model_geometry(app: &Application) -> Vec<(EntityId, SemanticGeometry)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .map(|entity| (entity.id, entity.geometry.clone()))
        .collect()
}
pub(crate) fn model_lines(app: &Application) -> Vec<(Point3, Point3)> {
    model_geometry(app)
        .into_iter()
        .filter_map(|(_, geometry)| match geometry {
            SemanticGeometry::Line { start, end } => Some((start, end)),
            _ => None,
        })
        .collect()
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
pub(crate) fn near(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}
#[test]
pub(crate) fn explode_compound_keeps_every_child_including_hatch_fill() {
    // A hatch imports as a Compound of boundary loops PLUS the fill mesh and
    // pattern polylines; decomposing to loops only would be a silent loss, so
    // every child is produced.
    let boundary = polyline(
        vec![
            point(0.0, 0.0),
            point(4.0, 0.0),
            point(4.0, 4.0),
            point(0.0, 4.0),
        ],
        vec![0.0; 4],
        true,
    );
    let fill = SemanticGeometry::Mesh(Mesh {
        vertices: vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 4.0)],
        triangles: vec![[0, 1, 2]],
        normals: vec![p3(0.0, 0.0, 1.0); 3],
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    });
    let pattern = polyline(vec![point(0.0, 1.0), point(4.0, 1.0)], vec![0.0; 2], false);
    let compound = SemanticGeometry::Compound(vec![boundary, fill, pattern]);
    let (mut app, mut session) = single_app(compound, "AcDbHatch");

    select_one(&mut app, &mut session, 1);
    let outcome = explode(&mut app, &mut session).unwrap();
    assert_eq!(
        outcome.objects.len(),
        3,
        "all three children are produced, including the fill mesh"
    );
    let produced = model_geometry(&app);
    assert_eq!(produced.len(), 3, "no child is silently dropped");
    assert_eq!(
        produced
            .iter()
            .filter(|(_, geometry)| matches!(geometry, SemanticGeometry::Mesh(_)))
            .count(),
        1,
        "the hatch fill mesh is produced"
    );
    assert_eq!(
        produced
            .iter()
            .filter(|(_, geometry)| matches!(geometry, SemanticGeometry::Polyline { .. }))
            .count(),
        2,
        "the boundary loop and the pattern polyline are both produced"
    );
}
#[test]
pub(crate) fn explode_closed_polyline_with_bulge_yields_segments_and_arcs() {
    // An open two-vertex polyline with bulge 1: one ARC (a unit-radius
    // semicircle over the 2-unit chord). The recovered arc must span the chord.
    let (mut app, mut session) =
        polyline_app(vec![point(0.0, 0.0), point(2.0, 0.0)], vec![1.0], false);
    select_one(&mut app, &mut session, 1);
    explode(&mut app, &mut session).unwrap();

    let produced = model_geometry(&app);
    assert_eq!(produced.len(), 1, "a bulge segment becomes one ARC");
    match &produced[0].1 {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            normal,
        } => {
            assert!((radius - 1.0).abs() < 1e-9, "radius = {radius}");
            assert!(near(*center, p3(1.0, 0.0, 0.0)), "centre = {center:?}");
            assert!(
                (sweep.abs() - std::f64::consts::PI).abs() < 1e-9,
                "sweep = {sweep}"
            );
            assert!((normal.z - 1.0).abs() < 1e-9, "plane normal = {normal:?}");
            let at = |angle: f64| Point3 {
                x: center.x + radius * angle.cos(),
                y: center.y + radius * angle.sin(),
                z: center.z,
            };
            assert!(
                near(at(*start), p3(0.0, 0.0, 0.0)) && near(at(start + sweep), p3(2.0, 0.0, 0.0)),
                "the arc must span the chord"
            );
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn explode_straight_closed_polyline_yields_only_lines_including_the_closing_segment() {
    let (mut app, mut session) = polyline_app(
        vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 3.0)],
        vec![0.0, 0.0, 0.0],
        true,
    );
    select_one(&mut app, &mut session, 1);
    explode(&mut app, &mut session).unwrap();

    let lines = model_lines(&app);
    assert_eq!(lines.len(), 3, "a closed triangle has three segments");
    let has = |a: Point3, b: Point3| {
        lines
            .iter()
            .any(|(s, e)| (near(*s, a) && near(*e, b)) || (near(*s, b) && near(*e, a)))
    };
    assert!(has(point(0.0, 0.0), point(4.0, 0.0)));
    assert!(has(point(4.0, 0.0), point(4.0, 3.0)));
    assert!(
        has(point(4.0, 3.0), point(0.0, 0.0)),
        "the closing segment is produced"
    );
}
#[test]
pub(crate) fn explode_is_one_transaction_one_undo_step_and_undo_restores_the_source_exactly() {
    let (mut app, mut session) = polyline_app(
        vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 3.0)],
        vec![0.0, 0.0, 0.0],
        true,
    );
    let before = revision(&app);
    select_one(&mut app, &mut session, 1);
    explode(&mut app, &mut session).unwrap();
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step for the whole explode");
    assert_eq!(
        entity_count(&app),
        3,
        "source deleted, three segments inserted"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(entity_count(&app), 1, "undo removes every child");
    assert_eq!(undo_depth(&app), 0);
    let restored = model_geometry(&app);
    assert!(
        matches!(
            &restored[0].1,
            SemanticGeometry::Polyline { closed: true, .. }
        ),
        "the source polyline is restored exactly: {:?}",
        restored[0].1
    );
}
