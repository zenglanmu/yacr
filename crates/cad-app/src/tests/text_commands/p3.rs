#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn text_entity(
    id: u128,
    text: &str,
    position: Point3,
    rotation: f64,
    order: i64,
    type_key: &str,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(7),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Text {
            text: text.into(),
            position,
            style: StyleId(0),
            height: 2.0,
            rotation,
            font: Some("arial.ttf".into()),
            h_align: TextAlignH::Center,
            v_align: TextAlignV::Middle,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: order,
    }
}
pub(crate) fn line_entity(id: u128, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        draw_order: order,
    }
}
pub(crate) fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    build(entities, AppMode::Work)
}
pub(crate) fn build(entities: Vec<DbEntity>, mode: AppMode) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "NOTES")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(2),
            name: "Paper".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([71u8; 32]),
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
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}
pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn select(session: &mut SessionState, entities: &[u128]) {
    session
        .selection
        .replace(entities.iter().map(|id| ref_of(*id)).collect::<Vec<_>>());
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
pub(crate) fn entity(app: &Application, id: u128) -> Option<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
}
pub(crate) fn text_of(app: &Application, id: u128) -> String {
    match &entity(app, id).expect("entity exists").geometry {
        SemanticGeometry::Text { text, .. } => text.clone(),
        other => panic!("expected Text, got {other:?}"),
    }
}
pub(crate) fn rotation_of(app: &Application, id: u128) -> f64 {
    match &entity(app, id).expect("entity exists").geometry {
        SemanticGeometry::Text { rotation, .. } => *rotation,
        other => panic!("expected Text, got {other:?}"),
    }
}
pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn assert_invalid(error: CadError, code: &str) {
    match error {
        CadError::InvalidInput(message) => assert!(
            message.starts_with(code),
            "expected refusal starting with {code}, got {message}"
        ),
        other => panic!("expected InvalidInput {code}, got {other:?}"),
    }
}
pub(crate) fn assert_unsupported(error: CadError, needle: &str) {
    match error {
        CadError::Unsupported(message) => assert!(
            message.contains(needle),
            "expected Unsupported containing {needle}, got {message}"
        ),
        other => panic!("expected Unsupported containing {needle}, got {other:?}"),
    }
}

// --- TORIENT -----------------------------------------------------------------
#[test]
pub(crate) fn most_readable_folds_every_quadrant_into_the_upright_half_open_range() {
    // 0/45 stay; 135 -> -45; 225 -> 45; 315 -> -45; the exact ±90 boundary is
    // the included end of (-π/2, π/2].
    for (degrees, expected) in [
        (0.0_f64, 0.0),
        (45.0, 45.0),
        (135.0, -45.0),
        (225.0, 45.0),
        (315.0, -45.0),
        (90.0, 90.0),
        (-90.0, 90.0),
        (180.0, 0.0),
    ] {
        let actual = crate::app_drawing::most_readable_rotation(degrees.to_radians()).to_degrees();
        assert!(
            near(actual, expected),
            "{degrees}° should fold to {expected}°, got {actual}°"
        );
    }
    // Non-finite input is returned unchanged rather than fabricated.
    assert!(crate::app_drawing::most_readable_rotation(f64::NAN).is_nan());
}
#[test]
pub(crate) fn torient_most_readable_changes_only_rotation_and_is_one_undo_step() {
    let source = text_entity(
        1,
        "hello",
        p3(3.0, 4.0, 0.0),
        135f64.to_radians(),
        4,
        "AcDbText",
    );
    let before = source.clone();
    let (mut app, mut session) = app_with(vec![source]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::None,
    )
    .expect("most readable TORIENT");
    assert_eq!(
        outcome.objects,
        vec![ObjectId(1)],
        "the same entity is updated"
    );
    assert!(near(rotation_of(&app, 1).to_degrees(), -45.0));
    let after = entity(&app, 1).unwrap();
    let SemanticGeometry::Text {
        text,
        position,
        style,
        height,
        rotation,
        font,
        h_align,
        v_align,
        wrap_width,
        width_factor,
        line_spacing,
        mirrored: false,
    } = &after.geometry
    else {
        panic!("expected Text");
    };
    let SemanticGeometry::Text {
        text: before_text,
        position: before_position,
        style: before_style,
        height: before_height,
        rotation: before_rotation,
        font: before_font,
        h_align: before_h,
        v_align: before_v,
        wrap_width: before_wrap,
        width_factor: before_factor,
        line_spacing: before_spacing,
        mirrored: false,
    } = &before.geometry
    else {
        panic!("expected Text");
    };
    assert_eq!(
        line_spacing, before_spacing,
        "the line spacing is untouched"
    );
    assert_eq!(text, before_text, "content is untouched");
    assert_eq!(position, before_position, "location is untouched");
    assert_eq!(style, before_style);
    assert_eq!(height, before_height, "height is untouched");
    assert!(!near(*rotation, *before_rotation));
    assert_eq!(font, before_font);
    assert_eq!(h_align, before_h);
    assert_eq!(v_align, before_v);
    assert_eq!(wrap_width, before_wrap);
    assert_eq!(width_factor, before_factor, "the width factor is untouched");
    assert_eq!(after.layer, LayerId(7), "layer is preserved");
    assert_eq!(after.draw_order, 4, "draw order is preserved");
    assert_eq!(after.object.type_key, "AcDbText");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(near(rotation_of(&app, 1).to_degrees(), 135.0));
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn torient_absolute_angle_sets_that_rotation_without_moving_the_text() {
    let source = text_entity(1, "abc", p3(1.0, 2.0, 0.0), 0.5, 0, "AcDbMText");
    let (mut app, mut session) = app_with(vec![source]);
    select(&mut session, &[1]);

    execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::Torient {
            angle_degrees: Some(30.0),
        },
    )
    .expect("absolute TORIENT");
    assert!(near(rotation_of(&app, 1).to_degrees(), 30.0));
    assert_eq!(text_of(&app, 1), "abc");
    assert_eq!(entity(&app, 1).unwrap().object.type_key, "AcDbMText");
    // Moving from 0.5 rad to 30° is a real change -> one undo step.
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn torient_reverse_adds_180_degrees_and_undo_restores_the_original() {
    let source = text_entity(
        1,
        "dir",
        p3(1.0, 2.0, 0.0),
        30f64.to_radians(),
        0,
        "AcDbMText",
    );
    let (mut app, mut session) = app_with(vec![source]);
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::TorientReverse,
    )
    .expect("reverse TORIENT");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert!(near(rotation_of(&app, 1).to_degrees(), 210.0));
    assert_eq!(text_of(&app, 1), "dir", "content is untouched");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(near(rotation_of(&app, 1).to_degrees(), 30.0));
}
#[test]
pub(crate) fn torient_skip_report_names_the_entity_kind_and_is_stable() {
    let (mut app, mut session) = app_with(vec![line_entity(2, 0)]);
    select(&mut session, &[2]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::TorientReverse,
    )
    .expect("a non-text selection is reported, not fatal");
    let skipped: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "torient.not_reset")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(skipped.len(), 1);
    assert!(skipped[0].contains("entity 2 (LINE)"), "{}", skipped[0]);
    assert!(
        skipped[0].contains("TORIENT resets Text/MText rotations only"),
        "{}",
        skipped[0]
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "torient.unchanged"));
    assert_eq!(undo_depth(&app), 0);
}
