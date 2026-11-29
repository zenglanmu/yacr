#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dimrotated_object_form_measures_a_circle_along_the_dimension_direction() {
    // A circle of radius 2: the object form takes the two extent points along the
    // dimension-line direction, so a 90 degree line measures the 4 unit diameter.
    let (mut app, mut session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        10,
        SemanticGeometry::Circle {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 2.0,
        },
        0,
    ))
    .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRotated,
        object_payload(10, point(5.0, 0.0), 90.0, None),
    )
    .unwrap();
    let dimension = stored(&app, out.objects[0]);
    let (first, second, _) = linear_points(&dimension);
    assert!(approx(first.x, 0.0) && approx(first.y, 2.0), "{first:?}");
    assert!(
        approx(second.x, 0.0) && approx(second.y, -2.0),
        "{second:?}"
    );
    assert!(
        approx(dimension.measurement(), 4.0),
        "the diameter is 4, got {}",
        dimension.measurement()
    );
}
#[test]
pub(crate) fn dimrotated_new_forms_refuse_by_name_without_writing() {
    let (mut app, mut session) = drawing_app();
    let before = revision(&app);
    let before_undo = undo_depth(&app);
    let cases: Vec<(CommandPayload, &str)> = vec![
        (
            points_payload_with_text(
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(5.0, 5.0),
                0.0,
                Some("   "),
            ),
            "dimrotated.bad_text",
        ),
        (
            points_payload_with_text(
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(5.0, 5.0),
                0.0,
                Some(&"a".repeat(MAX_TOOL_TEXT_CHARS + 1)),
            ),
            "dimrotated.bad_text",
        ),
        // Entity 3 is an INSERT: it has no two-origin object model.
        (
            object_payload(3, point(5.0, 5.0), 0.0, None),
            "dimrotated.object_unsupported",
        ),
        // Another document's ref is not addressable.
        (
            CommandPayload::RotatedLinearDimension(Box::new(
                crate::RotatedLinearDimensionCommand::Object {
                    target: SelectionRef {
                        document: DocumentId(2),
                        entity: EntityId(1),
                        instance: InstancePath::default(),
                        sub_element: None,
                    },
                    location: point(5.0, 5.0),
                    rotation: 0.0,
                    text_override: None,
                },
            )),
            "dimrotated.not_addressable",
        ),
    ];
    for (payload, code) in cases {
        let error = execute(&mut app, &mut session, CommandId::DimRotated, payload).unwrap_err();
        assert!(
            format!("{error:?}").contains(code),
            "expected {code}, got {error:?}"
        );
        assert_eq!(revision(&app), before, "{code} bumps no revision");
        assert_eq!(undo_depth(&app), before_undo, "{code} records no undo");
    }
}
