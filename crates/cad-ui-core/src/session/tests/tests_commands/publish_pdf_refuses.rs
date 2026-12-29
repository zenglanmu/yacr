
#[test]
fn publish_pdf_refuses_a_drawing_with_no_non_empty_paper_layout_and_writes_nothing() {
    let dir = temp_dir("nolayout");
    let path = dir.join("never.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(1),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Empty".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder.insert_entity(model_line(201, 20.0)).unwrap();
    install_drawing(&session, builder.finish().unwrap());
    let error = session
        .command(&format!("PUBLISH PDF {}", path.display()))
        .expect_err("model space and an empty sheet are not pages");
    assert!(error.contains("publish.no_layout"), "{error}");
    assert!(error.contains("Empty"), "{error}");
    assert!(!path.exists(), "a refused publish creates no file");
}

#[test]
fn publish_pdf_refuses_without_a_filesystem_using_the_stable_runtime_marker() {
    let dir = temp_dir("browser");
    let path = dir.join("never.pdf");
    let session = session_with_resources(Rc::new(FakeResources));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    let error = session
        .command(&format!("PUBLISH PDF {} Layout1", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: publish"), "{error}");
    assert!(!path.exists(), "the browser writes nothing");
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);
}

#[test]
fn publish_pdf_write_failure_leaves_no_file_and_the_drawing_unchanged() {
    let dir = temp_dir("writefail");
    let path = dir.join("absent").join("never.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    let error = session
        .command(&format!("PUBLISH PDF {} Layout1", path.display()))
        .expect_err("the parent directory does not exist");
    assert!(error.contains("publish.write_failed"), "{error}");
    assert!(!path.exists());
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);

    let wrong = dir.join("never.txt");
    let error = session
        .command(&format!("PUBLISH PDF {}", wrong.display()))
        .expect_err("not a .pdf path");
    assert!(error.contains("publish.path"), "{error}");
    assert!(!wrong.exists());

    // A failing write strategy leaves an existing target untouched.
    let existing = dir.join("existing.pdf");
    std::fs::write(&existing, b"previous bytes").expect("seed the existing target");
    let refusing = session_with_resources(Rc::new(RefusingFiles));
    install_multi_sheet_drawing(&refusing);
    let error = refusing
        .command(&format!("PUBLISH PDF {} Layout1", existing.display()))
        .expect_err("the write strategy refuses");
    assert!(error.contains("publish.write_failed"), "{error}");
    assert_eq!(
        std::fs::read(&existing).expect("the existing target is readable"),
        b"previous bytes",
        "a failed publish must not replace the existing file"
    );
}

#[test]
fn publish_other_forms_keep_their_named_refusals_and_write_nothing() {
    let dir = temp_dir("otherforms");
    let before: Vec<_> = std::fs::read_dir(&dir)
        .expect("temp dir readable")
        .map(|entry| entry.expect("entry readable").file_name())
        .collect();
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before_revision = drawing_revision(&session);

    let bare = session.command("PUBLISH").unwrap_err();
    assert_eq!(bare, "publish.unsupported: no batch publish model");
    let dash = session.command("-PUBLISH").unwrap_err();
    assert_eq!(dash, "-publish.unsupported: no batch publish model");
    let auto = session.command("AUTOPUBLISH").unwrap_err();
    assert_eq!(auto, "autopublish.unsupported: no automatic publish model");

    for (line, code) in [
        ("PUBLISH DSD out.dsd", "publish.dsd.grammar"),
        (
            "PUBLISH -DSD out.dsd PDF out.pdf",
            "publish.dsd.unsupported",
        ),
        ("PUBLISH BP3 out.bp3", "publish.bp3.unsupported"),
        ("PUBLISH DWF out.dwf", "publish.dwf.unsupported"),
        ("PUBLISH DWFX out.dwfx", "publish.dwf.unsupported"),
        ("PUBLISH MULTIDOC out.pdf", "publish.multidoc.unsupported"),
        (
            "PUBLISH BACKGROUND out.pdf",
            "publish.background.unsupported",
        ),
        ("PUBLISH LOG out.log", "publish.log.unsupported"),
        ("PUBLISH PLOTTER out.pdf", "publish.plotter.unsupported"),
        ("PUBLISH PDF DWF", "publish.dwf.unsupported"),
        (
            "PUBLISH PDF out.pdf -BACKGROUND",
            "publish.background.unsupported",
        ),
        ("PUBLISH PDF out.pdf -LOG", "publish.log.unsupported"),
        ("PUBLISH PDF out.pdf Model", "publish.model_space"),
        (
            "PUBLISH PDF out.pdf Layout1 Layout1",
            "publish.duplicate_layout",
        ),
        ("PUBLISH PDF out.pdf Nope", "publish.unknown_layout"),
        ("PUBLISH PDF out.pdf Empty", "publish.empty_layout"),
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains(code), "{line}: {error}");
    }
    let after: Vec<_> = std::fs::read_dir(&dir)
        .expect("temp dir readable")
        .map(|entry| entry.expect("entry readable").file_name())
        .collect();
    assert_eq!(before, after, "no other publish form created a file");
    assert_eq!(drawing_revision(&session), before_revision);
}
