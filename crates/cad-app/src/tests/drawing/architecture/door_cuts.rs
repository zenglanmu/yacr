
fn wall_element() -> BimElement {
    use cad_db::{BimPropertySet, BimSource};
    cad_db::BimElement {
        category: Some("wall".into()),
        name: Some("Wall 1".into()),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: vec![
            BimPropertySet {
                name: "Dimensions".into(),
                properties: vec![
                    real_property("Thickness", 0.1),
                    real_property("Height", 1.0),
                    real_property("BaseOffset", 0.0),
                ],
            },
            BimPropertySet {
                name: "Identity Data".into(),
                properties: vec![
                    real_property("StartX", 0.0),
                    real_property("StartY", 0.0),
                    real_property("EndX", 1.0),
                    real_property("EndY", 0.0),
                ],
            },
        ],
        evidence: cad_db::BimEvidence::Declared,
    }
}

fn app_with_wall() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let body = cad_domain::Body3d {
        kind: cad_domain::BodyKind::Solid,
        exact: cad_domain::BodyExact::Exact(Box::new(super::solids::unit_box())),
        display: cad_domain::BodyDisplay {
            mesh: cad_domain::Mesh::default(),
            edges: Vec::new(),
            tolerance: None,
            precision: cad_domain::Precision::Analytic,
            completeness: cad_domain::Completeness::Complete,
        },
    };
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Body3d(Box::new(body)),
            draw_order: 0,
        })
        .unwrap();
    builder
        .set_entity_bim(EntityId(10), wall_element())
        .unwrap();
    let (mut app, session, _) = app_from_builder(builder);
    app.set_solid_modeler(Some(Arc::new(FakeOpeningModeler)));
    (app, session)
}

#[test]
fn door_cuts_the_selected_wall_and_tags_the_leaf_in_one_undo_step() {
    let (mut app, mut session) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Door,
        CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
            offset: 0.5,
            width: 0.2,
            height: 0.6,
            sill: 0.0,
        })),
    )
    .expect("DOOR");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 2, "the cut wall + the leaf");
    let leaf = EntityId(outcome.objects[1].0);
    let element = drawing(&app).bim_element(leaf).expect("door identity");
    assert_eq!(element.category.as_deref(), Some("door"));
    assert_eq!(
        element
            .psets
            .iter()
            .flat_map(|set| set.properties.iter())
            .find(|property| property.name == "HostId")
            .map(|property| property.value.clone()),
        Some(BimValue::Text("10".into()))
    );

    // Undo restores the wall body and removes the leaf (one step).
    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert!(drawing(&app).entity(leaf).is_none());
    assert!(drawing(&app).entity(EntityId(10)).is_some());
    assert!(drawing(&app).bim_element(leaf).is_none());
}

#[test]
fn a_native_door_draws_a_plan_symbol_at_the_cut() {
    let (mut app, mut session) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Door,
        CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
            offset: 0.5,
            width: 0.2,
            height: 0.6,
            sill: 0.0,
        })),
    )
    .expect("DOOR");
    let leaf = EntityId(outcome.objects[1].0);
    let (delta, _stats, _ranges) = crate::render_scene::build_scene_stats_with_vendor_indexed(
        drawing(&app),
        TaskStamp::new(DocumentId(1), 0),
        None,
        None,
        &crate::layers::LayerOverrideSet::new(),
        cad_representation::SpaceSelection::Model,
        None,
        crate::render_scene::DisplaySettings {
            plan_cut_micrometres: Some(500_000),
            ..crate::render_scene::DisplaySettings::default()
        },
        None,
    )
    .expect("scene");
    assert!(
        delta.added.iter().any(|batch| {
            batch.color == [0.2, 0.4, 0.75]
                && batch
                    .sources
                    .first()
                    .is_some_and(|source| source.entity == leaf)
        }),
        "the door's derived plan symbol is a line batch tied to the leaf"
    );
    assert!(
        delta
            .added
            .iter()
            .any(|batch| batch.color == [0.72, 0.72, 0.72]),
        "the wall cut reads as a poche fill, not only an outline"
    );
}

#[test]
fn door_refuses_a_selection_that_is_not_a_wall() {
    let (mut app, mut session) = app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Door,
        CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
            offset: 0.5,
            width: 0.2,
            height: 0.6,
            sill: 0.0,
        })),
    );
    assert!(outcome.is_err(), "no selection must refuse");
}

#[test]
fn floor_extrudes_the_selected_profile_into_a_tagged_slab() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let lines = [
        line(911, p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)),
        line(912, p(3.0, 0.0, 0.0), p(3.0, 2.0, 0.0)),
        line(913, p(3.0, 2.0, 0.0), p(0.0, 2.0, 0.0)),
        line(914, p(0.0, 2.0, 0.0), p(0.0, 0.0, 0.0)),
    ];
    {
        let drawing = Arc::make_mut(
            &mut app
                .workspace
                .documents
                .get_mut(&DocumentId(1))
                .unwrap()
                .drawing,
        );
        let mut staged = drawing
            .begin_drawing_transaction("fixture", TransactionId(78))
            .expect("fixture transaction");
        for entity in lines {
            staged.insert_entity(entity).expect("fixture row");
        }
        staged.commit().expect("fixture commit");
    }
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(911 + index)));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Floor,
        CommandPayload::Architecture(ArchCommand::Floor(SlabInput { thickness: 0.2 })),
    )
    .expect("FLOOR");
    assert_eq!(outcome.objects.len(), 1);
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].distance, 0.2);
    assert_eq!(calls[0].direction, p(0.0, 0.0, -1.0));
    drop(calls);
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("floor identity");
    assert_eq!(element.category.as_deref(), Some("floor"));
    let volume = element
        .psets
        .iter()
        .flat_map(|set| set.properties.iter())
        .find(|property| property.name == "Volume")
        .map(|property| property.value.clone());
    match volume {
        Some(BimValue::Real { value, .. }) => assert!((value - 1.2).abs() < 1e-12, "{value}"),
        other => panic!("expected a real volume, got {other:?}"),
    }
}

#[test]
fn a_typed_wall_uses_the_opened_source_plan_elevation() {
    use cad_domain::{
        SourceSurface, SourceSurfaceKind, SourceSurfaceTable, SourceSurfaceView, ViewCamera,
        ViewProjection, WorkPlane,
    };

    let derived = SourceSurfaceView {
        camera: ViewCamera {
            eye: p(0.0, 0.0, 13.0),
            target: p(0.0, 0.0, 3.0),
            up: p(0.0, 1.0, 0.0),
            projection: ViewProjection::Orthographic { scale: 0.02 },
        },
        work_plane: WorkPlane {
            origin: p(0.0, 0.0, 3.0),
            u: p(1.0, 0.0, 0.0),
            v: p(0.0, 1.0, 0.0),
        },
    };
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_source_surfaces(
            SourceSurfaceTable::from_rows(vec![SourceSurface {
                id: 30,
                kind: SourceSurfaceKind::View,
                name: "Level 2".into(),
                number: None,
                parent: None,
                class: Some("DBViewPlan".into()),
                is_3d: Some(false),
                has_camera: false,
                source: "rvt".into(),
                restore: None,
                view: Some(derived),
            }])
            .expect("source table"),
        )
        .expect("install");
    let (mut app, mut session, _) = app_from_builder(builder);
    let _calls = with_modeler(&mut app);

    execute(
        &mut app,
        &mut session,
        CommandId::ViewSource,
        CommandPayload::ViewSource(30),
    )
    .expect("VIEWSOURCE");
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].work_plane.origin.z,
        3.0,
        "the opened source plan sets the level work plane"
    );

    // The typed payload carries z = 0; the command must adopt the work plane.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Wall,
        CommandPayload::Architecture(ArchCommand::Wall(WallInput {
            start: p(0.0, 0.0, 0.0),
            end: p(6.0, 0.0, 0.0),
            thickness: 0.2,
            height: 2.8,
            name: Some("Level 2 Wall".into()),
        })),
    )
    .expect("WALL");
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("BIM identity");
    let dimensions = element
        .psets
        .iter()
        .find(|set| set.name == "Dimensions")
        .expect("dimensions pset");
    let base = dimensions
        .properties
        .iter()
        .find(|property| property.name == "BaseOffset")
        .expect("BaseOffset");
    assert_eq!(
        base.value,
        BimValue::Real {
            value: 3.0,
            ifc_type: None,
            unit: None
        },
        "the wall base follows the opened plan's work plane, not z = 0"
    );
}
