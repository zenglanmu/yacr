#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const DIM_A: u128 = 801;
pub(crate) const DIM_B: u128 = 802;
pub(crate) const LINE_A: u128 = 803;
pub(crate) const LINE_B: u128 = 804;
pub(crate) const CIRCLE: u128 = 805;
pub(crate) const ARC: u128 = 806;
pub(crate) const POINT: u128 = 807;
pub(crate) const DIMROTATED_ID: u128 = 808;
pub(crate) const DIM_RADIAL: u128 = 809;
pub(crate) const DIM_ORDINATE: u128 = 810;
pub(crate) const DIM_ANGULAR: u128 = 811;
pub(crate) const DIM_ANGULAR_PICTURE: u128 = 812;
pub(crate) fn standard_style() -> DimensionStyleValues {
    cad_db::DimStyle::standard_metric(DimStyleId(0)).resolved(
        "Standard".to_string(),
        StyleId(0),
        None,
    )
}
pub(crate) fn synthesized(kind: DimensionKind, points: DimensionPoints) -> SemanticGeometry {
    SemanticGeometry::Dimension(Box::new(
        DimensionGeometry::synthesized(
            DimensionDefinition {
                kind,
                points,
                text_middle: point(0.0, 0.0),
                text_rotation: 0.0,
                normal: p3(0.0, 0.0, 1.0),
            },
            "Standard".to_string(),
            standard_style(),
            None,
        )
        .expect("the fixture dimension synthesizes"),
    ))
}
pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
/// An angular dimension whose display is an imported **picture** (no arc child),
/// the one kind `DIMTEDIT` justification cannot anchor on.
pub(crate) fn picture_angular() -> SemanticGeometry {
    SemanticGeometry::Dimension(Box::new(
        DimensionGeometry::from_picture(
            DimensionDefinition {
                kind: DimensionKind::Angular3Pt,
                points: DimensionPoints::Angular3Pt {
                    vertex: point(800.0, 0.0),
                    first: point(810.0, 0.0),
                    second: point(800.0, 10.0),
                    arc_point: point(805.0, 5.0),
                },
                text_middle: point(0.0, 0.0),
                text_rotation: 0.0,
                normal: p3(0.0, 0.0, 1.0),
            },
            "Standard".to_string(),
            standard_style(),
            None,
            vec![SemanticGeometry::Line {
                start: point(800.0, 0.0),
                end: point(810.0, 0.0),
            }],
        )
        .expect("the picture dimension measures"),
    ))
}
pub(crate) fn ent(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn dimension_edit_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_dim_style(cad_db::DimStyle::standard_metric(DimStyleId(0)))
        .unwrap();
    // A second TEXTSTYLE row, so `DIMOVERRIDE DIMTXSTY` can be pinned against a
    // real table entry (the text child's style/font follow it).
    b.insert_style(cad_db::Style {
        id: StyleId(4),
        name: "Note".into(),
        resource_keys: vec!["arial.ttf".into()],
    })
    .unwrap();
    b.insert_entity(ent(
        DIM_A,
        synthesized(
            DimensionKind::Linear { rotation: 0.0 },
            DimensionPoints::Linear {
                first: point(0.0, 0.0),
                second: point(10.0, 0.0),
                dimension_line: point(5.0, -5.0),
            },
        ),
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        DIM_B,
        synthesized(
            DimensionKind::Linear { rotation: 0.0 },
            DimensionPoints::Linear {
                first: point(20.0, 0.0),
                second: point(30.0, 0.0),
                dimension_line: point(25.0, -5.0),
            },
        ),
        1,
    ))
    .unwrap();
    b.insert_entity(ent(
        DIMROTATED_ID,
        synthesized(
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first: point(40.0, 0.0),
                second: point(50.0, 10.0),
                dimension_line: point(45.0, 20.0),
            },
        ),
        2,
    ))
    .unwrap();
    b.insert_entity(ent(
        LINE_A,
        SemanticGeometry::Line {
            start: point(0.0, 100.0),
            end: point(10.0, 100.0),
        },
        3,
    ))
    .unwrap();
    b.insert_entity(ent(
        LINE_B,
        SemanticGeometry::Line {
            start: point(0.0, 200.0),
            end: point(0.0, 210.0),
        },
        4,
    ))
    .unwrap();
    b.insert_entity(ent(
        CIRCLE,
        SemanticGeometry::Circle {
            center: point(100.0, 100.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 5.0,
        },
        5,
    ))
    .unwrap();
    b.insert_entity(ent(
        ARC,
        SemanticGeometry::Arc {
            center: point(200.0, 100.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 5.0,
            start: 0.0,
            sweep: 1.0,
        },
        6,
    ))
    .unwrap();
    b.insert_entity(ent(POINT, SemanticGeometry::Point(point(300.0, 100.0)), 7))
        .unwrap();
    b.insert_entity(ent(
        DIM_RADIAL,
        synthesized(
            DimensionKind::Radius,
            DimensionPoints::Radial {
                center: point(500.0, 0.0),
                point_on_arc: point(505.0, 0.0),
                leader_length: 0.0,
            },
        ),
        8,
    ))
    .unwrap();
    b.insert_entity(ent(
        DIM_ORDINATE,
        synthesized(
            DimensionKind::Ordinate { x_ordinate: true },
            DimensionPoints::Ordinate {
                feature: point(600.0, 0.0),
                leader_end: point(600.0, 5.0),
                base: point(0.0, 0.0),
            },
        ),
        9,
    ))
    .unwrap();
    b.insert_entity(ent(
        DIM_ANGULAR,
        synthesized(
            DimensionKind::Angular3Pt,
            DimensionPoints::Angular3Pt {
                vertex: point(700.0, 0.0),
                first: point(710.0, 0.0),
                second: point(700.0, 10.0),
                arc_point: point(705.0, 5.0),
            },
        ),
        10,
    ))
    .unwrap();
    b.insert_entity(ent(DIM_ANGULAR_PICTURE, picture_angular(), 11))
        .unwrap();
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
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn style_payload(command: DimStyleCommand) -> CommandPayload {
    CommandPayload::Dimension(Box::new(DimensionBatchPayload::Style(command)))
}
pub(crate) fn text_edit_payload(command: DimTextEditCommand) -> CommandPayload {
    CommandPayload::Dimension(Box::new(DimensionBatchPayload::TextEdit(command)))
}
pub(crate) fn edit_payload(command: DimEditCommand) -> CommandPayload {
    CommandPayload::Dimension(Box::new(DimensionBatchPayload::Edit(command)))
}
#[test]
pub(crate) fn dimstyle_reports_are_read_only_and_set_is_a_session_write() {
    let (mut app, mut session) = dimension_edit_app();
    let before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimStyle,
        style_payload(DimStyleCommand::List),
    )
    .unwrap();
    assert!(out.changes.is_none());
    assert!(out.objects.is_empty());
    assert!(
        out.diagnostics.iter().any(|d| d.code == "dimstyle.entry"),
        "LIST reports every stored style"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimStyle,
        style_payload(DimStyleCommand::Current),
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimstyle.current");
    assert!(out.diagnostics[0].message.contains("Standard"));
    assert!(out.changes.is_none());

    // `SET` is now a real session write (creation resolves the row); it still
    // changes no revision and records no undo step.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::DimStyle,
        style_payload(DimStyleCommand::Set("Standard".into())),
    )
    .expect("DIMSTYLE SET resolves the stored row");
    assert!(outcome.diagnostics.iter().any(|d| d.code == "dimstyle.set"));
    assert_eq!(session.current_dim_style_name(), "Standard");
    assert_eq!(revision(&app), before);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimStyle,
        style_payload(DimStyleCommand::Set("Missing".into())),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimstyle.unknown"), "{error}");

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimStyle,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimstyle.needs_option"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
