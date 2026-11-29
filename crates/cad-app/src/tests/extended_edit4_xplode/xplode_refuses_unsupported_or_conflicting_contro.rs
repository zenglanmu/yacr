#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn xplode_refuses_unsupported_or_conflicting_controls_without_writing() {
    let (mut app, mut session) = two_line_block();
    let before = revision(&app);
    select(&mut session, &[1]);
    let error = xplode(
        &mut app,
        &mut session,
        Some(XPlodeSettings {
            inherit_from_parent: false,
            properties: vec![property("transparency", "50")],
        }),
    )
    .expect_err("XPLODE has no transparency option");
    assert!(
        error.to_string().contains("xplode.unsupported_property"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(drawing_of(&app).entity(EntityId(1)).is_some());

    let error = xplode(
        &mut app,
        &mut session,
        Some(XPlodeSettings {
            inherit_from_parent: true,
            properties: vec![property("layer", "WALLS")],
        }),
    )
    .expect_err("the two options are mutually exclusive");
    assert!(
        error.to_string().contains("xplode.conflicting_options"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let error = xplode(
        &mut app,
        &mut session,
        Some(XPlodeSettings {
            inherit_from_parent: false,
            properties: vec![property("color", "not-a-color")],
        }),
    )
    .expect_err("the colour grammar refuses a bad value");
    assert!(
        error.to_string().contains("xplode.invalid_value"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn xplode_refuses_a_non_insert_selection_without_writing() {
    let (mut app, mut session) = build(
        vec![part(
            1,
            line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            LayerId(0),
            SpaceId::Model,
            "AcDbLine",
            0,
        )],
        Vec::new(),
        Vec::new(),
    );
    let before = revision(&app);
    select(&mut session, &[1]);
    let error =
        xplode(&mut app, &mut session, None).expect_err("XPLODE's domain is block references");
    assert!(error.to_string().contains("xplode.unsupported"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
/// One block reference whose placement and layer visibility the test controls.
pub(crate) fn positioned_block_app(
    transform: Transform3,
    insert_layer: LayerId,
    layer_visible: bool,
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layer(Layer {
        id: LayerId(3),
        name: "WALLS".into(),
        visible: layer_visible,
    })
    .unwrap();
    b.insert_block(block(1, vec![100])).unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert(1, transform, Vec::new()),
        insert_layer,
        SpaceId::Model,
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());
    (app, session)
}
#[test]
pub(crate) fn xplode_refuses_non_uniform_and_frozen_layer_sources_without_writing() {
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = 2.0;
    matrix[1][1] = 3.0;
    let (mut app, mut session) = positioned_block_app(Transform3 { matrix }, LayerId(0), true);
    let before = revision(&app);
    select(&mut session, &[1]);
    let error =
        xplode(&mut app, &mut session, None).expect_err("XPLODE refuses unequal X/Y scales");
    assert!(error.to_string().contains("xplode.non_uniform"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut session) = positioned_block_app(Transform3::identity(), LayerId(3), false);
    let before = revision(&app);
    select(&mut session, &[1]);
    let error =
        xplode(&mut app, &mut session, None).expect_err("XPLODE refuses a frozen-layer object");
    assert!(error.to_string().contains("xplode.frozen_layer"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
