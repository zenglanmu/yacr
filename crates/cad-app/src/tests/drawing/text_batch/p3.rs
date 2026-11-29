#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn text_entity(
    id: u128,
    text: &str,
    position: Point3,
    height: f64,
    h_align: TextAlignH,
    v_align: TextAlignV,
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
            height,
            rotation: 0.0,
            font: Some("arial.ttf".into()),
            h_align,
            v_align,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: order,
    }
}
pub(crate) fn simple_text(id: u128, text: &str, position: Point3, order: i64) -> DbEntity {
    text_entity(
        id,
        text,
        position,
        2.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        order,
        "AcDbText",
    )
}
pub(crate) fn line_entity(id: u128) -> DbEntity {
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
        draw_order: id as i64,
    }
}
pub(crate) fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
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
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        document_with(drawing, DocumentIdentity::Sha256([93u8; 32])),
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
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
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}
pub(crate) fn find_by_type(app: &Application, type_key: &str) -> Option<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find(|entity| entity.object.type_key == type_key)
        .cloned()
}
pub(crate) fn text_of(app: &Application, id: u128) -> String {
    match &entity(app, id).expect("entity exists").geometry {
        SemanticGeometry::Text { text, .. } => text.clone(),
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

// --- The shared estimate -----------------------------------------------------
#[test]
pub(crate) fn the_estimate_follows_the_stored_alignment_and_refuses_a_degenerate_height() {
    use crate::app_drawing::text_batch::estimate_text_bounds;

    let left = text_entity(
        1,
        "abcd",
        p3(10.0, 20.0, 0.0),
        2.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        0,
        "AcDbText",
    );
    let bounds = estimate_text_bounds(&left, "test").expect("finite");
    assert!(
        near(bounds.min_x, 10.0) && near(bounds.max_x, 18.0),
        "width = height × chars"
    );
    assert!(
        near(bounds.min_y, 20.0) && near(bounds.max_y, 22.0),
        "height = glyph height"
    );

    let centred = text_entity(
        2,
        "abcd",
        p3(10.0, 20.0, 0.0),
        2.0,
        TextAlignH::Center,
        TextAlignV::Top,
        0,
        "AcDbText",
    );
    let bounds = estimate_text_bounds(&centred, "test").expect("finite");
    assert!(
        near(bounds.min_x, 6.0) && near(bounds.max_x, 14.0),
        "centre anchor"
    );
    assert!(
        near(bounds.min_y, 18.0) && near(bounds.max_y, 20.0),
        "top anchor"
    );

    let degenerate = text_entity(
        3,
        "x",
        p3(0.0, 0.0, 0.0),
        0.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        0,
        "AcDbText",
    );
    let error = estimate_text_bounds(&degenerate, "tc").expect_err("zero height is refused");
    assert_invalid(error, "tc.degenerate");
}

// --- JUSTIFYTEXT -------------------------------------------------------------
#[test]
pub(crate) fn justifytext_changes_only_alignment_and_undo_restores_it() {
    let source = text_entity(
        1,
        "hello",
        p3(3.0, 4.0, 0.0),
        2.0,
        TextAlignH::Center,
        TextAlignV::Middle,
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
        CommandId::JustifyText,
        CommandPayload::JustifyText(JustifyTextCommand {
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
        }),
    )
    .expect("JUSTIFYTEXT");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);

    let after = entity(&app, 1).unwrap();
    let SemanticGeometry::Text {
        text,
        position,
        height,
        rotation,
        h_align,
        v_align,
        ..
    } = &after.geometry
    else {
        panic!("expected Text");
    };
    assert_eq!(*h_align, TextAlignH::Left);
    assert_eq!(*v_align, TextAlignV::Baseline);
    // Position and every other field are untouched.
    let SemanticGeometry::Text {
        text: before_text,
        position: before_position,
        height: before_height,
        rotation: before_rotation,
        ..
    } = &before.geometry
    else {
        panic!("expected Text");
    };
    assert_eq!(text, before_text);
    assert_eq!(
        position, before_position,
        "JUSTIFYTEXT never moves the position"
    );
    assert_eq!(height, before_height);
    assert_eq!(rotation, before_rotation);
    assert_eq!(after.layer, LayerId(7));
    assert_eq!(after.draw_order, 4);
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let SemanticGeometry::Text {
        h_align, v_align, ..
    } = &entity(&app, 1).unwrap().geometry
    else {
        panic!("expected Text");
    };
    assert_eq!(*h_align, TextAlignH::Center, "undo restores the alignment");
    assert_eq!(*v_align, TextAlignV::Middle);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn justifytext_skips_non_text_targets_and_an_empty_selection_is_refused() {
    let (mut app, mut session) = app_with(vec![
        simple_text(1, "a", p3(0.0, 0.0, 0.0), 0),
        line_entity(2),
    ]);
    select(&mut session, &[1, 2]);
    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::JustifyText,
        CommandPayload::JustifyText(JustifyTextCommand {
            h_align: TextAlignH::Right,
            v_align: TextAlignV::Top,
        }),
    )
    .expect("a mixed selection is a per-entity skip");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "justifytext.not_text"),
        "the LINE is reported, not silently rewritten"
    );
    assert_eq!(
        revision(&app).0,
        before_revision.0 + 1,
        "the text still changed"
    );

    select(&mut session, &[]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::JustifyText,
        CommandPayload::JustifyText(JustifyTextCommand {
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Bottom,
        }),
    )
    .expect_err("an empty selection is refused");
    assert_invalid(error, "justifytext.needs_selection");
    assert_eq!(revision(&app), before_revision);
}

// --- TSCALE ------------------------------------------------------------------
