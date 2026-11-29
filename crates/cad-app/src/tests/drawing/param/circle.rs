#![allow(unused_imports, unused_macros)]
use super::*;

/// A model-space circle with the given radius.
pub(crate) fn circle(id: u128, radius: f64) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Circle {
            center: point(id as f64, 0.0),
            normal: cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
    )
}
/// A wide polyline at y = `id`.
pub(crate) fn wide_polyline(id: u128, width: f64) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Polyline {
            points: vec![point(0.0, id as f64), point(10.0, id as f64)],
            bulges: vec![0.0],
            closed: false,
            width,
        },
    )
}
/// One text entity of height `height`.
pub(crate) fn text(id: u128, height: f64) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Text {
            text: "hello".into(),
            position: point(0.0, id as f64),
            style: cad_domain::StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: cad_domain::TextAlignH::Left,
            v_align: cad_domain::TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
    )
}
/// A Work-mode application over the given entities (no parameters, no bindings).
pub(crate) fn param_app(entities: Vec<(u128, SemanticGeometry)>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (order, (id, geometry)) in entities.into_iter().enumerate() {
        builder
            .insert_entity(ent(id, geometry, order as i64))
            .unwrap();
    }
    let drawing = builder.finish().expect("a valid parameter document");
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
/// A Work-mode app over a builder that already holds the document.
pub(crate) fn app_with(builder: DrawingDatabaseBuilder) -> (Application, SessionState) {
    let drawing = builder.finish().expect("a valid parameter document");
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
/// Base rows `r=20`, `q=10`, `s=7`; one circle bound to `r`. Configurations:
/// `small` overrides `r=5`, `qonly` overrides `q=99`, `hide` suppresses `s`.
pub(crate) fn configured_app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (id, geometry) = circle(1, 20.0);
    builder.insert_entity(ent(id, geometry, 0)).unwrap();
    let table = ParamTable::from_rows([
        ParamRow::new(ParamSeq(1), "r", ParamKind::Length, Expr::Num(20.0)).unwrap(),
        ParamRow::new(ParamSeq(2), "q", ParamKind::Length, Expr::Num(10.0)).unwrap(),
        ParamRow::new(ParamSeq(3), "s", ParamKind::Length, Expr::Num(7.0)).unwrap(),
    ])
    .unwrap();
    builder.set_parameters(table).unwrap();
    let mut configs = ParamConfigTable::new();
    let mut small = ParamConfig::new("small").unwrap();
    small.set_override(ParamSeq(1), Expr::Num(5.0)).unwrap();
    configs.insert(small).unwrap();
    let mut qonly = ParamConfig::new("qonly").unwrap();
    qonly.set_override(ParamSeq(2), Expr::Num(99.0)).unwrap();
    configs.insert(qonly).unwrap();
    let mut hide = ParamConfig::new("hide").unwrap();
    hide.suppress(ParamSeq(3));
    configs.insert(hide).unwrap();
    builder.set_param_configs(configs).unwrap();
    builder
        .set_param_bindings(
            EntityId(1),
            ParamBindings::from_entries([("radius".to_string(), Expr::Ref(ParamSeq(1)))]).unwrap(),
        )
        .unwrap();
    app_with(builder)
}
/// An app whose only entity is a block INSERT (P1 defers an `Insert` evaluator).
pub(crate) fn insert_app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: cad_domain::BlockId(0),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(ent(
            1,
            SemanticGeometry::Insert {
                block: cad_domain::BlockId(0),
                transform: cad_domain::Transform3::identity(),
                attributes: Vec::new(),
            },
            0,
        ))
        .unwrap();
    app_with(builder)
}
pub(crate) fn stored_drawing(app: &Application) -> Arc<DrawingDatabase> {
    app.workspace.documents[&DocumentId(1)].drawing.clone()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn geometry(app: &Application, id: u128) -> SemanticGeometry {
    stored_drawing(app)
        .entity(EntityId(id))
        .expect("the entity exists")
        .geometry
        .clone()
}
pub(crate) fn radius(app: &Application, id: u128) -> f64 {
    match geometry(app, id) {
        SemanticGeometry::Circle { radius, .. } => radius,
        other => panic!("expected a circle, got {other:?}"),
    }
}
pub(crate) fn seq_of(app: &Application, name: &str) -> ParamSeq {
    stored_drawing(app)
        .parameters()
        .get_by_name(name)
        .expect("the parameter exists")
        .seq
}
pub(crate) fn create(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    kind: ParamKind,
    value: f64,
) {
    execute(
        app,
        session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Create {
            name: name.into(),
            kind,
            expr: Expr::Num(value),
        }),
    )
    .expect("create");
}
pub(crate) fn bind(
    app: &mut Application,
    session: &mut SessionState,
    slots: Vec<(String, Expr)>,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Bind { slots }),
    )
}
pub(crate) fn set_property(
    app: &mut Application,
    session: &mut SessionState,
    key: &str,
    value: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::SetEntityProperty,
        CommandPayload::EntityProperty {
            key: key.into(),
            value: value.into(),
        },
    )
}
pub(crate) fn undo(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    execute(app, session, CommandId::Undo, CommandPayload::None).expect("undo")
}
pub(crate) fn redo(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    execute(app, session, CommandId::Redo, CommandPayload::None).expect("redo")
}
/// Lock one layer through the layer-table write (the only sanctioned path).
pub(crate) fn lock_layer(app: &mut Application, layer: LayerId) {
    let mut database = stored_drawing(app).as_ref().clone();
    let mut attributes = database.layer_attributes(layer);
    attributes.locked = true;
    database
        .set_layer_attributes(layer, attributes, TransactionId(900), "lock")
        .expect("a layer-table attribute write is always allowed");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("the document is open")
        .drawing = Arc::new(database);
}
#[test]
pub(crate) fn create_and_bind_drive_the_circle_radius_in_one_revision_each() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);

    let before = revision(&app);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "create is one revision"
    );
    assert_eq!(undo_depth(&app), 1, "create is one undo step");
    // An unreferenced parameter is a table row only: the element geometry is
    // untouched until a binding names it.
    assert_eq!(radius(&app, 1), 10.0);

    let seq = seq_of(&app, "r");
    let before = revision(&app);
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "bind is one revision"
    );
    assert_eq!(undo_depth(&app), 2, "bind is one undo step");
    assert_eq!(radius(&app, 1), 20.0, "the binding derives the geometry");

    // The read side lists exactly the referenced parameter, with its document
    // name as the source label and a number editor.
    let properties = crate::SelectionProperties::extract(&stored_drawing(&app), &session.selection);
    let row = properties
        .rows
        .iter()
        .find(|row| row.key == "param.r")
        .expect("the referenced parameter is listed");
    assert_eq!(row.value.as_deref(), Some("20"));
    assert_eq!(row.label.as_deref(), Some("r"));
    assert_eq!(row.group, crate::selection::PropertyGroup::Param);
    assert_eq!(row.kind, crate::selection::PropertyKind::Number);
    assert!(row.editable);

    // An element with no bindings has no parameter rows.
    let (unbound, unbound_session) = param_app(vec![circle(2, 5.0)]);
    let properties =
        crate::SelectionProperties::extract(&stored_drawing(&unbound), &unbound_session.selection);
    assert!(properties
        .rows
        .iter()
        .all(|row| !row.key.starts_with("param.")));
}
#[test]
pub(crate) fn value_edit_through_the_property_command_rewrites_the_radius() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");

    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = set_property(&mut app, &mut session, "param.r", "35").expect("value edit");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    assert!(outcome.changes.is_some());
    assert_eq!(radius(&app, 1), 35.0);
    assert_eq!(
        stored_drawing(&app)
            .parameters()
            .get_by_name("r")
            .expect("the row exists")
            .expr,
        Expr::Num(35.0)
    );

    // Writing the same number again is a no-op: no transaction, no history.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = set_property(&mut app, &mut session, "param.r", "35").expect("no-op");
    assert!(outcome.changes.is_none(), "a no-op publishes no ChangeSet");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "property.unchanged"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
}
#[test]
pub(crate) fn a_mixed_multi_selection_refuses_the_whole_write() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0), circle(2, 10.0)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");

    // Only the first circle is bound.
    session.selection.replace([ref_of(1)]);
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");
    assert_eq!(radius(&app, 1), 20.0);
    assert_eq!(radius(&app, 2), 10.0);

    session.selection.replace([ref_of(1), ref_of(2)]);
    // The read side intersects by key: one bound and one unbound element share no
    // `param.r` row, so the panel cannot offer a write that must be refused.
    let properties = crate::SelectionProperties::extract(&stored_drawing(&app), &session.selection);
    assert!(
        properties.rows.iter().all(|row| row.key != "param.r"),
        "a mixed bound/unbound selection has no shared parameter row"
    );
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = set_property(&mut app, &mut session, "param.r", "35").unwrap_err();
    assert!(
        format!("{error:?}").contains("param.mixed"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "no partial write");
    assert_eq!(undo_depth(&app), depth);
    assert_eq!(radius(&app, 1), 20.0);
    assert_eq!(radius(&app, 2), 10.0);
}
