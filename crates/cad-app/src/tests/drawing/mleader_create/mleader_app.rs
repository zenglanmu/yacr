#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing with layer 0, an optional second layer `WALLS` (id 3), the given
/// text styles, and optionally a replacement `Standard` MLEADERSTYLE row.
pub(crate) fn mleader_app(
    styles: Vec<cad_db::Style>,
    standard: Option<MLeaderStyle>,
) -> (Application, SessionState) {
    mleader_app_rows(styles, standard, Vec::new())
}
/// [`mleader_app`] plus additional MLEADERSTYLE rows (the style-selector tests).
pub(crate) fn mleader_app_rows(
    styles: Vec<cad_db::Style>,
    standard: Option<MLeaderStyle>,
    extra_rows: Vec<MLeaderStyle>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    for style in styles {
        b.insert_style(style).unwrap();
    }
    if let Some(style) = standard {
        b.insert_mleader_style(style).unwrap();
    }
    for row in extra_rows {
        b.insert_mleader_style(row).unwrap();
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
pub(crate) fn style(id: u128, name: &str, font: Option<&str>) -> cad_db::Style {
    cad_db::Style {
        id: StyleId(id),
        name: name.into(),
        resource_keys: font.map(|font| vec![font.to_string()]).unwrap_or_default(),
    }
}
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn approx_point(a: Point3, b: Point3) -> bool {
    approx(a.x, b.x) && approx(a.y, b.y) && approx(a.z, b.z)
}
/// The one stored multileader, or a panic naming what was found instead.
pub(crate) fn the_leader(app: &Application) -> (EntityId, MultiLeaderGeometry) {
    let document = &app.workspace.documents[&DocumentId(1)];
    let entities = document.drawing.model_space();
    let entity = entities
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::MultiLeader(_)))
        .expect("the multileader entity");
    match &entity.geometry {
        SemanticGeometry::MultiLeader(leader) => (entity.id, leader.as_ref().clone()),
        other => panic!("expected a multileader, got {other:?}"),
    }
}
pub(crate) fn payload(arrow: Point3, landing: Point3, text: &str) -> CommandPayload {
    CommandPayload::MLeader {
        arrow,
        landing,
        bends: None,
        text: text.to_string(),
        style_name: None,
        dogleg_length: None,
        dogleg_angle: None,
        attachment: None,
        text_angle: None,
        path_type: None,
        content: None,
    }
}
#[test]
pub(crate) fn create_mleader_inserts_one_acdbmultileader_in_one_transaction_and_one_undo_step() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(3)),
    )
    .unwrap();
    let before = revision(&app);
    let arrow = p3(0.0, 0.0, 0.0);
    let landing = p3(10.0, 2.0, 0.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(arrow, landing, "Note"),
    )
    .unwrap();

    assert_eq!(outcome.objects.len(), 1, "one MULTILEADER for one capture");
    let changes = outcome.changes.expect("change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1, "exactly one revision bump");
    assert_eq!(changes.changes.len(), 1, "one transaction");

    let (entity_id, leader) = the_leader(&app);
    assert_eq!(EntityId(outcome.objects[0].0), entity_id);

    // ─── Definition ───
    assert_eq!(*leader.content(), MLeaderContent::Text);
    assert_eq!(leader.style_name(), "Standard");
    assert_eq!(
        leader.override_mask(),
        0,
        "a created leader overrides nothing"
    );
    assert_eq!(leader.roots().len(), 1, "one root");
    assert_eq!(leader.lines().len(), 1, "one line");
    let root = &leader.roots()[0];
    assert_eq!(root.leader_index, 0);
    assert!(approx_point(root.landing_point, landing));
    assert!(approx_point(
        root.dogleg_vector,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0
        }
    ));
    let line = &leader.lines()[0];
    assert_eq!(line.root_index, 0);
    assert_eq!(line.index, 0);
    assert_eq!(line.path_type, MLeaderPathType::StraightLineSegments);
    assert_eq!(line.override_flags, 0, "no per-line overrides");
    assert_eq!(
        line.points.len(),
        2,
        "exactly two vertices: the arrow and the derived dogleg start"
    );
    assert!(approx_point(line.points[0], arrow));
    // The dogleg start = landing - (style dogleg length · side); the side is +X
    // because the landing point lies to the right of the arrow.
    assert!(approx_point(
        line.points[1],
        p3(landing.x - 0.36, landing.y, landing.z)
    ));

    // ─── Text ───
    let text = leader.text();
    assert_eq!(text.string, "Note");
    assert!(
        approx_point(text.location, landing),
        "text at the landing point"
    );
    assert!(approx(text.height, 0.18), "style text height");
    assert_eq!(text.rotation, 0.0);
    assert!(approx(text.width, 0.0));
    assert_eq!(text.attachment_point, 2, "centred horizontally");
    assert_eq!(text.left_attachment, 1, "the style's vertical attachment");

    // ─── Derived display: path, arrowhead, dogleg, text ───
    let display = leader.display();
    assert_eq!(display.len(), 4, "{display:?}");
    match &display[0] {
        SemanticGeometry::Polyline { points, closed, .. } => {
            assert_eq!(points.len(), 2);
            assert!(approx_point(points[0], arrow));
            assert!(approx_point(points[1], p3(9.64, 2.0, 0.0)));
            assert!(!closed);
        }
        other => panic!("expected the leader path, got {other:?}"),
    }
    match &display[1] {
        SemanticGeometry::Mesh(mesh) => {
            assert!(approx_point(mesh.vertices[0], arrow), "the arrow tip");
            // The base centre sits one arrowhead size behind the tip.
            let base = Point3 {
                x: (mesh.vertices[1].x + mesh.vertices[2].x) / 2.0,
                y: (mesh.vertices[1].y + mesh.vertices[2].y) / 2.0,
                z: (mesh.vertices[1].z + mesh.vertices[2].z) / 2.0,
            };
            let dx = base.x - arrow.x;
            let dy = base.y - arrow.y;
            assert!(approx(dx.hypot(dy), 0.18), "arrowhead size {dx:?},{dy:?}");
        }
        other => panic!("expected the arrowhead mesh, got {other:?}"),
    }
    match &display[2] {
        SemanticGeometry::Line { start, end } => {
            assert!(approx_point(*start, p3(9.64, 2.0, 0.0)));
            // Starts at the last vertex and stops the landing gap short.
            assert!(approx_point(*end, p3(10.0 - 0.09, 2.0, 0.0)));
        }
        other => panic!("expected the dogleg line, got {other:?}"),
    }
    match &display[3] {
        SemanticGeometry::Text {
            text,
            position,
            height,
            font,
            ..
        } => {
            assert_eq!(text, "Note");
            assert!(approx_point(*position, landing));
            assert!(approx(*height, 0.18));
            assert_eq!(*font, None);
        }
        other => panic!("expected the annotation text, got {other:?}"),
    }

    // ─── Stored identity / placement ───
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(entity_id)
        .unwrap();
    assert_eq!(entity.object.type_key, "AcDbMultiLeader");
    assert_eq!(entity.layer, LayerId(3), "the active layer");
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1, "one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(entity_id)
        .is_none());
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(entity_id)
        .is_some());
}
#[test]
pub(crate) fn the_created_snapshot_is_the_resolved_style_table_row() {
    let (mut app, mut session) = mleader_app(vec![style(3, "Standard", Some("arial.ttf"))], None);
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let resolved = drawing
        .resolve_mleader_style("Standard")
        .expect("the pinned Standard resolves");
    let (_, leader) = the_leader(&app);
    // Every field the entity stores is the table's effective value: one source.
    assert_eq!(leader.style(), &resolved.values);
    assert_eq!(leader.style().text_style, StyleId(3));
    assert_eq!(leader.style().text_font.as_deref(), Some("arial.ttf"));
    assert_eq!(leader.text().left_attachment, resolved.left_attachment);
    assert!(approx(leader.text().height, resolved.values.text_height));
}
#[test]
pub(crate) fn create_mleader_honours_a_custom_standard_row() {
    // A non-default row proves the geometry really comes from the table, not
    // from constants hidden in the command.
    let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    standard.dogleg_length = 2.0;
    standard.landing_gap = 0.1;
    standard.arrowhead_size = 0.5;
    standard.text_height = 0.3;
    standard.left_attachment = 4;
    let (mut app, mut session) = mleader_app(Vec::new(), Some(standard));
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Custom"),
    )
    .unwrap();
    let (_, leader) = the_leader(&app);
    let style = leader.style();
    assert!(approx(style.landing_distance, 2.0));
    assert!(approx(style.landing_gap, 0.1));
    assert!(approx(style.arrowhead_size, 0.5));
    assert!(approx(style.text_height, 0.3));
    assert_eq!(leader.roots()[0].dogleg_length, 2.0);
    // The derived dogleg start is landing - 2.0 on X.
    assert!(approx_point(leader.lines()[0].points[1], p3(8.0, 2.0, 0.0)));
    assert!(approx(leader.text().height, 0.3));
    assert_eq!(leader.text().left_attachment, 4);
    match &leader.display()[2] {
        SemanticGeometry::Line { start, end } => {
            assert!(approx_point(*start, p3(8.0, 2.0, 0.0)));
            // 2.0 dogleg minus the 0.1 landing gap.
            assert!(approx_point(*end, p3(9.9, 2.0, 0.0)));
        }
        other => panic!("expected the dogleg line, got {other:?}"),
    }
    assert!(
        leader.transformed(&Transform3::scale(2.0)).is_err(),
        "the variant still refuses scaling"
    );
}
#[test]
pub(crate) fn create_mleader_refuses_bad_text_points_and_payloads_without_writing() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    let rev = revision(&app);
    let cases: Vec<(&str, CommandPayload)> = vec![
        (
            "tool.text_too_long",
            CommandPayload::MLeader {
                arrow: p3(0.0, 0.0, 0.0),
                landing: p3(10.0, 2.0, 0.0),
                bends: None,
                text: "a".repeat(MAX_TOOL_TEXT_CHARS + 1),
                style_name: None,
                dogleg_length: None,
                dogleg_angle: None,
                attachment: None,
                text_angle: None,
                path_type: None,
                content: None,
            },
        ),
        (
            "mleader.points_not_finite",
            payload(p3(f64::NAN, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
        ),
        (
            "mleader.plane",
            payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 1.0), "Note"),
        ),
        (
            // Closer than the style's 0.36 dogleg length.
            "mleader.landing_too_close",
            payload(p3(0.0, 0.0, 0.0), p3(0.2, 0.0, 0.0), "Note"),
        ),
    ];
    for (expected, payload) in cases {
        let error = match execute(&mut app, &mut session, CommandId::MLeader, payload) {
            Ok(_) => panic!("{expected} must refuse"),
            Err(error) => error,
        };
        let message = match error {
            CadError::InvalidInput(message) => message,
            CadError::Unsupported(message) => message,
            other => panic!("expected a named refusal for {expected}, got {other:?}"),
        };
        assert!(
            message.contains(expected),
            "the refusal must contain {expected:?}: {message}"
        );
        assert_eq!(revision(&app), rev, "{expected}: a refusal must not write");
    }
    // A mismatched payload is refused too (never a silent empty success).
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        CommandPayload::Points(vec![p3(0.0, 0.0, 0.0)]),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mleader.payload")),
        "{error:?}"
    );
    assert!(!app.can_undo(&DocumentId(1)));
}
