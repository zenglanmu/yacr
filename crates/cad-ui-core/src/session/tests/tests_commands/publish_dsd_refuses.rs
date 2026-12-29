
#[test]
fn publish_dsd_refuses_when_the_open_document_cannot_be_confirmed() {
    let dir = temp_dir("unconfirmed");
    let dwg = dir.join("plan.dwg");
    let other = dir.join("other.dwg");
    let dwg_text = dwg.to_string_lossy().into_owned();
    let other_text = other.to_string_lossy().into_owned();
    let pdf = dir.join("never.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);

    // 1. No opened source target (blank/new-style document).
    let dsd = write_dsd(
        &dir,
        "no-source.dsd",
        &dsd_text(&[simple_sheet("A", &dwg_text, "Layout1")], &[]),
    );
    let error = session
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            dsd.display(),
            pdf.display()
        ))
        .expect_err("no confirmed source refuses");
    assert!(
        error.contains("publish.dsd.document_unconfirmed"),
        "{error}"
    );
    assert!(!pdf.exists());

    // 2. The open source is not a .dwg (a native archive/document).
    let ymodel = dir.join("plan.ymodel");
    session
        .core
        .set_opened_source_target(Some(FileTarget::from_path(&ymodel.to_string_lossy())));
    let error = session
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            dsd.display(),
            pdf.display()
        ))
        .expect_err("a non-DWG source refuses");
    assert!(
        error.contains("publish.dsd.document_unconfirmed"),
        "{error}"
    );

    // 3. An opaque non-path handle (browser/SAF) is not a confirmed path.
    session.core.set_opened_source_target(Some(FileTarget {
        display_name: "plan.dwg".into(),
        opaque: "content://documents/plan.dwg".into(),
    }));
    let error = session
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            dsd.display(),
            pdf.display()
        ))
        .expect_err("a URI handle refuses");
    assert!(
        error.contains("publish.dsd.document_unconfirmed"),
        "{error}"
    );

    // 4. A DSD sheet naming a different DWG is an explicit foreign refusal.
    set_open_dwg(&session, &dwg);
    let foreign = write_dsd(
        &dir,
        "foreign.dsd",
        &dsd_text(
            &[
                simple_sheet("A", &dwg_text, "Layout1"),
                simple_sheet("B", &other_text, "Layout2"),
            ],
            &[],
        ),
    );
    let error = session
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            foreign.display(),
            pdf.display()
        ))
        .expect_err("a foreign DWG refuses");
    assert!(error.contains("publish.dsd.foreign_dwg"), "{error}");

    // 5. An OriginalSheetPath that does not confirm the open document refuses.
    let mismatch = write_dsd(
        &dir,
        "original.dsd",
        &dsd_text(
            &[SheetSpec {
                name: "A",
                dwg: &dwg_text,
                layout: "Layout1",
                setup: Some(""),
                has_3ddwf: Some("0"),
                original: Some(&other_text),
            }],
            &[],
        ),
    );
    let error = session
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            mismatch.display(),
            pdf.display()
        ))
        .expect_err("a mismatched OriginalSheetPath refuses");
    assert!(
        error.contains("publish.dsd.document_unconfirmed"),
        "{error}"
    );

    // 6. A relative DWG value is never guessed against the open path.
    let relative = write_dsd(
        &dir,
        "relative.dsd",
        &dsd_text(&[simple_sheet("A", "plan.dwg", "Layout1")], &[]),
    );
    let error = session
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            relative.display(),
            pdf.display()
        ))
        .expect_err("a relative DWG refuses");
    assert!(
        error.contains("publish.dsd.document_unconfirmed"),
        "{error}"
    );

    assert!(!pdf.exists(), "no refusal wrote a PDF");
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);
}

#[test]
fn publish_dsd_refuses_setup_3ddwf_and_bad_layouts_before_writing() {
    let dir = temp_dir("refusals");
    let dwg = dir.join("plan.dwg");
    let dwg_text = dwg.to_string_lossy().into_owned();
    let pdf = dir.join("never.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    set_open_dwg(&session, &dwg);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);

    let cases: Vec<(String, &str)> = vec![
        (
            dsd_text(
                &[SheetSpec {
                    name: "A",
                    dwg: &dwg_text,
                    layout: "Layout1",
                    setup: Some("Monochrome"),
                    has_3ddwf: Some("0"),
                    original: None,
                }],
                &[],
            ),
            "publish.dsd.setup_unsupported",
        ),
        (
            dsd_text(
                &[SheetSpec {
                    name: "A",
                    dwg: &dwg_text,
                    layout: "Layout1",
                    setup: Some(""),
                    has_3ddwf: Some("1"),
                    original: None,
                }],
                &[],
            ),
            "publish.dsd.3ddwf_unsupported",
        ),
        (
            dsd_text(
                &[simple_sheet("A", &dwg_text, "Layout1")],
                &[("3DDWFOptions", "1 0")],
            ),
            "publish.dsd.3ddwf_unsupported",
        ),
        (
            dsd_text(&[simple_sheet("A", &dwg_text, "Nope")], &[]),
            "publish.dsd.missing_layout",
        ),
        (
            dsd_text(&[simple_sheet("A", &dwg_text, "Empty")], &[]),
            "publish.dsd.empty_layout",
        ),
        (
            dsd_text(&[simple_sheet("A", &dwg_text, "Model")], &[]),
            "publish.dsd.model_space",
        ),
        (
            dsd_text(
                &[
                    simple_sheet("A", &dwg_text, "Layout1"),
                    simple_sheet("B", &dwg_text, "Layout1"),
                ],
                &[],
            ),
            "publish.dsd.duplicate_layout",
        ),
        (
            // Two case-insensitively equal sheet sections are duplicate sections.
            "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:A]\nDWG=/x.dwg\nLayout=Layout1\n[DWF6Sheet:A]\nDWG=/x.dwg\nLayout=Layout2\n"
                .to_string(),
            "publish.dsd.duplicate_section",
        ),
        (
            format!(
                "{}{}",
                dsd_text(&[simple_sheet("A", &dwg_text, "Layout1")], &[]),
                "Broken\n"
            ),
            "publish.dsd.malformed",
        ),
        (
            "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n[Target]\nType=2\n".to_string(),
            "publish.dsd.no_sheets",
        ),
    ];
    for (index, (text, code)) in cases.iter().enumerate() {
        let dsd = write_dsd(&dir, &format!("case-{index}.dsd"), text);
        let error = session
            .command(&format!(
                "PUBLISH DSD {} PDF {}",
                dsd.display(),
                pdf.display()
            ))
            .expect_err(code);
        assert!(error.contains(*code), "case {index}: {error}");
        assert!(!pdf.exists(), "case {index} wrote no PDF");
    }
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);
}

#[test]
fn publish_dsd_reports_host_refusals_and_grammar_errors_without_writing() {
    let dir = temp_dir("host");
    let dwg = dir.join("plan.dwg");
    let dwg_text = dwg.to_string_lossy().into_owned();
    let dsd = write_dsd(
        &dir,
        "list.dsd",
        &dsd_text(&[simple_sheet("A", &dwg_text, "Layout1")], &[]),
    );
    let pdf = dir.join("out.pdf");

    // No filesystem for user-named reads: the host marker, never a fake success.
    let no_files = session_with_resources(Rc::new(FakeResources));
    install_multi_sheet_drawing(&no_files);
    set_open_dwg(&no_files, &dwg);
    let error = no_files
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            dsd.display(),
            pdf.display()
        ))
        .expect_err("no filesystem refuses");
    assert!(error.contains("unsupported-runtime: publish"), "{error}");
    assert!(!pdf.exists());

    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    set_open_dwg(&session, &dwg);

    // Missing DSD file.
    let missing = dir.join("missing.dsd");
    let error = session
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            missing.display(),
            pdf.display()
        ))
        .expect_err("missing sheet list refuses");
    assert!(error.contains("publish.dsd.not_found"), "{error}");
    assert!(!pdf.exists());

    // Unreadable DSD file (host reports permission denied).
    let unreadable = session_with_resources(Rc::new(UnreadableDsnFiles));
    install_multi_sheet_drawing(&unreadable);
    set_open_dwg(&unreadable, &dwg);
    let error = unreadable
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            dsd.display(),
            pdf.display()
        ))
        .expect_err("unreadable sheet list refuses");
    assert!(error.contains("publish.dsd.unreadable"), "{error}");

    // A failing write leaves an existing target untouched.
    let existing = dir.join("existing.pdf");
    std::fs::write(&existing, b"previous bytes").expect("seed the existing target");
    let refusing = session_with_resources(Rc::new(RefusingWriteFiles));
    install_multi_sheet_drawing(&refusing);
    set_open_dwg(&refusing, &dwg);
    let error = refusing
        .command(&format!(
            "PUBLISH DSD {} PDF {}",
            dsd.display(),
            existing.display()
        ))
        .expect_err("the write strategy refuses");
    assert!(error.contains("publish.write_failed"), "{error}");
    assert_eq!(
        std::fs::read(&existing).expect("the existing target is readable"),
        b"previous bytes",
        "a failed publish must not replace the existing file"
    );

    // Grammar/path refusals happen before any read or write.
    let never = dir.join("never.pdf");
    for (line, code) in [
        ("PUBLISH DSD", "publish.dsd.grammar"),
        ("PUBLISH DSD out.dsd", "publish.dsd.grammar"),
        ("PUBLISH DSD out.dsd PDF", "publish.dsd.grammar"),
        ("PUBLISH DSD out.dsd DWF out.dwf", "publish.dwf.unsupported"),
        ("PUBLISH DSD out.dsd BMP out.bmp", "publish.dsd.grammar"),
        (
            "PUBLISH DSD out.dsd PDF out.pdf extra",
            "publish.dsd.grammar",
        ),
        ("PUBLISH DSD out.dsd PDF out.txt", "publish.path"),
        ("PUBLISH DSD out.txt PDF out.pdf", "publish.dsd.path"),
        ("PUBLISH DSD out.bp3 PDF out.pdf", "publish.bp3.unsupported"),
        (
            "PUBLISH DSD out.dsd PDF out.pdf -LOG",
            "publish.log.unsupported",
        ),
        (
            "PUBLISH -DSD out.dsd PDF out.pdf",
            "publish.dsd.unsupported",
        ),
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains(code), "{line}: {error}");
    }
    assert!(!never.exists());
}
