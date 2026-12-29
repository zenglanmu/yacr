
#[test]
fn psetupin_import_refuses_an_archive_marker_and_unknown_names_without_writing() {
    let files = Rc::new(ymodel_tests::YmodelFiles::default());
    let core = ymodel_tests::core_with(files.clone());
    let (source, source_bytes) = source_snapshot(&["Plot A4"]);
    let source_revision = source.revision;
    install_source(&core, &files, &source);

    // An archive seam that refuses with the future-minor marker: the error keeps
    // the marker and nothing is written.
    core.set_document_archive(Some(Arc::new(FailingArchive {
        marker: cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        detail: "minor 99 is newer than this build",
    })));
    *files.pending_open.borrow_mut() = Some(source_bytes.clone());
    let (id, payload) = import_command(LayoutPayload::PageSetupImport {
        source: "/tmp/future.ymodel".into(),
        names: vec!["Plot A4".into()],
        redefine: false,
    });
    core.command(id, payload).expect("the request is admitted");
    let status = core.page_setups().import.expect("import state");
    let error = status.error.expect("the marker is reported");
    assert!(error.contains("ymodel.unsupported_minor"), "{error}");
    assert!(core.page_setups().setups.is_empty(), "nothing was imported");

    // An unknown source name refuses at merge time, also with no write.
    install_source(&core, &files, &source);
    *files.pending_open.borrow_mut() = Some(source_bytes);
    let (id, payload) = import_command(LayoutPayload::PageSetupImport {
        source: "/tmp/source.ymodel".into(),
        names: vec!["Missing".into()],
        redefine: false,
    });
    core.command(id, payload).expect("the request is admitted");
    let status = core.page_setups().import.expect("import state");
    let error = status.error.expect("the unknown name is reported");
    assert!(error.contains("pagesetupimport.unknown_name"), "{error}");
    assert!(core.page_setups().setups.is_empty());
    let _ = source_revision;
}

#[test]
fn psetupin_cancel_swallows_the_late_source_open_event() {
    let files = Rc::new(ymodel_tests::YmodelFiles::default());
    let core = ymodel_tests::core_with(files.clone());
    let (source, source_bytes) = source_snapshot(&["Plot A4"]);
    install_source(&core, &files, &source);
    let generation = core.controller.borrow().session.generation;

    // Start a read the fake platform does not complete yet.
    let (id, payload) = import_command(LayoutPayload::PageSetupImportList {
        source: "/tmp/source.ymodel".into(),
    });
    core.command(id, payload).expect("the read starts");
    assert!(core.page_setups().import.expect("state").active);
    core.command(CommandId::CancelLoading, CommandPayload::None)
        .expect("CANCEL is admitted");
    let status = core.page_setups().import.expect("state");
    assert!(!status.active, "{status:?}");
    assert!(status
        .error
        .as_deref()
        .is_some_and(|text| text.contains("psetupin.cancelled")));

    // The platform's late delivery must be swallowed, not installed as the open
    // document (the session generation and the current drawing stay untouched).
    *files.pending_open.borrow_mut() = Some(source_bytes);
    core.tick().expect("tick");
    assert_eq!(
        core.controller.borrow().session.generation,
        generation,
        "a cancelled import never opens the source as the document"
    );
    assert_eq!(
        core.page_setups().import.expect("state").source_path,
        None,
        "the cancelled source was not listed"
    );
}
