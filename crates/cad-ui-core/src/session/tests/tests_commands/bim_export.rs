//! `BIMEXPORT <path.csv>`: the open document's BIM component rows written
//! through the host file channel. The CSV is a pure derivation of the same
//! `cad_bim_query` rows the Schedules panel reads (empty filter, every page);
//! the drawing is never modified.

use std::path::{Path, PathBuf};

use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimSource, DbEntity, DbObject,
    DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
use crate::bim::BIM_DEFAULT_LIMIT;

const LEVEL: &str = "level:ifc:doc:L1";
const ELEMENT_TYPE: &str = "type:ifc:doc:T1";
const MATERIAL: &str = "material:ifc:doc:M1";

struct NativeFiles;

impl HostResources for NativeFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        cad_platform::write_named_file(path, bytes)
    }
}

/// A strategy whose write fails with a platform reason (never the no-FS marker).
struct FailingWrite;

impl HostResources for FailingWrite {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn write_named_file(&self, _path: &Path, _bytes: &[u8]) -> Result<(), NamedFileError> {
        Err(NamedFileError::Unreadable("disk full".to_string()))
    }
}

fn line(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    }
}

fn source(id: &str) -> BimSource {
    BimSource {
        connector: "ifc".to_string(),
        document_id: Some("doc".to_string()),
        id: Some(id.to_string()),
        native_id: None,
    }
}

fn element(
    category: Option<&str>,
    name: Option<&str>,
    source_id: &str,
    level: Option<&str>,
    element_type: Option<&str>,
    material: Option<&str>,
) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: name.map(str::to_string),
        source: source(source_id),
        level: level.map(str::to_string),
        element_type: element_type.map(str::to_string),
        material: material.map(str::to_string),
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    definitions
        .insert(BimDefinition::Level {
            id: LEVEL.to_string(),
            name: "Level 1".to_string(),
            elevation: Some(0.0),
            source: source("storey"),
            evidence: BimEvidence::Declared,
        })
        .expect("level definition");
    definitions
        .insert(BimDefinition::Type {
            id: ELEMENT_TYPE.to_string(),
            name: "Wall Type".to_string(),
            class: Some("IfcWallType".to_string()),
            category: Some("IfcWall".to_string()),
            psets: Vec::new(),
            source: source("wall-type"),
            evidence: BimEvidence::Declared,
        })
        .expect("type definition");
    definitions
        .insert(BimDefinition::Material {
            id: MATERIAL.to_string(),
            name: "Masonry".to_string(),
            source: source("masonry"),
            evidence: BimEvidence::Declared,
        })
        .expect("material definition");
    definitions
}

fn base_layer(builder: &mut DrawingDatabaseBuilder) {
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
}

/// A small fixture with:
/// * one wall component whose two geometry rows (ids 1;2) share one source key;
/// * one door with a comma/quote name and no level/type/material;
/// * one slab with the declared level/type/material.
fn bim_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(5));
    builder.set_revision(Revision(9));
    base_layer(&mut builder);
    for id in [1_u128, 2] {
        builder.insert_entity(line(id)).expect("entity");
        builder
            .set_entity_bim(
                EntityId(id),
                element(
                    Some("IfcWall"),
                    Some("Wall A"),
                    "wall-1",
                    Some(LEVEL),
                    Some(ELEMENT_TYPE),
                    Some(MATERIAL),
                ),
            )
            .expect("bim");
    }
    builder.insert_entity(line(3)).expect("entity");
    builder
        .set_entity_bim(
            EntityId(3),
            element(
                Some("IfcDoor"),
                Some("Door \"B1\", 2"),
                "door-1",
                None,
                None,
                None,
            ),
        )
        .expect("bim");
    builder.insert_entity(line(4)).expect("entity");
    builder
        .set_entity_bim(
            EntityId(4),
            element(
                Some("IfcSlab"),
                Some("Slab"),
                "slab-1",
                Some(LEVEL),
                Some(ELEMENT_TYPE),
                Some(MATERIAL),
            ),
        )
        .expect("bim");
    builder
        .set_bim_definitions(definitions())
        .expect("definitions");
    builder.finish().expect("database")
}

/// `count` distinct wall components, enough to span several query pages.
fn many_wall_database(count: usize) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(6));
    builder.set_revision(Revision(1));
    base_layer(&mut builder);
    for index in 0..count {
        let id = index as u128 + 1;
        builder.insert_entity(line(id)).expect("entity");
        let name = format!("Wall {index:03}");
        let source_id = format!("wall-{index}");
        builder
            .set_entity_bim(
                EntityId(id),
                element(
                    Some("IfcWall"),
                    Some(name.as_str()),
                    source_id.as_str(),
                    None,
                    None,
                    None,
                ),
            )
            .expect("bim");
    }
    builder.finish().expect("database")
}

fn empty_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder.set_revision(Revision(1));
    base_layer(&mut builder);
    builder.finish().expect("database")
}

fn session_with_database(
    database: DrawingDatabase,
    resources: Rc<dyn HostResources>,
) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    let session = session_with_platform(host_platform);
    {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = Arc::new(database);
    }
    session
}

fn session_without_document(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_options = options();
    host_options.document_at_start = StartDocument::Empty;
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    CadSession::new(host_options, host_platform, RenderSessionHandle::default())
        .expect("empty session builds")
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-bimexport-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn revision(session: &CadSession) -> cad_domain::Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

#[test]
fn bimexport_typed_form_admits_csv_paths() {
    assert_eq!(
        normalize_command("BIMEXPORT"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::BimExport))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"BIMEXPORT"));
    assert_eq!(
        typed_command_argument("BIMEXPORT a b/c.csv"),
        Some(("BIMEXPORT", "a b/c.csv"))
    );
    let session = session_without_document(Rc::new(NativeFiles));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .bim_export_argument(text, &format!("BIMEXPORT {text}"))
            .unwrap_err();
        assert!(error.contains("bimexport.path"), "{text:?}: {error}");
    }
}

#[test]
fn bimexport_writes_every_bim_component_with_fixed_columns() {
    let dir = temp_dir("ok");
    let path = dir.join("schedule.csv");
    let session = session_with_database(bim_database(), Rc::new(NativeFiles));
    let before = revision(&session);
    session
        .command(&format!("BIMEXPORT {}", path.display()))
        .expect("the export runs");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(
        text,
        concat!(
            "Category,Name,Level,Type,Material,EntityIds\r\n",
            "IfcDoor,\"Door \"\"B1\"\", 2\",,,,3\r\n",
            "IfcSlab,Slab,Level 1,Wall Type,Masonry,4\r\n",
            "IfcWall,Wall A,Level 1,Wall Type,Masonry,1;2\r\n",
        )
    );
    assert_eq!(revision(&session), before, "no revision bump");
}

#[test]
fn bimexport_pages_until_the_total_without_truncating() {
    let count = BIM_DEFAULT_LIMIT + 3;
    let dir = temp_dir("pages");
    let path = dir.join("many.csv");
    let session = session_with_database(many_wall_database(count), Rc::new(NativeFiles));
    session
        .command(&format!("BIMEXPORT {}", path.display()))
        .expect("the export runs");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    let body = text.strip_suffix("\r\n").expect("records end with CRLF");
    let records: Vec<&str> = body.split("\r\n").collect();
    assert_eq!(records.len(), count + 1, "header plus every component");
    assert_eq!(records[0], "Category,Name,Level,Type,Material,EntityIds");
    assert_eq!(records[1], "IfcWall,Wall 000,,,,1");
    assert_eq!(records[count], "IfcWall,Wall 102,,,,103");
}

#[test]
fn bimexport_writes_the_header_only_for_a_document_without_bim_components() {
    let dir = temp_dir("empty");
    let path = dir.join("empty.csv");
    let session = session_with_database(empty_database(), Rc::new(NativeFiles));
    let before = revision(&session);
    session
        .command(&format!("BIMEXPORT {}", path.display()))
        .expect("an empty BIM export still writes the header");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(text, "Category,Name,Level,Type,Material,EntityIds\r\n");
    assert_eq!(revision(&session), before, "no revision bump");
}

#[test]
fn bimexport_refuses_without_a_document() {
    let dir = temp_dir("no-doc");
    let path = dir.join("schedule.csv");
    let session = session_without_document(Rc::new(NativeFiles));
    let error = session
        .command(&format!("BIMEXPORT {}", path.display()))
        .expect_err("no document");
    assert!(error.contains("bimexport.no_document"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn bimexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker");
    let path = dir.join("schedule.csv");
    let session = session_with_database(bim_database(), Rc::new(FakeResources));
    let error = session
        .command(&format!("BIMEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: bim-export"), "{error}");
    assert!(!path.exists());
}

#[test]
fn bimexport_reports_a_write_failure_and_creates_no_file() {
    let dir = temp_dir("write-failed");
    let path = dir.join("schedule.csv");
    let session = session_with_database(bim_database(), Rc::new(FailingWrite));
    let error = session
        .command(&format!("BIMEXPORT {}", path.display()))
        .expect_err("the platform refused the write");
    assert!(error.contains("bimexport.write_failed"), "{error}");
    assert!(error.contains("disk full"), "{error}");
    let expected_path = path.display().to_string();
    assert!(error.contains(expected_path.as_str()), "{error}");
    assert!(!error.contains("unsupported-runtime"), "{error}");
    assert!(!path.exists());
}
