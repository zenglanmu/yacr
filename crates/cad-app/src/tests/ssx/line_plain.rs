#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const LINE_PLAIN: EntityId = EntityId(10);
pub(crate) const LINE_RED: EntityId = EntityId(11);
pub(crate) const CIRCLE: EntityId = EntityId(12);
pub(crate) const TEXT_STANDARD: EntityId = EntityId(13);
pub(crate) const TEXT_NOTE: EntityId = EntityId(14);
pub(crate) const INSERT: EntityId = EntityId(15);
/// A member of the block definition: never a candidate in model space.
pub(crate) const BLOCK_MEMBER: EntityId = EntityId(20);
pub(crate) fn entity(
    id: EntityId,
    type_key: &str,
    layer: LayerId,
    space: SpaceId,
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
        space,
        geometry,
        draw_order: id.0 as i64,
    }
}
pub(crate) fn line(start: (f64, f64), end: (f64, f64)) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point(start.0, start.1),
        end: point(end.0, end.1),
    }
}
pub(crate) fn text(value: &str, style: StyleId) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: value.into(),
        position: point(0.0, 0.0),
        style,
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
pub(crate) fn app_with(extra: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for (id, name) in [(StyleId(0), "Standard"), (StyleId(1), "Note")] {
        builder
            .insert_style(Style {
                id,
                name: name.into(),
                resource_keys: Vec::new(),
            })
            .unwrap();
    }
    builder
        .insert_layout(Layout {
            id: LayoutId(2),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![BLOCK_MEMBER],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "CHAIR", point(0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(
            LINE_PLAIN,
            "AcDbLine",
            LayerId(0),
            SpaceId::Model,
            line((0.0, 0.0), (1.0, 0.0)),
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            LINE_RED,
            "AcDbLine",
            LayerId(7),
            SpaceId::Model,
            line((0.0, 1.0), (1.0, 1.0)),
        ))
        .unwrap();
    builder
        .set_entity_render_attributes(
            LINE_RED,
            EntityRenderAttributes {
                clip: None,
                color: EntityColor::Explicit([255, 0, 0]),
                linetype: EntityLineType::Explicit {
                    name: "DASHED".into(),
                    pattern: LinetypePattern::continuous(),
                    scale: 1.0,
                },
                ..EntityRenderAttributes::default()
            },
        )
        .unwrap();
    builder
        .insert_entity(entity(
            CIRCLE,
            "AcDbCircle",
            LayerId(7),
            SpaceId::Model,
            SemanticGeometry::Circle {
                center: point(5.0, 5.0),
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                radius: 2.0,
            },
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            TEXT_STANDARD,
            "AcDbText",
            LayerId(0),
            SpaceId::Model,
            text("Hello", StyleId(0)),
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            TEXT_NOTE,
            "AcDbText",
            LayerId(0),
            SpaceId::Model,
            text("World", StyleId(1)),
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            INSERT,
            "AcDbBlockReference",
            LayerId(0),
            SpaceId::Model,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: cad_domain::Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            EntityId(30),
            "AcDbLine",
            LayerId(0),
            SpaceId::Paper(LayoutId(2)),
            line((0.0, 0.0), (2.0, 0.0)),
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            BLOCK_MEMBER,
            "AcDbLine",
            LayerId(0),
            SpaceId::Block(BlockId(1)),
            line((0.0, 0.0), (1.0, 0.0)),
        ))
        .unwrap();
    for entity in extra {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([3u8; 32]),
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
pub(crate) fn model_ref(entity: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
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
pub(crate) fn ids(session: &SessionState) -> Vec<u128> {
    let mut ids: Vec<u128> = session
        .selection
        .refs()
        .iter()
        .map(|reference| reference.entity.0)
        .collect();
    ids.sort_unstable();
    ids
}
pub(crate) fn run(
    app: &mut Application,
    session: &mut SessionState,
    request: SsxRequest,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::SelectMatchingProperties,
            CommandPayload::SelectionTool(Box::new(SelectionToolPayload::Ssx(request))),
        ),
    )
}
pub(crate) fn set(criterion: SsxCriterion) -> SsxRequest {
    SsxRequest::Set(criterion)
}
#[test]
pub(crate) fn ssx_each_criterion_selects_its_exact_id_set() {
    for (request, expected) in [
        (set(SsxCriterion::Block("CHAIR".into())), vec![15]),
        (set(SsxCriterion::Entity("CIRCLE".into())), vec![12]),
        (set(SsxCriterion::Entity("LINE".into())), vec![10, 11]),
        (set(SsxCriterion::Entity("TEXT".into())), vec![13, 14]),
        (set(SsxCriterion::Layer("WALLS".into())), vec![11, 12]),
        (set(SsxCriterion::Color("aci:1".into())), vec![11]),
        // A bare ACI number is the same criterion value.
        (set(SsxCriterion::Color("1".into())), vec![11]),
        (set(SsxCriterion::LType("DASHED".into())), vec![11]),
        (
            set(SsxCriterion::LType("ByLayer".into())),
            vec![10, 12, 13, 14, 15],
        ),
        (set(SsxCriterion::Style("Standard".into())), vec![13]),
        (set(SsxCriterion::Style("Note".into())), vec![14]),
    ] {
        // A fresh session per criterion: the filter accumulates, and the
        // combination/overwrite rules are pinned by their own test.
        let (mut app, mut session) = app_with(Vec::new());
        let label = format!("{request:?}");
        let outcome = run(&mut app, &mut session, request).expect(&label);
        assert_eq!(ids(&session), expected, "{label}");
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "ssx.result"),
            "{label}"
        );
    }
}
#[test]
pub(crate) fn ssx_overwrites_a_criterion_and_clear_removes_it() {
    let (mut app, mut session) = app_with(Vec::new());

    run(&mut app, &mut session, set(SsxCriterion::Layer("0".into()))).unwrap();
    assert_eq!(ids(&session), vec![10, 13, 14, 15]);

    // Adding an existing criterion overwrites it (one value per criterion).
    run(
        &mut app,
        &mut session,
        set(SsxCriterion::Layer("WALLS".into())),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![11, 12]);

    // Two criteria combine (AND).
    run(
        &mut app,
        &mut session,
        set(SsxCriterion::Entity("LINE".into())),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![11]);

    // Clearing the layer leaves only the entity criterion active.
    let outcome = run(
        &mut app,
        &mut session,
        SsxRequest::Clear(SsxCriterionKind::Layer),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![10, 11]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "ssx.cleared"));

    // Clearing a criterion that is not set is a reported no-op, not a failure.
    let outcome = run(
        &mut app,
        &mut session,
        SsxRequest::Clear(SsxCriterionKind::Layer),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![10, 11]);
    assert!(outcome.diagnostics.iter().any(
        |diagnostic| diagnostic.code == "ssx.cleared" && diagnostic.message.contains("not set")
    ));

    // An empty filter is refused and leaves the selection untouched.
    let before = ids(&session);
    let error = run(
        &mut app,
        &mut session,
        SsxRequest::Clear(SsxCriterionKind::Entity),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("ssx.empty_filter"))
    );
    assert_eq!(ids(&session), before);
}

/// A block reference carrying one concrete attribute value.
pub(crate) fn attributed_insert(block: BlockId, tag: &str) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block,
        transform: Transform3::identity(),
        attributes: vec![AttributeValue {
            tag: tag.into(),
            value: "A-100".into(),
            flags: Default::default(),
            text: Default::default(),
            layer: LayerId(0),
            appearance: Default::default(),
            single_line_value: None,
            source_handle: None,
        }],
    }
}
#[test]
pub(crate) fn ssx_flag_selects_only_inserts_carrying_attribute_values() {
    // 16 is an attributed INSERT; 17 is a compound cell wrapping one; 15 is the
    // plain INSERT built by `app_with`.
    let attributed = EntityId(16);
    let nested = EntityId(17);
    let (mut app, mut session) = app_with(vec![
        entity(
            attributed,
            "AcDbBlockReference",
            LayerId(0),
            SpaceId::Model,
            attributed_insert(BlockId(1), "PART_NUMBER"),
        ),
        entity(
            nested,
            "AcDbBlockReference",
            LayerId(0),
            SpaceId::Model,
            SemanticGeometry::Compound(vec![
                line((0.0, 0.0), (1.0, 0.0)),
                attributed_insert(BlockId(1), "TAG"),
            ]),
        ),
    ]);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = run(&mut app, &mut session, set(SsxCriterion::Flag)).unwrap();
    assert_eq!(ids(&session), vec![16, 17]);
    assert!(outcome.changes.is_none());
    assert!(outcome.objects.is_empty());
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "ssx.criteria"
                && diagnostic.message.contains("flag"))
    );

    // Clearing FLAG leaves an empty filter (refused) but does remove it: the
    // following layer filter selects the plain INSERT again as well.
    let error = run(
        &mut app,
        &mut session,
        SsxRequest::Clear(SsxCriterionKind::Flag),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("ssx.empty_filter"))
    );
    run(&mut app, &mut session, set(SsxCriterion::Layer("0".into()))).unwrap();
    assert_eq!(ids(&session), vec![10, 13, 14, 15, 16, 17]);
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
}
#[test]
pub(crate) fn ssx_flag_seed_reads_the_template_inserts_attributes() {
    // A bare `SSX`/`SSX PICK` on an attributed INSERT seeds `flag`, so the
    // template's cell matches and a plain INSERT does not.
    let attributed = EntityId(16);
    let (mut app, mut session) = app_with(vec![entity(
        attributed,
        "AcDbBlockReference",
        LayerId(0),
        SpaceId::Model,
        attributed_insert(BlockId(1), "PART_NUMBER"),
    )]);
    session.selection = SelectionSet::from_refs(vec![model_ref(attributed)]);
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::SelectMatchingProperties, CommandPayload::None),
        )
        .unwrap();
    let echo = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "ssx.criteria")
        .expect("criteria echo");
    assert!(echo.message.contains("flag"), "{}", echo.message);
    // The seed also copies layer/entity/etc., so only the attributed cell (and
    // not the plain INSERT on the same layer) matches.
    assert_eq!(ids(&session), vec![16]);
}
