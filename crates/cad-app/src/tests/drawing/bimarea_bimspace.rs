
#[test]
fn bimarea_and_bimspace_bind_selected_boundaries_like_room() {
    let (mut app, mut session) = app();
    add_closed_rect(&mut app, 971, 4.0, 3.0, 0.0);
    select_rect(&mut session, 971);
    let before = drawing(&app).revision();
    let area = execute(
        &mut app,
        &mut session,
        CommandId::BimArea,
        CommandPayload::Architecture(ArchCommand::BimArea(RoomInput {
            name: "Net Area".into(),
        })),
    )
    .expect("BIMAREA");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(area.objects.len(), 2, "boundary + area label");
    assert_eq!(area.diagnostics[0].code, "bimarea.created");
    let area_id = EntityId(area.objects[0].0);
    let boundary = drawing(&app).entity(area_id).expect("area boundary");
    assert!(matches!(
        &boundary.geometry,
        SemanticGeometry::Polyline {
            closed: true,
            points,
            ..
        } if points.len() == 4
    ));
    let element = drawing(&app).bim_element(area_id).expect("area identity");
    assert_native_element(element, "area", "Net Area");
    assert!(!has_pset(element, "Room Data"));
    assert_eq!(text_in(element, "Area Data", "Name"), "Net Area");
    assert_eq!(text_in(element, "Area Data", "Category"), "area");
    assert!((real_in(element, "Area Data", "Area") - 12.0).abs() < 1e-12);
    assert!((real_in(element, "Area Data", "Perimeter") - 14.0).abs() < 1e-12);
    assert!(drawing(&app).entities().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text.starts_with("Net Area"))
    }));

    select_rect(&mut session, 971);
    let space = execute(
        &mut app,
        &mut session,
        CommandId::BimSpace,
        CommandPayload::None,
    )
    .expect("BIMSPACE");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 2));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2);
    assert_eq!(space.objects.len(), 2, "boundary + area label");
    assert_eq!(space.diagnostics[0].code, "bimspace.created");
    let space_id = EntityId(space.objects[0].0);
    let space_element = drawing(&app).bim_element(space_id).expect("space identity");
    assert_native_element(space_element, "space", "Space 1");
    assert_eq!(text_in(space_element, "Space Data", "Category"), "space");
    assert!((real_in(space_element, "Space Data", "Area") - 12.0).abs() < 1e-12);
    assert!((real_in(space_element, "Space Data", "Perimeter") - 14.0).abs() < 1e-12);
}

#[test]
fn new_commands_refuse_invalid_inputs_before_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    session.selection = SelectionSet::from_refs(Vec::<SelectionRef>::new());

    let stair = |start, end, width, risers, riser_height| {
        CommandPayload::Architecture(ArchCommand::Stair(StairInput {
            start,
            end,
            width,
            risers,
            riser_height,
            name: None,
        }))
    };
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Stair,
        stair(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 1.0, 4, 0.2),
        "stair.length",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Stair,
        stair(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 0, 0.2),
        "stair.risers",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Stair,
        stair(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 1001, 0.2),
        "stair.risers",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Stair,
        stair(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 4, 0.0),
        "stair.riser_height",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Stair,
        stair(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), -1.0, 4, 0.2),
        "stair.width",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Stair,
        stair(p(f64::NAN, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 4, 0.2),
        "stair.point",
    );

    let ramp = |start, end, width, rise| {
        CommandPayload::Architecture(ArchCommand::Ramp(RampInput {
            start,
            end,
            width,
            rise,
            name: None,
        }))
    };
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Ramp,
        ramp(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 0.0),
        "ramp.rise",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Ramp,
        ramp(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 1.0, 1.0),
        "ramp.length",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Ramp,
        ramp(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), -0.5, 1.0),
        "ramp.width",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Ramp,
        ramp(p(0.0, 0.0, 0.0), p(f64::INFINITY, 0.0, 0.0), 1.0, 1.0),
        "ramp.point",
    );

    let footing = |center, width, depth, height| {
        CommandPayload::Architecture(ArchCommand::Footing(FootingInput {
            center,
            width,
            depth,
            height,
            name: None,
        }))
    };
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Footing,
        footing(p(0.0, 0.0, 0.0), 0.0, 1.0, 1.0),
        "footing.width",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Footing,
        footing(p(0.0, 0.0, 0.0), 1.0, -1.0, 1.0),
        "footing.depth",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Footing,
        footing(p(0.0, 0.0, 0.0), 1.0, 1.0, 0.0),
        "footing.height",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Footing,
        footing(p(f64::NAN, 0.0, 0.0), 1.0, 1.0, 1.0),
        "footing.point",
    );

    let duct = |start, end, width, height| {
        CommandPayload::Architecture(ArchCommand::Duct(DuctInput {
            start,
            end,
            width,
            height,
            name: None,
        }))
    };
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Duct,
        duct(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 0.5, 0.5),
        "duct.length",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Duct,
        duct(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 0.0, 0.5),
        "duct.width",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Duct,
        duct(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 0.5, -1.0),
        "duct.height",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Duct,
        duct(p(f64::NAN, 0.0, 0.0), p(1.0, 0.0, 0.0), 0.5, 0.5),
        "duct.point",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::CableTray,
        CommandPayload::Architecture(ArchCommand::CableTray(DuctInput {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
            width: 0.0,
            height: 0.5,
            name: None,
        })),
        "cable_tray.width",
    );

    let pipe = |start, end, diameter| {
        CommandPayload::Architecture(ArchCommand::Pipe(PipeInput {
            start,
            end,
            diameter,
            name: None,
        }))
    };
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Pipe,
        pipe(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 0.2),
        "pipe.length",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Pipe,
        pipe(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 0.0),
        "pipe.diameter",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Pipe,
        pipe(p(f64::NAN, 0.0, 0.0), p(0.0, 0.0, 1.0), 0.2),
        "pipe.point",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Conduit,
        CommandPayload::Architecture(ArchCommand::Conduit(PipeInput {
            start: p(0.0, 0.0, 0.0),
            end: p(0.0, 0.0, 1.0),
            diameter: -0.1,
            name: None,
        })),
        "conduit.diameter",
    );

    assert_refusal(
        &mut app,
        &mut session,
        CommandId::BimArea,
        CommandPayload::Architecture(ArchCommand::BimArea(RoomInput {
            name: "Area".into(),
        })),
        "bimarea.selection_empty",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::BimArea,
        CommandPayload::Architecture(ArchCommand::BimArea(RoomInput { name: "   ".into() })),
        "bimarea.name",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::BimSpace,
        CommandPayload::Architecture(ArchCommand::BimSpace(RoomInput {
            name: "Space".into(),
        })),
        "bimspace.selection_empty",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::BimSpace,
        CommandPayload::Architecture(ArchCommand::BimSpace(RoomInput {
            name: String::new(),
        })),
        "bimspace.name",
    );
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn new_solid_commands_refuse_without_a_solid_modeler() {
    let (mut app, mut session) = app();
    add_closed_rect(&mut app, 981, 2.0, 2.0, 0.0);
    select_rect(&mut session, 981);
    let before = drawing(&app).revision();
    let commands: Vec<(CommandId, CommandPayload)> = vec![
        (
            CommandId::Ceiling,
            CommandPayload::Architecture(ArchCommand::Ceiling(SlabInput { thickness: 0.1 })),
        ),
        (
            CommandId::Stair,
            CommandPayload::Architecture(ArchCommand::Stair(StairInput {
                start: p(0.0, 0.0, 0.0),
                end: p(4.0, 0.0, 0.0),
                width: 1.0,
                risers: 4,
                riser_height: 0.25,
                name: None,
            })),
        ),
        (
            CommandId::Ramp,
            CommandPayload::Architecture(ArchCommand::Ramp(RampInput {
                start: p(0.0, 0.0, 0.0),
                end: p(4.0, 0.0, 0.0),
                width: 1.0,
                rise: 1.0,
                name: None,
            })),
        ),
        (
            CommandId::Footing,
            CommandPayload::Architecture(ArchCommand::Footing(FootingInput {
                center: p(0.0, 0.0, 0.0),
                width: 1.0,
                depth: 1.0,
                height: 1.0,
                name: None,
            })),
        ),
        (
            CommandId::Duct,
            CommandPayload::Architecture(ArchCommand::Duct(DuctInput {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
                width: 0.5,
                height: 0.5,
                name: None,
            })),
        ),
        (
            CommandId::CableTray,
            CommandPayload::Architecture(ArchCommand::CableTray(DuctInput {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
                width: 0.5,
                height: 0.5,
                name: None,
            })),
        ),
        (
            CommandId::Pipe,
            CommandPayload::Architecture(ArchCommand::Pipe(PipeInput {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
                diameter: 0.2,
                name: None,
            })),
        ),
        (
            CommandId::Conduit,
            CommandPayload::Architecture(ArchCommand::Conduit(PipeInput {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
                diameter: 0.2,
                name: None,
            })),
        ),
    ];
    for (id, payload) in commands {
        let error = execute(&mut app, &mut session, id, payload).expect_err("no modeler");
        let text = match error {
            CadError::Unsupported(text) => text,
            other => panic!("expected Unsupported, got {other:?}"),
        };
        assert!(
            text.contains("unsupported-runtime: solid-modeler"),
            "{text}"
        );
        assert_eq!(drawing(&app).revision(), before);
        assert_eq!(
            app.history
                .get(&DocumentId(1))
                .map(|history| history.undo_depth())
                .unwrap_or(0),
            0
        );
    }
}
