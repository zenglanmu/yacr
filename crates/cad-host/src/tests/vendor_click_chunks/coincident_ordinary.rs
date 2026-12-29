
/// A coincident *real* ordinary entity is a second real pick candidate at the
/// same place (the shape both real Tianzheng fixtures contain: a TCH object and
/// an ordinary LINE/polyline duplicating part of its geometry, each with its
/// own DWG handle). One click still selects exactly one ref; only the
/// `PICKADD` add-mode accumulation (or selection cycling) can bring both real
/// entities into the selection.
#[test]
fn a_coincident_ordinary_entity_is_a_second_candidate_but_one_click_selects_one_ref() {
    let tch = opaque_entity(1, "2C", SpaceId::Model, 0);
    let ordinary = DbEntity {
        object: DbObject {
            id: ObjectId(2),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: Some("2D".into()),
        },
        id: EntityId(2),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: -5.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 5.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 1,
    };
    let database = database_with(vec![tch, ordinary], Vec::new());
    let core = core_with_database(database);
    // The TCH stand-in is a shorter line on the same axis; the ordinary LINE
    // extends past it on both sides.
    let vendor = VendorRepresentationStore::new(
        7,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: vec![VendorPrimitive::Lines(vec![
                Point3 {
                    x: -2.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 2.0,
                    y: 0.0,
                    z: 0.0,
                },
            ])],
        }],
    );
    core.set_vendor_representations(Some(Arc::new(vendor)));
    plan_camera(
        &core,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );

    // Hover/selection-cycling candidates at the shared segment: two distinct
    // real entities (different EntityId and handle), not two copies of one.
    {
        let controller = core.controller.borrow();
        let drawing = controller.drawing().expect("document");
        let viewport = &controller.application.workspace.viewports[&controller.viewport_id];
        let policy = core.tolerance_policy();
        let overrides = cad_app::layers::LayerOverrideSet::new();
        let hidden = cad_app::SelectionSet::new();
        let stack = cad_app::picking::pick_candidates_at_screen(
            &drawing,
            DOC,
            &viewport.camera,
            [400.0, 300.0],
            viewport.logical_size,
            &policy,
            cad_app::BackFacePolicy::Cull,
            &overrides,
            &hidden,
            controller.application.vendor_representations.as_deref(),
        )
        .expect("candidates");
        let mut entities: Vec<EntityId> =
            stack.candidates.iter().map(|h| h.source.entity).collect();
        entities.sort_by_key(|e| e.0);
        assert_eq!(
            entities,
            vec![EntityId(1), EntityId(2)],
            "both real entities are candidates at the shared segment"
        );
    }

    // One click (Replace) selects exactly one of them: the top-ranked TCH
    // vendor entity.
    let shared_pixel = [400.0, 300.0];
    let selected = click_select_at(&core, shared_pixel);
    assert_eq!(selected.entity, EntityId(1));
    assert_single_selection(&core, EntityId(1), InstancePath::default());

    // PICKADD=2 add-mode accumulation: clicking the shared segment selects the
    // TCH entity (1 ref), then clicking the ordinary overhang selects the real
    // ordinary LINE as a second object (2 refs) — the documented way the two
    // coincident real entities end up selected together.
    core.command(CommandId::Select, CommandPayload::Selection(Vec::new()))
        .expect("clear selection");
    click_mode(&core, shared_pixel, SelectionMode::Add);
    assert_single_selection(&core, EntityId(1), InstancePath::default());
    let overhang_pixel = screen_of(
        &core,
        Point3 {
            x: 4.0,
            y: 0.0,
            z: 0.0,
        },
    );
    click_mode(&core, overhang_pixel, SelectionMode::Add);
    let refs = selected_refs(&core);
    assert_eq!(
        refs.len(),
        2,
        "add mode accumulates both real entities: {refs:?}"
    );
    assert_eq!(refs[0].entity, EntityId(1));
    assert_eq!(refs[1].entity, EntityId(2));
    let properties = core
        .controller
        .borrow()
        .selection_properties()
        .expect("properties");
    assert_eq!(properties.count, 2);
}
