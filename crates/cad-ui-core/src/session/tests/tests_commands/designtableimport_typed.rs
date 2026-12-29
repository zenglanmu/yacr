
/// In-memory user-named file store: exports write into it and imports read it.
#[derive(Clone)]
struct MemoryFiles {
    files: Rc<RefCell<HashMap<PathBuf, Vec<u8>>>>,
}

impl HostResources for MemoryFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        self.files
            .borrow()
            .get(path)
            .map(|bytes| Arc::from(bytes.as_slice()))
            .ok_or_else(|| NamedFileError::Missing("no such file".to_string()))
    }
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        self.files
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }
}

type Store = Rc<RefCell<HashMap<PathBuf, Vec<u8>>>>;

fn store() -> (MemoryFiles, Store) {
    let files: Store = Rc::new(RefCell::new(HashMap::new()));
    (
        MemoryFiles {
            files: files.clone(),
        },
        files,
    )
}

fn put(store: &Store, path: &str, bytes: &[u8]) -> PathBuf {
    let path = PathBuf::from(path);
    store.borrow_mut().insert(path.clone(), bytes.to_vec());
    path
}

fn session_with_resources(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    session_with_platform(host_platform)
}

fn session_with_store(store: Store) -> CadSession {
    session_with_resources(Rc::new(MemoryFiles { files: store }))
}

fn circle(id: u128, radius: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: 0,
    }
}

/// Base rows `r=20`, `q=10`, `w=12.5`; a circle bound to `r`; configuration
/// `large` overrides `r=30` and `w=3`; `small` (description kept) overrides
/// `r=12` and suppresses `q`.
fn design_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(31));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(circle(1, 20.0)).expect("circle");
    let table = ParamTable::from_rows([
        ParamRow::new(ParamSeq(1), "r", ParamKind::Length, Expr::Num(20.0)).expect("r"),
        ParamRow::new(ParamSeq(2), "q", ParamKind::Number, Expr::Num(10.0)).expect("q"),
        ParamRow::new(ParamSeq(3), "w", ParamKind::Length, Expr::Num(12.5)).expect("w"),
    ])
    .expect("table");
    builder.set_parameters(table).expect("parameters");
    let mut configs = ParamConfigTable::new();
    let mut large = ParamConfig::new("large").expect("name");
    large
        .set_override(ParamSeq(1), Expr::Num(30.0))
        .expect("override");
    large
        .set_override(ParamSeq(3), Expr::Num(3.0))
        .expect("override");
    configs.insert(large).expect("config");
    let mut small = ParamConfig::new("small").expect("name");
    small.set_description("small size").expect("description");
    small
        .set_override(ParamSeq(1), Expr::Num(12.0))
        .expect("override");
    small.suppress(ParamSeq(2));
    configs.insert(small).expect("config");
    builder.set_param_configs(configs).expect("configs");
    builder
        .set_param_bindings(
            EntityId(1),
            ParamBindings::from_entries([("radius".to_string(), Expr::Ref(ParamSeq(1)))])
                .expect("bindings"),
        )
        .expect("bindings");
    builder.finish().expect("design database")
}

fn install_drawing(session: &CadSession, drawing: DrawingDatabase) {
    let mut controller = session.core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the session's document")
        .drawing = Arc::new(drawing);
}

fn revision(session: &CadSession) -> Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

fn radius(session: &CadSession) -> f64 {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("drawing");
    match &drawing.entity(EntityId(1)).expect("circle").geometry {
        SemanticGeometry::Circle { radius, .. } => *radius,
        other => panic!("expected a circle, got {other:?}"),
    }
}

fn undo_depth(session: &CadSession) -> usize {
    let controller = session.core.controller.borrow();
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn configs(session: &CadSession) -> ParamConfigTable {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("drawing")
        .param_configs()
        .clone()
}

fn status_line(session: &CadSession) -> String {
    match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => line,
        other => panic!("expected the import status line, got {other:?}"),
    }
}

#[test]
fn designtableimport_typed_form_is_admitted_and_work_only() {
    assert_eq!(
        normalize_command("DESIGNTABLEIMPORT"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::DesignTableImport
        ))
    );
    assert_eq!(
        canonical_command_name("DESIGNTABLEIMPORT"),
        Some("DESIGNTABLEIMPORT")
    );
    assert!(ARGUMENT_SELECTORS.contains(&"DESIGNTABLEIMPORT"));
    assert_eq!(
        typed_command_argument("DESIGNTABLEIMPORT a b/c.csv"),
        Some(("DESIGNTABLEIMPORT", "a b/c.csv"))
    );
    // Import rewrites the configuration table, so it is a Work-only write
    // (unlike the read-only DESIGNTABLEEXPORT).
    assert!(
        CommandId::Extended(cad_app::ExtendedCommandId::DesignTableImport).requires_work_mode()
    );

    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}", "a\nb.csv"] {
        let error = session
            .design_table_import_argument(text, &format!("DESIGNTABLEIMPORT {text}"))
            .unwrap_err();
        assert!(
            error.contains("design-table-import.path"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn designtableimport_applies_cells_and_clears_or_sets_overrides_without_touching_the_base() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    let path = put(
        &store,
        "/tmp/yacr-fixture/import.csv",
        concat!(
            "PARAMETER,large,small,BASE\r\n",
            "r,20,20,20\r\n",
            "q,10,10,10\r\n",
            "w,12.5,5,12.5\r\n",
        )
        .as_bytes(),
    );
    let before = revision(&session);
    let undo_before = undo_depth(&session);

    session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect("the import runs");

    assert_eq!(revision(&session), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&session), undo_before, "no undo step");

    let drawing = session.core.controller.borrow().drawing().expect("drawing");
    for (name, value) in [("r", 20.0), ("q", 10.0), ("w", 12.5)] {
        assert_eq!(
            drawing.parameters().get_by_name(name).expect(name).expr,
            Expr::Num(value),
            "the base row {name} is unchanged"
        );
    }

    let table = drawing.param_configs();
    let large = table.get("large").expect("large");
    assert!(large.overrides.is_empty(), "large r/w cleared to base");
    let small = table.get("small").expect("small");
    assert_eq!(
        small.overrides,
        BTreeMap::from([(ParamSeq(3), Expr::Num(5.0))]),
        "small r cleared, w set"
    );
    assert!(
        small.suppressed.contains(&ParamSeq(2)),
        "q stays suppressed"
    );
    assert_eq!(small.description, "small size", "description kept");
    drop(drawing);

    let list = session.param_list().expect("list");
    let names: Vec<&str> = list
        .configurations
        .iter()
        .map(|config| config.name.as_str())
        .collect();
    assert_eq!(names, ["large", "small"], "existing rows keep their order");
    let row = |name: &str| list.rows.iter().find(|row| row.name == name).expect(name);
    let small_r = row("r")
        .configs
        .iter()
        .find(|cell| cell.name == "small")
        .expect("small cell");
    assert_eq!(small_r.value, 20.0);
    assert_eq!(small_r.status, "inherited", "small r override cleared");
    let small_w = row("w")
        .configs
        .iter()
        .find(|cell| cell.name == "small")
        .expect("small cell");
    assert_eq!(small_w.value, 5.0);
    assert_eq!(small_w.status, "overridden");

    let line = status_line(&session);
    assert!(line.contains("imported 3 parameter row(s)"), "{line}");
    assert!(line.contains("0 new configuration(s)"), "{line}");
    assert!(line.contains(&path.display().to_string()), "{line}");
    assert!(
        session
            .snapshot(None, None, 0)
            .command_log
            .iter()
            .any(|entry| entry.command.as_deref() == Some("DESIGNTABLEIMPORT")),
        "the successful import records its command"
    );
}

#[test]
fn designtableimport_creates_new_configurations_in_table_name_order() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    let path = put(
        &store,
        "/tmp/yacr-fixture/new-config.csv",
        concat!(
            "PARAMETER,medium,large,BASE\r\n",
            "r,25,30,20\r\n",
            "q,10,10,10\r\n",
            "w,12.5,3,12.5\r\n",
        )
        .as_bytes(),
    );
    session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect("the import runs");

    let table = configs(&session);
    // `ParamConfigTable` is a name-keyed BTreeMap, so `param_list` reports the
    // table's **name order**: existing names keep their relative order and the
    // new configuration lands at its sorted position, not at the end.
    let names: Vec<&str> = table.rows().map(|config| config.name.as_str()).collect();
    assert_eq!(names, ["large", "medium", "small"]);
    let medium = table.get("medium").expect("medium exists");
    assert_eq!(medium.parent, None, "new configuration has no parent");
    assert!(medium.description.is_empty());
    assert!(medium.suppressed.is_empty());
    assert_eq!(
        medium.overrides,
        BTreeMap::from([(ParamSeq(1), Expr::Num(25.0))])
    );
    // The existing rows keep their parent/description/suppression/overrides.
    let small = table.get("small").expect("small");
    assert_eq!(small.parent, None);
    assert_eq!(small.description, "small size");
    assert!(small.suppressed.contains(&ParamSeq(2)));
    assert_eq!(
        small.overrides,
        BTreeMap::from([(ParamSeq(1), Expr::Num(12.0))])
    );
    let large = table.get("large").expect("large");
    assert_eq!(
        large.overrides,
        BTreeMap::from([
            (ParamSeq(1), Expr::Num(30.0)),
            (ParamSeq(3), Expr::Num(3.0)),
        ])
    );
    assert!(status_line(&session).contains("1 new configuration(s)"));
}

#[test]
fn designtableimport_reuses_an_existing_configuration_and_keeps_its_parent() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    session
        .command("-PARAMETERS CONFIGNEW branch")
        .expect("create branch");
    session
        .command("-PARAMETERS CONFIGPARENT branch large")
        .expect("link branch under large");
    let path = put(
        &store,
        "/tmp/yacr-fixture/parent.csv",
        "PARAMETER,branch,BASE\r\nr,25,20\r\nq,10,10\r\nw,12.5,12.5\r\n".as_bytes(),
    );
    session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect("the import runs");
    let table = configs(&session);
    let branch = table.get("branch").expect("branch exists");
    assert_eq!(branch.parent.as_deref(), Some("large"), "parent kept");
    assert_eq!(branch.overrides.len(), 1, "only the CSV cell is stored");
    assert_eq!(branch.overrides.get(&ParamSeq(1)), Some(&Expr::Num(25.0)));
    let small = table.get("small").expect("small exists");
    assert_eq!(small.description, "small size");
    assert!(small.suppressed.contains(&ParamSeq(2)));
}

#[test]
fn designtableimport_rederives_the_active_configuration_and_reimport_is_a_noop() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    session
        .command("-PARAMETERS CONFIG small")
        .expect("activate small");
    assert_eq!(radius(&session), 12.0, "small overrides r");
    let path = put(
        &store,
        "/tmp/yacr-fixture/rederive.csv",
        "PARAMETER,small,BASE\r\nr,20,20\r\nq,10,10\r\nw,12.5,12.5\r\n".as_bytes(),
    );
    let before = revision(&session);
    let undo_before = undo_depth(&session);
    session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect("the import runs");
    assert_eq!(
        revision(&session),
        Revision(before.0 + 1),
        "table edit and rederived geometry share one revision"
    );
    assert_eq!(radius(&session), 20.0, "the cleared override re-derives");
    assert_eq!(undo_depth(&session), undo_before, "no undo step");

    let list = session.param_list().expect("list");
    assert_eq!(list.active.as_deref(), Some("small"));
    let row = |name: &str| list.rows.iter().find(|row| row.name == name).expect(name);
    assert_eq!(row("r").value, 20.0);
    assert_eq!(row("r").status, "inherited");
    assert_eq!(row("q").status, "suppressed", "suppression is not touched");
    assert_eq!(row("w").status, "inherited");

    // Re-importing the same CSV changes nothing: no revision, no undo step.
    let before = revision(&session);
    session
        .command(&format!("DESIGNTABLEIMPORT {}", path.display()))
        .expect("the repeated import is a no-op");
    assert_eq!(
        revision(&session),
        before,
        "a no-op import bumps no revision"
    );
    assert_eq!(undo_depth(&session), undo_before);
}
