
#[test]
fn detail_letter_scope_survives_snapshot_reinstall() {
    let mut source = host_with_builder(detail_builder());
    host_run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    host_run(
        &mut source,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("DETAIL_99".into()),
    );
    let first = host_run(
        &mut source,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [75.0, 40.0],
            radius: 18.0,
            scale: None,
        }),
    );
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let snapshot = source.snapshot_document().expect("snapshot");

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-letters.ymodel".into()),
        )
        .expect("install");
    let drawing = host_drawing(&reopened);
    let layout_id = drawing.layouts().next().expect("sheet").id;
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert!(
        drawing
            .layers()
            .find(|layer| layer.name == "DETAIL_99")
            .is_some_and(|layer| layer.visible),
        "the user DETAIL_99 layer survives the snapshot"
    );
    reopened.session.active_space = SpaceId::Paper(layout_id);

    host_run(
        &mut reopened,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("DETAIL_98".into()),
    );
    let second = host_run(
        &mut reopened,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Rect {
            min: [60.0, 30.0],
            max: [90.0, 50.0],
            scale: None,
        }),
    );
    assert!(
        second.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "after reopen the second detail still gets B: {}",
        second.diagnostics[0].message
    );
    let drawing = host_drawing(&reopened);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
}

#[test]
fn section_letter_scope_survives_snapshot_reinstall() {
    let mut source = host_with_builder(section_builder());
    host_run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    host_run(
        &mut source,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("SECTION_99".into()),
    );
    let cut = |host: &mut HostController| {
        host_run(
            host,
            CommandId::SectionView,
            CommandPayload::SectionView(crate::SectionViewInput {
                start: [0.0, 30.0],
                end: [100.0, 30.0],
                hatch_angle_deg: None,
                hatch_scale: None,
                view_scale: None,
                pattern: None,
            }),
        )
    };
    let first = cut(&mut source);
    assert!(first.diagnostics[0].message.contains("two A labels"));
    let snapshot = source.snapshot_document().expect("snapshot");

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-letters.ymodel".into()),
        )
        .expect("install");
    let sheet_1 = host_drawing(&reopened)
        .layouts()
        .find(|layout| layout.name == "Sheet1")
        .expect("sheet 1")
        .id;
    reopened.session.active_space = SpaceId::Paper(sheet_1);
    host_run(
        &mut reopened,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("SECTION_98".into()),
    );
    host_run(&mut reopened, CommandId::NewSheet, CommandPayload::None);
    let second = cut(&mut reopened);
    assert!(
        second.diagnostics[0].message.contains("two B labels"),
        "after reopen a section on a new sheet still gets B: {}",
        second.diagnostics[0].message
    );
    let drawing = host_drawing(&reopened);
    let sheet_2 = drawing
        .layouts()
        .find(|layout| layout.name == "Sheet2")
        .expect("sheet 2")
        .id;
    assert_eq!(section_labels(&drawing, sheet_1), vec!["SECTION A-A"]);
    assert_eq!(section_labels(&drawing, sheet_2), vec!["SECTION B-B"]);
}
