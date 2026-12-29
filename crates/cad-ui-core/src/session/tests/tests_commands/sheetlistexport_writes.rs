
#[test]
fn sheetlistexport_writes_the_shared_sheet_rows_and_leaves_the_drawing_alone() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_sheets(Rc::new(files));
    let before_revision = revision(&session);
    let before_entities = entity_count(&session);
    let path = PathBuf::from("/tmp/yacr-fixture/sheet-list.csv");
    session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect("the export runs");

    let captured = writes.borrow();
    assert_eq!(captured.len(), 1, "one host file write");
    assert_eq!(captured[0].0, path);
    let written_bytes = captured[0].1.len();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        concat!(
            "SHEET,NAME,ENTITIES,FORMAT\r\n",
            "1,Sheet1,1,\r\n",
            "2,Sheet Two,0,\r\n",
        )
    );
    // The rows are exactly the shared derivation the paper SHEETLIST uses.
    let expected = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("a drawing is open");
        cad_app::sheet_list_rows(drawing.as_ref())
    };
    assert_eq!(expected.len(), 2);
    assert_eq!(expected[0][0], "1");
    assert_eq!(expected[0][1], "Sheet1");
    assert_eq!(expected[0][2], "1");
    assert_eq!(expected[0][3], "");
    assert_eq!(expected[1][1], "Sheet Two");
    drop(captured);

    assert_eq!(revision(&session), before_revision, "no revision bump");
    assert_eq!(
        entity_count(&session),
        before_entities,
        "no entity was added or removed"
    );

    let line = match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => line,
        other => panic!("expected the export status line, got {other:?}"),
    };
    assert!(line.contains(&format!("{written_bytes} bytes")), "{line}");
    assert!(line.contains(&path.display().to_string()), "{line}");
    assert!(
        session
            .snapshot(None, None, 0)
            .command_log
            .iter()
            .any(|entry| entry.command.as_deref() == Some("SHEETLISTEXPORT")),
        "the successful export records its command"
    );
}

#[test]
fn sheetlistexport_refuses_without_layouts() {
    let dir = temp_dir("sheet-empty");
    let path = dir.join("sheets.csv");
    // No open document at all.
    let session = session_with_resources(Rc::new(NativeFiles));
    remove_document(&session);
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect_err("no document");
    assert!(error.contains("sheetlistexport.no_sheets"), "{error}");
    // A document with no paper layout.
    let session = session_with_resources(Rc::new(NativeFiles));
    install_drawing(&session, base_builder().finish().expect("empty drawing"));
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect_err("no layouts");
    assert!(error.contains("sheetlistexport.no_sheets"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn sheetlistexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("sheet-marker");
    let path = dir.join("sheets.csv");
    let session = session_with_sheets(Rc::new(FakeResources));
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: sheetlist-export"),
        "{error}"
    );
    assert!(!path.exists());
}

#[test]
fn sheetlistexport_maps_a_platform_write_failure() {
    let session = session_with_sheets(Rc::new(FailingFiles));
    let error = session
        .command("SHEETLISTEXPORT /tmp/yacr-fixture/sheet-list.csv")
        .expect_err("the platform refused the write");
    assert!(error.contains("sheetlistexport.write_failed"), "{error}");
    assert!(error.contains("disk full"), "{error}");
    assert!(
        !error.contains("unsupported-runtime"),
        "a failed write is not reported as a missing filesystem: {error}"
    );
}

#[test]
fn sheetlistexport_is_work_only() {
    let dir = temp_dir("sheet-viewer");
    let path = dir.join("sheets.CSV");
    let session = session_with_sheets(Rc::new(NativeFiles));
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect_err("Viewer refuses the export");
    assert!(error.contains("PermissionDenied"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");

    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Work)
        .expect("switch back to Work");
    session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect("Work runs the export");
    assert!(path.exists(), "the Work export wrote the file");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert!(text.starts_with("SHEET,NAME,ENTITIES,FORMAT\r\n"), "{text}");
}
