// ---- duplicates, custom psets and active-layer fallback --------------------

fn real_value(value: f64) -> BimValue {
    BimValue::Real {
        value,
        ifc_type: None,
        unit: None,
    }
}

fn text_value(value: &str) -> BimValue {
    BimValue::Text(value.to_string())
}

fn seeded_element(
    category: &str,
    name: &str,
    x: f64,
    y: f64,
    z: f64,
    extra: bool,
) -> BimElement {
    let mut identity = vec![
        BimProperty {
            name: "Category".into(),
            value: text_value(category),
        },
        BimProperty {
            name: "Name".into(),
            value: text_value(name),
        },
        BimProperty {
            name: "X".into(),
            value: real_value(x),
        },
        BimProperty {
            name: "Y".into(),
            value: real_value(y),
        },
        BimProperty {
            name: "Z".into(),
            value: real_value(z),
        },
    ];
    let mut dimensions = vec![
        BimProperty {
            name: "X".into(),
            value: real_value(x),
        },
        BimProperty {
            name: "Y".into(),
            value: real_value(y),
        },
        BimProperty {
            name: "Z".into(),
            value: real_value(z),
        },
    ];
    let mut psets = vec![
        BimPropertySet {
            name: "Identity Data".into(),
            properties: Vec::new(),
        },
        BimPropertySet {
            name: "Dimensions".into(),
            properties: Vec::new(),
        },
    ];
    if extra {
        identity.push(BimProperty {
            name: "Description".into(),
            value: text_value("kept"),
        });
        dimensions.push(BimProperty {
            name: "Angle".into(),
            value: real_value(12.5),
        });
        psets.push(BimPropertySet {
            name: "Custom Data".into(),
            properties: vec![
                BimProperty {
                    name: "Owner".into(),
                    value: text_value("surveyor"),
                },
                BimProperty {
                    name: "Priority".into(),
                    value: real_value(7.0),
                },
            ],
        });
    }
    psets[0].properties = identity;
    psets[1].properties = dimensions;
    BimElement {
        category: Some(category.to_string()),
        name: Some(name.to_string()),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets,
        evidence: BimEvidence::Declared,
    }
}

fn point_entity(id: u128, x: f64, y: f64, z: f64, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 { x, y, z }),
        draw_order: order,
    }
}

fn seeded_fixture() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    // Two project base point duplicates (ids 10 and 20) and one survey point.
    builder
        .insert_entity(point_entity(10, 1.0, 2.0, 3.0, 0))
        .unwrap();
    builder
        .set_entity_bim(
            EntityId(10),
            seeded_element(
                "project_base_point",
                "Custom Base",
                1.0,
                2.0,
                3.0,
                true,
            ),
        )
        .unwrap();
    builder
        .insert_entity(point_entity(20, 4.0, 5.0, 6.0, 1))
        .unwrap();
    builder
        .set_entity_bim(
            EntityId(20),
            seeded_element(
                "project_base_point",
                "Duplicate Base",
                4.0,
                5.0,
                6.0,
                false,
            ),
        )
        .unwrap();
    builder
        .insert_entity(point_entity(30, 7.0, 8.0, 9.0, 2))
        .unwrap();
    builder
        .set_entity_bim(
            EntityId(30),
            seeded_element(
                "survey_point",
                "Survey Point",
                7.0,
                8.0,
                9.0,
                false,
            ),
        )
        .unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

#[test]
fn duplicate_markers_update_the_smallest_id_and_keep_custom_data() {
    let (mut app, mut session) = seeded_fixture();
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::ProjectBasePoint,
        project_payload(-1.0, -2.0, -3.0),
    )
    .expect("update project base point");
    assert_eq!(outcome.objects, vec![ObjectId(10)]);
    let message = applied_diagnostic(&outcome, "projectbasepoint.applied");
    assert!(message.contains("updated"), "{message}");
    assert!(message.contains("10"), "{message}");
    assert!(
        message.contains("1 other `project_base_point` marker(s) left unchanged"),
        "{message}"
    );
    assert_eq!(
        (
            drawing(&app).entities().count(),
            drawing(&app).bim_elements().len()
        ),
        (3, 3),
        "updating a duplicate never deletes or merges markers"
    );

    // The smallest entity id is updated in place and keeps its custom name,
    // unrelated property and unrelated psets.
    let base_entity = entity(&app, EntityId(10));
    assert_eq!(base_entity.id, EntityId(10));
    assert_eq!(base_entity.layer, LayerId(0));
    assert_eq!(base_entity.draw_order, 0);
    assert_point(point_of(base_entity), -1.0, -2.0, -3.0);
    let base = bim(&app, EntityId(10));
    assert_datum_element(
        base,
        "project_base_point",
        "Custom Base",
        -1.0,
        -2.0,
        -3.0,
    );
    assert_text(base, "Identity Data", "Description", "kept");
    assert_real(base, "Dimensions", "Angle", 12.5);
    assert_text(base, "Custom Data", "Owner", "surveyor");
    assert_real(base, "Custom Data", "Priority", 7.0);

    // The larger duplicate and the survey point are untouched.
    assert_point(point_of(entity(&app, EntityId(20))), 4.0, 5.0, 6.0);
    assert_datum_element(
        bim(&app, EntityId(20)),
        "project_base_point",
        "Duplicate Base",
        4.0,
        5.0,
        6.0,
    );
    assert_point(point_of(entity(&app, EntityId(30))), 7.0, 8.0, 9.0);
    assert_datum_element(
        bim(&app, EntityId(30)),
        "survey_point",
        "Survey Point",
        7.0,
        8.0,
        9.0,
    );

    // One undo restores the smallest marker's old position and custom psets.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_point(point_of(entity(&app, EntityId(10))), 1.0, 2.0, 3.0);
    let restored = bim(&app, EntityId(10));
    assert_datum_element(
        restored,
        "project_base_point",
        "Custom Base",
        1.0,
        2.0,
        3.0,
    );
    assert_text(restored, "Identity Data", "Description", "kept");
    assert_real(restored, "Dimensions", "Angle", 12.5);
    assert_text(restored, "Custom Data", "Owner", "surveyor");
    assert_real(restored, "Custom Data", "Priority", 7.0);
    assert_eq!(
        (
            drawing(&app).entities().count(),
            drawing(&app).bim_elements().len()
        ),
        (3, 3)
    );
}

#[test]
fn creation_falls_back_to_layer_zero_when_the_active_layer_is_missing() {
    let (mut app, mut session) = fixture();
    session.active_layer = LayerId(99);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::SurveyPoint,
        survey_payload(1.0, 2.0, 3.0),
    )
    .expect("SURVEYPOINT with a missing active layer");
    let id = marker_id(&outcome);
    assert_eq!(entity(&app, id).layer, LayerId(0));
    assert_eq!(entity(&app, id).space, SpaceId::Model);
}
