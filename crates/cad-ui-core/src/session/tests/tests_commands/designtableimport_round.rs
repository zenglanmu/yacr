
#[test]
fn designtableimport_round_trips_the_export_and_reimports_to_the_same_table() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    let original = configs(&session);
    let exported = "/tmp/yacr-fixture/round-trip.csv";
    session
        .command(&format!("DESIGNTABLEEXPORT {exported}"))
        .expect("the export runs");
    assert!(
        store.borrow().contains_key(&PathBuf::from(exported)),
        "the export wrote the store"
    );

    // Move both configurations away from the exported table.
    session
        .command("-PARAMETERS CONFIGSET large r 99")
        .expect("mutate large");
    session
        .command("-PARAMETERS CONFIGUNSET small r")
        .expect("clear small r");
    assert_ne!(configs(&session), original);

    session
        .command(&format!("DESIGNTABLEIMPORT {exported}"))
        .expect("the import restores the exported table");
    assert_eq!(configs(&session), original, "the table round-trips");

    // Importing a new configuration and clearing one override, then exporting
    // again, matches the imported table in the table's name order.
    let second = put(
        &store,
        "/tmp/yacr-fixture/second.csv",
        concat!(
            "PARAMETER,small,medium,BASE\r\n",
            "r,20,21,20\r\n",
            "q,10,10,10\r\n",
            "w,12.5,9,12.5\r\n",
        )
        .as_bytes(),
    );
    session
        .command(&format!("DESIGNTABLEIMPORT {}", second.display()))
        .expect("second import");
    let reexported = "/tmp/yacr-fixture/reexport.csv";
    session
        .command(&format!("DESIGNTABLEEXPORT {reexported}"))
        .expect("second export");
    let text = String::from_utf8(
        store
            .borrow()
            .get(&PathBuf::from(reexported))
            .expect("reexported bytes")
            .clone(),
    )
    .expect("UTF-8");
    assert_eq!(
        text,
        concat!(
            "PARAMETER,large,medium,small,BASE\r\n",
            "r,30,21,20,20\r\n",
            "q,10,10,10,10\r\n",
            "w,3,9,12.5,12.5\r\n",
        ),
        "columns follow `param_list.configurations` (table name order)"
    );
}

#[test]
fn designtableimport_round_trips_an_export_under_an_active_configuration() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    session
        .command("-PARAMETERS CONFIG small")
        .expect("activate small");
    assert_eq!(
        radius(&session),
        12.0,
        "small overrides the bound base parameter r"
    );

    let exported = "/tmp/yacr-fixture/active-round-trip.csv";
    session
        .command(&format!("DESIGNTABLEEXPORT {exported}"))
        .expect("the export runs");
    let text = String::from_utf8(
        store
            .borrow()
            .get(&PathBuf::from(exported))
            .expect("exported bytes")
            .clone(),
    )
    .expect("UTF-8");
    assert_eq!(
        text,
        concat!(
            "PARAMETER,large,small,BASE\r\n",
            "r,30,12,20\r\n",
            "q,10,10,10\r\n",
            "w,3,12.5,12.5\r\n",
        ),
        "BASE is the base-table value (r=20), not the active effective value (r=12); \
         the suppressed q cell still reports its base fallback"
    );

    // The export must import into the same document while `small` stays active.
    // Before the base column fix, DESIGNTABLEEXPORT wrote r's active value 12 as
    // BASE and this import was refused with `design-table-import.base`.
    let original = configs(&session);
    let before = revision(&session);
    session
        .command(&format!("DESIGNTABLEIMPORT {exported}"))
        .expect("the document imports its own export");
    assert_eq!(configs(&session), original, "an identical table is a no-op");
    assert_eq!(
        revision(&session),
        before,
        "the no-op import bumps no revision"
    );
    assert_eq!(radius(&session), 12.0, "the active geometry is unchanged");

    // Editing the active configuration's cell and re-importing keeps the base
    // value intact and updates the active effective value.
    let edited = put(
        &store,
        "/tmp/yacr-fixture/active-edited.csv",
        concat!(
            "PARAMETER,large,small,BASE\r\n",
            "r,30,15,20\r\n",
            "q,10,10,10\r\n",
            "w,3,12.5,12.5\r\n",
        )
        .as_bytes(),
    );
    session
        .command(&format!("DESIGNTABLEIMPORT {}", edited.display()))
        .expect("the edited table imports");
    assert_eq!(
        radius(&session),
        15.0,
        "the active override re-derives in the same import"
    );
    {
        let drawing = session.core.controller.borrow();
        let drawing = drawing.drawing().expect("drawing");
        assert_eq!(
            drawing.parameters().get_by_name("r").expect("r").expr,
            Expr::Num(20.0),
            "the base table is never written"
        );
    }
    let list = session.param_list().expect("list");
    let r = list.rows.iter().find(|row| row.name == "r").expect("r row");
    assert_eq!(
        (r.base, r.value),
        (20.0, 15.0),
        "base stays 20 while the active effective value becomes 15"
    );

    let reexported = "/tmp/yacr-fixture/active-reexported.csv";
    session
        .command(&format!("DESIGNTABLEEXPORT {reexported}"))
        .expect("the re-export runs");
    let text = String::from_utf8(
        store
            .borrow()
            .get(&PathBuf::from(reexported))
            .expect("reexported bytes")
            .clone(),
    )
    .expect("UTF-8");
    assert_eq!(
        text,
        concat!(
            "PARAMETER,large,small,BASE\r\n",
            "r,30,15,20\r\n",
            "q,10,10,10\r\n",
            "w,3,12.5,12.5\r\n",
        ),
        "the re-export keeps BASE at the parameter base value"
    );
}

#[test]
fn designtableimport_refuses_semantic_errors_with_zero_writes() {
    let cases = [
        (
            "unknown parameter",
            "PARAMETER,large,BASE\r\nnope,10,20\r\n",
            "design-table-import.unknown_parameter",
        ),
        (
            "duplicate parameter",
            "PARAMETER,large,BASE\r\nr,20,20\r\nr,30,20\r\n",
            "design-table-import.duplicate_parameter",
        ),
        (
            "base mismatch",
            "PARAMETER,large,BASE\r\nr,20,19\r\n",
            "design-table-import.base",
        ),
        (
            "wrong field count",
            "PARAMETER,large,BASE\r\nr,20\r\n",
            "design-table-import.csv",
        ),
        (
            "non-numeric value",
            "PARAMETER,large,BASE\r\nr,abc,20\r\n",
            "design-table-import.csv",
        ),
        (
            "duplicate configuration column",
            "PARAMETER,large,large,BASE\r\nr,20,20,20\r\n",
            "design-table-import.header",
        ),
        (
            "unterminated quote",
            "PARAMETER,\"large,BASE\r\nr,20,20\r\n",
            "design-table-import.csv",
        ),
        ("empty file", "", "design-table-import.csv"),
    ];
    for (label, csv, code) in cases {
        let (files, store) = store();
        let session = session_with_resources(Rc::new(files));
        install_drawing(&session, design_database());
        let path = put(&store, "/tmp/yacr-fixture/bad.csv", csv.as_bytes());
        let before_configs = configs(&session);
        let before_revision = revision(&session);
        let before_undo = undo_depth(&session);
        let error = session
            .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
            .expect_err(label);
        assert!(error.contains(code), "{label}: {error}");
        assert_eq!(configs(&session), before_configs, "{label}: zero writes");
        assert_eq!(revision(&session), before_revision, "{label}: no revision");
        assert_eq!(undo_depth(&session), before_undo, "{label}: no undo");
    }

    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    let csv = format!("PARAMETER,{},BASE\r\nr,20,20\r\n", "x".repeat(129));
    let path = put(&store, "/tmp/yacr-fixture/long-name.csv", csv.as_bytes());
    let before = configs(&session);
    let error = session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect_err("invalid configuration name");
    assert!(error.contains("design-table-import.config_name"), "{error}");
    assert_eq!(configs(&session), before);
}

#[test]
fn designtableimport_refuses_an_unknown_parameter_after_a_valid_row_atomically() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    let path = put(
        &store,
        "/tmp/yacr-fixture/atomic.csv",
        "PARAMETER,small,BASE\r\nr,20,20\r\nnope,1,20\r\n".as_bytes(),
    );
    let before = configs(&session);
    let before_revision = revision(&session);
    let error = session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect_err("the second row is unknown");
    assert!(
        error.contains("design-table-import.unknown_parameter"),
        "{error}"
    );
    assert_eq!(
        configs(&session),
        before,
        "the valid first row is not committed either"
    );
    assert_eq!(revision(&session), before_revision);
}

#[test]
fn designtableimport_refuses_a_missing_file_and_a_carrier_without_a_filesystem() {
    let (_, files) = store();
    let session = session_with_store(files);
    install_drawing(&session, design_database());
    let error = session
        .command("DESIGNTABLEIMPORT /tmp/yacr-fixture/missing.csv")
        .expect_err("missing file");
    assert!(error.contains("design-table-import.read"), "{error}");
    assert!(error.contains("cannot read"), "{error}");

    let session = session_with_resources(Rc::new(FakeResources));
    install_drawing(&session, design_database());
    let error = session
        .command("DESIGNTABLEIMPORT /tmp/yacr-fixture/no-filesystem.csv")
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: design-table-import"),
        "{error}"
    );
}

#[test]
fn designtableimport_refuses_the_configuration_budget() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(32));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    let table = ParamTable::from_rows([ParamRow::new(
        ParamSeq(1),
        "r",
        ParamKind::Length,
        Expr::Num(20.0),
    )
    .expect("r")])
    .expect("table");
    builder.set_parameters(table).expect("parameters");
    let mut capped = ParamConfigTable::new();
    let names: Vec<String> = (0..PARAM_MAX_CONFIGS)
        .map(|index| format!("c{index:04}"))
        .collect();
    for name in &names {
        capped
            .insert(ParamConfig::new(name.clone()).expect("name"))
            .expect("config");
    }
    builder.set_param_configs(capped).expect("configs");
    let drawing = builder.finish().expect("cap database");

    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, drawing);
    let mut header = String::from("PARAMETER");
    for name in &names {
        header.push(',');
        header.push_str(name);
    }
    header.push_str(",overflow,BASE\r\nr");
    for _ in &names {
        header.push_str(",20");
    }
    header.push_str(",20,20\r\n");
    let path = put(&store, "/tmp/yacr-fixture/cap.csv", header.as_bytes());
    let before = configs(&session);
    let before_revision = revision(&session);
    let error = session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect_err("over the configuration budget");
    assert!(error.contains("design-table-import.config_cap"), "{error}");
    assert_eq!(configs(&session), before);
    assert_eq!(revision(&session), before_revision);
}

#[test]
fn designtableimport_is_refused_in_viewer_mode() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    let path = put(
        &store,
        "/tmp/yacr-fixture/viewer.csv",
        "PARAMETER,small,BASE\r\nr,20,20\r\n".as_bytes(),
    );
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let before = configs(&session);
    let error = session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect_err("Viewer mode refuses the configuration write");
    assert!(error.contains("PermissionDenied"), "{error}");
    assert_eq!(configs(&session), before);
}
