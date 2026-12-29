
#[test]
fn a_lock_rotation_mate_on_faces_is_refused_by_name() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[(100, "brep:face:0/1"), (101, "brep:face:0/0")]);
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::LockRotation,
            value: None,
        }),
    )
    .expect_err("a face lock-rotation must be refused");
    let text = format!("{error}");
    assert!(
        text.contains("assembly.mate.lockrotation_origin_only"),
        "{text}"
    );
    assert!(controller.session.assembly_mates.is_empty());
}
