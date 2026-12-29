
#[test]
fn a_direction_payload_keeps_the_existing_selection_refusals() {
    let (mut app, mut session) = fixture();
    let line = DbEntity {
        object: DbObject {
            id: ObjectId(30),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(30),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 1,
    };
    let mut drawing = app.workspace.documents[&DocumentId(1)]
        .drawing
        .as_ref()
        .clone();
    drawing
        .apply_drawing_changes(
            "line",
            crate::app_drawing::next_transaction_id(),
            vec![(EntityId(30), Some(line))],
        )
        .expect("line");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    session.selection.replace([ref_of(30)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
        CommandPayload::Explode(crate::ExplodeInput {
            dx: 1.0,
            dy: 0.0,
            dz: 0.0,
        }),
    )
    .expect_err("a LINE is not a component");
    let text = match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    };
    assert!(text.starts_with("explode.not_component:"), "{text}");
}
