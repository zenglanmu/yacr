
const DOC: DocumentId = DocumentId(1);

fn opaque_entity(id: u128, handle: &str, space: SpaceId, draw_order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "TCH_WALL".into(),
            revision: Revision(0),
            source_handle: Some(handle.into()),
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Opaque {
            type_key: "TCH_WALL".into(),
            version: 0,
            payload: Vec::new(),
        },
        draw_order,
    }
}

fn insert_entity(id: u128, block: BlockId, dx: f64, draw_order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block,
            transform: Transform3::translation(Point3 {
                x: dx,
                y: 0.0,
                z: 0.0,
            }),
            attributes: Vec::new(),
        },
        draw_order,
    }
}

fn database_with(
    entities: Vec<DbEntity>,
    blocks: Vec<(BlockId, Vec<EntityId>)>,
) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (id, members) in blocks {
        builder
            .insert_block(BlockDefinition {
                id,
                entities: members,
                dynamic_visibility: None,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    builder.finish().unwrap()
}

/// A mixed-primitive stand-in crossing the world origin (the camera target):
/// Lines (polyline), Segments (lines), Arc, Circle, Text anchor, plus a Block
/// primitive that the pick mapping must skip. Every pickable primitive belongs
/// to the one source entity.
fn mixed_primitives() -> Vec<VendorPrimitive> {
    vec![
        VendorPrimitive::Lines(vec![
            Point3 {
                x: 0.0,
                y: -5.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 5.0,
                z: 0.0,
            },
        ]),
        VendorPrimitive::Segments(vec![
            Point3 {
                x: -1.0,
                y: -5.0,
                z: 0.0,
            },
            Point3 {
                x: 1.0,
                y: -5.0,
                z: 0.0,
            },
            Point3 {
                x: -1.0,
                y: 5.0,
                z: 0.0,
            },
            Point3 {
                x: 1.0,
                y: 5.0,
                z: 0.0,
            },
        ]),
        VendorPrimitive::Arc {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            radius: 1.0,
            start: 0.0,
            sweep: std::f64::consts::PI,
        },
        VendorPrimitive::Circle {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            radius: 0.5,
        },
        VendorPrimitive::Text(VendorText {
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            height: 1.0,
            rotation: 0.0,
            wrap_width: None,
            attachment: 1,
            text: "TCH".into(),
        }),
        VendorPrimitive::Block {
            block: 0x10,
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            scale: Point3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
            rotation: 0.0,
        },
    ]
}

fn store(revision: u64) -> VendorRepresentationStore {
    VendorRepresentationStore::new(
        revision,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: mixed_primitives(),
        }],
    )
}

fn core_with_database(database: DrawingDatabase) -> HostCore {
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the host always has a document")
            .drawing = Arc::new(database);
    }
    core
}

fn plan_camera(core: &HostCore, center: Point3) {
    let mut controller = core.controller.borrow_mut();
    let id = controller.viewport_id;
    let viewport = controller
        .application
        .workspace
        .viewports
        .get_mut(&id)
        .expect("the host always has an active viewport");
    viewport.camera = Camera {
        eye: Point3 {
            x: center.x,
            y: center.y,
            z: 1000.0,
        },
        target: center,
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        projection: Projection::Orthographic { scale: 0.05 },
    };
    viewport.logical_size = [800.0, 600.0];
}

fn click_mode(core: &HostCore, pixel: [f64; 2], mode: SelectionMode) {
    let revision = core.request_context().metrics_revision.unwrap();
    dispatch_pointer(
        core,
        mouse(1, cad_app::interaction::PointerPhase::Down, pixel, revision),
    );
    dispatch_pointer(
        core,
        mouse(1, cad_app::interaction::PointerPhase::Up, pixel, revision),
    );
    dispatch_pointer(
        core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: pixel,
                metrics_revision: revision,
            },
            mode,
        },
    );
}

fn selected_refs(core: &HostCore) -> Vec<SelectionRef> {
    core.controller.borrow().session.selection.refs().to_vec()
}

fn assert_single_selection(
    core: &HostCore,
    expected_entity: EntityId,
    expected_instance: InstancePath,
) {
    let refs = selected_refs(core);
    assert_eq!(refs.len(), 1, "one click selects exactly one ref: {refs:?}");
    assert_eq!(refs[0].entity, expected_entity);
    assert_eq!(refs[0].instance, expected_instance);
    assert_eq!(refs[0].sub_element, None);
    assert_eq!(refs[0].document, DOC);
    let properties = core
        .controller
        .borrow()
        .selection_properties()
        .expect("a document is open");
    assert_eq!(properties.count, 1, "the properties panel sees one object");
    assert!(!properties.empty);
}

#[test]
fn clicking_a_multi_primitive_vendor_entity_selects_exactly_one_ref() {
    let database = database_with(vec![opaque_entity(1, "2C", SpaceId::Model, 0)], Vec::new());
    let core = core_with_database(database);
    core.set_vendor_representations(Some(Arc::new(store(7))));
    plan_camera(
        &core,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );

    // The catalogue really offers the synthesized Compound (all primitives are
    // one entity's stand-in), not several items.
    {
        let controller = core.controller.borrow();
        let drawing = controller.drawing().expect("document");
        let vendor = controller.application.vendor_representations.as_deref();
        let items = cad_app::picking::drawing_pick_items_with_vendor(&drawing, DOC, vendor);
        assert_eq!(items.len(), 1, "one entity contributes one pick item");
        assert!(matches!(items[0].geometry, SemanticGeometry::Compound(_)));
        assert_eq!(
            items[0].geometry_source,
            cad_domain::GeometrySource::ProxyCache
        );
        assert_eq!(items[0].source.entity, EntityId(1));
    }

    // Replace from an empty selection: one ref.
    let pixel = [400.0, 300.0];
    let selected = click_select_at(&core, pixel);
    assert_eq!(selected.entity, EntityId(1));
    assert_single_selection(&core, EntityId(1), InstancePath::default());

    // Add on top of an empty selection: still one ref (not one per primitive /
    // child of the Compound).
    core.command(CommandId::Select, CommandPayload::Selection(Vec::new()))
        .expect("clear selection");
    assert!(selected_refs(&core).is_empty());
    click_mode(&core, pixel, SelectionMode::Add);
    assert_single_selection(&core, EntityId(1), InstancePath::default());
}

#[test]
fn clicking_a_vendor_block_member_selects_one_ref_with_its_insert_instance_path() {
    let database = database_with(
        vec![
            opaque_entity(100, "2C", SpaceId::Block(BlockId(1)), 0),
            insert_entity(10, BlockId(1), 10.0, 1),
        ],
        vec![(BlockId(1), vec![EntityId(100)])],
    );
    let core = core_with_database(database);
    core.set_vendor_representations(Some(Arc::new(store(7))));
    plan_camera(
        &core,
        Point3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        },
    );

    let pixel = [400.0, 300.0];
    let selected = click_select_at(&core, pixel);
    assert_eq!(selected.entity, EntityId(100), "the block member entity");
    assert_eq!(
        selected.instance,
        InstancePath(vec![EntityId(10)]),
        "the containing INSERT instance path"
    );
    assert_single_selection(&core, EntityId(100), InstancePath(vec![EntityId(10)]));
}

#[test]
fn clicking_a_vendor_entity_in_three_d_uses_the_spatial_snapshot_and_selects_one_ref() {
    let database = database_with(vec![opaque_entity(1, "2C", SpaceId::Model, 0)], Vec::new());
    let core = core_with_database(database);
    let plan = Arc::new(store(7));
    let spatial = Arc::new(store(7 | (1u64 << 63)));
    core.set_vendor_view_representations(Some(plan.clone()), Some(spatial.clone()));

    core.command(
        CommandId::PositionCamera,
        CommandPayload::PositionCamera {
            eye: Point3 {
                x: 0.0,
                y: -10.0,
                z: 50.0,
            },
            target: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
    )
    .expect("CAMERA enters the 3D view");
    core.sync_render_with_edit(None).expect("render sync");
    {
        let controller = core.controller.borrow();
        assert_eq!(
            controller
                .application
                .workspace
                .viewports
                .get(&controller.viewport_id)
                .expect("viewport")
                .view_mode
                .kind(),
            cad_app::ProjectionKind::ThreeD,
            "the view is really ThreeD"
        );
        assert!(
            Arc::ptr_eq(
                controller
                    .application
                    .vendor_representations
                    .as_ref()
                    .expect("a vendor snapshot"),
                &spatial
            ),
            "3D picks from the spatial vendor snapshot"
        );
    }

    // The camera targets the world origin, where the stand-in crosses.
    let pixel = [400.0, 300.0];
    let selected = click_select_at(&core, pixel);
    assert_eq!(selected.entity, EntityId(1));
    assert_single_selection(&core, EntityId(1), InstancePath::default());
}
