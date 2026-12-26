//! `DESIGNTABLEIMPORT <path.csv>`: the inverse of the design-table CSV export.
//! The session owns the path grammar, the host file read and the RFC 4180
//! syntax; the application owns the document semantics and the atomic
//! configuration-table write.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, PARAM_MAX_CONFIGS,
};
use cad_domain::param::{
    Expr, ParamBindings, ParamConfig, ParamConfigTable, ParamKind, ParamRow, ParamSeq, ParamTable,
};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;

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
