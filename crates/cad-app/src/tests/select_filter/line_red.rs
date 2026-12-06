#![allow(unused_imports, unused_macros)]
use super::*;

/// The fixture ids, in insertion order.
pub(crate) const LINE_RED: EntityId = EntityId(10);
pub(crate) const LINE_PLAIN: EntityId = EntityId(11);
pub(crate) const CIRCLE: EntityId = EntityId(12);
pub(crate) const TEXT: EntityId = EntityId(13);
pub(crate) const MTEXT: EntityId = EntityId(14);
pub(crate) const LEADER: EntityId = EntityId(15);
pub(crate) fn entity(
    id: EntityId,
    type_key: &str,
    layer: LayerId,
    geometry: SemanticGeometry,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    }
}
pub(crate) fn line(start: (f64, f64), end: (f64, f64)) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point(start.0, start.1),
        end: point(end.0, end.1),
    }
}
pub(crate) fn text(value: &str, x: f64) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: value.into(),
        position: point(x, 0.0),
        style: StyleId(0),
        height: 2.5,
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
pub(crate) fn leader_style() -> MLeaderStyleValues {
    MLeaderStyleValues {
        path_type: MLeaderPathType::StraightLineSegments,
        enable_landing: true,
        enable_dogleg: true,
        landing_distance: 2.0,
        landing_gap: 0.1,
        arrowhead_size: 0.5,
        text_height: 0.2,
        text_style: StyleId(0),
        text_style_name: "Standard".into(),
        text_font: Some("arial.ttf".into()),
        scale_factor: 1.0,
        text_angle_type: MLeaderTextAngle::Horizontal,
    }
}
/// Two lines (one red, one ByLayer), a circle, a TEXT, an MTEXT and a
/// text-bearing MULTILEADER. Layers `0` and `WALLS` come from the shared
/// fixture.
pub(crate) fn filter_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_entity(entity(
        LINE_RED,
        "AcDbLine",
        LayerId(3),
        line((0.0, 0.0), (1.0, 0.0)),
    ))
    .unwrap();
    b.set_entity_render_attributes(
        LINE_RED,
        EntityRenderAttributes {
            clip: None,
            color: EntityColor::Explicit([255, 0, 0]),
            lineweight: EntityLineWeight::Explicit(0.50),
            transparency: EntityTransparency::Explicit(0.75),
            linetype_scale: 2.0,
            ..EntityRenderAttributes::default()
        },
    )
    .unwrap();
    b.insert_entity(entity(
        LINE_PLAIN,
        "AcDbLine",
        LayerId(0),
        line((0.0, 1.0), (1.0, 1.0)),
    ))
    .unwrap();
    b.set_entity_render_attributes(
        LINE_PLAIN,
        EntityRenderAttributes {
            clip: None,
            lineweight: EntityLineWeight::Explicit(0.25),
            transparency: EntityTransparency::Explicit(1.0),
            ..EntityRenderAttributes::default()
        },
    )
    .unwrap();
    b.insert_entity(entity(
        CIRCLE,
        "AcDbCircle",
        LayerId(3),
        SemanticGeometry::Circle {
            center: point(5.0, 5.0),
            radius: 2.0,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        },
    ))
    .unwrap();
    b.set_entity_render_attributes(
        CIRCLE,
        EntityRenderAttributes {
            clip: None,
            lineweight: EntityLineWeight::Explicit(0.50),
            transparency: EntityTransparency::Explicit(0.5),
            ..EntityRenderAttributes::default()
        },
    )
    .unwrap();
    b.insert_entity(entity(
        TEXT,
        "AcDbText",
        LayerId(0),
        text("Hello World", 0.0),
    ))
    .unwrap();
    b.insert_entity(entity(
        MTEXT,
        "AcDbMText",
        LayerId(0),
        text("hello \\Pworld", 10.0),
    ))
    .unwrap();
    let leader = MultiLeaderGeometry::created(
        leader_style(),
        "Standard".into(),
        2,
        point(0.0, 5.0),
        point(10.0, 8.0),
        "Hello Leader".into(),
    )
    .expect("a valid created leader");
    b.insert_entity(entity(
        LEADER,
        "AcDbMultiLeader",
        LayerId(0),
        SemanticGeometry::MultiLeader(Box::new(leader)),
    ))
    .unwrap();
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
pub(crate) fn model_ref(entity: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn filter(property: &str, value: &str, mode: SelectionMode) -> CommandPayload {
    CommandPayload::SelectFilter {
        property: property.into(),
        value: value.into(),
        mode,
    }
}
pub(crate) fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
pub(crate) fn ids(session: &SessionState) -> Vec<EntityId> {
    ref_ids(session).into_iter().map(|(_, id)| id).collect()
}

/// The selected refs as `(instance path, entity id)`, sorted path-aware so a
/// member reached through an `INSERT` is never interleaved with a top-level
/// entity that happens to share the id.
pub(crate) fn ref_ids(session: &SessionState) -> Vec<(Vec<EntityId>, EntityId)> {
    let mut ids: Vec<(Vec<EntityId>, EntityId)> = session
        .selection
        .refs()
        .iter()
        .map(|reference| (reference.instance.0.clone(), reference.entity))
        .collect();
    ids.sort_by(|left, right| left.0.cmp(&right.0).then(left.1 .0.cmp(&right.1 .0)));
    ids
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
pub(crate) fn entity_in(app: &Application, id: EntityId) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .cloned()
        .expect("entity exists")
}
pub(crate) fn text_value(entity: &DbEntity) -> Option<&str> {
    match &entity.geometry {
        SemanticGeometry::Text { text, .. } => Some(text),
        SemanticGeometry::MultiLeader(leader) => Some(&leader.text().string),
        _ => None,
    }
}
#[test]
pub(crate) fn qselect_matches_type_layer_color_and_linetype_case_insensitively() {
    let (mut app, mut session) = filter_app();

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("type", "line", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED, LINE_PLAIN]);

    // The stored type key is the other accepted spelling.
    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("TYPE", "AcDbLine", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED, LINE_PLAIN]);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("LAYER", "walls", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED, CIRCLE]);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("COLOR", "aci:1", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED]);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("LINETYPE", "ByLayer", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_RED, LINE_PLAIN, CIRCLE, TEXT, MTEXT, LEADER]
    );

    // TEXT and MTEXT are distinct aliases even though both are `Text` geometry.
    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("TYPE", "MTEXT", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![MTEXT]);
}
#[test]
pub(crate) fn qselect_is_selection_only_and_refuses_unknown_property() {
    let (mut app, mut session) = filter_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("TYPE", "CIRCLE", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![CIRCLE]);
    assert!(matches!(session.tool, ToolState::Selecting));
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);

    let error = run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("WEIGHT", "2", SelectionMode::Replace),
    )
    .unwrap_err();
    match error {
        CadError::InvalidInput(message) => {
            assert!(message.contains("qselect.unknown_property"), "{message}")
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
    // The refusal changes nothing: the previous match is still selected.
    assert_eq!(ids(&session), vec![CIRCLE]);
}
#[test]
pub(crate) fn qselect_zero_matches_is_a_diagnostic_and_an_empty_selection() {
    let (mut app, mut session) = filter_app();
    session.selection.insert(model_ref(CIRCLE));

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        filter("TYPE", "SPLINE", SelectionMode::Replace),
    )
    .unwrap();
    assert!(session.selection.is_empty());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "qselect.result"
            && diagnostic.message.contains("no model-space entity")));
}
#[test]
pub(crate) fn filter_adds_and_refuses_empty_value() {
    let (mut app, mut session) = filter_app();
    session.selection.insert(model_ref(LINE_PLAIN));

    run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter("TYPE", "CIRCLE", SelectionMode::Add),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_PLAIN, CIRCLE]);

    // ADD to an empty selection is valid (documented divergence from a dialog).
    session.selection.clear();
    run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter("LAYER", "0", SelectionMode::Add),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_PLAIN, TEXT, MTEXT, LEADER]);

    let error = run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter("TYPE", "  ", SelectionMode::Add),
    )
    .unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(ref m) if m.contains("filter.empty_value")));
}
