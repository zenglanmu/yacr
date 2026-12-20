//! `DATAEXTRACTION <path.csv>`: the open document's top-level `INSERT` wide
//! table written through the host file channel.
//!
//! The path grammar is quote-aware and the CSV derivation is pure; the command
//! is pinned through the ordinary session funnel with a real file strategy, a
//! failing write and the browser's no-filesystem strategy. The drawing is never
//! modified (no revision, no undo entry) and a refusal writes nothing.

use std::path::{Path, PathBuf};

use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Style,
};
use cad_domain::{
    AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId, EntityId, LayerId,
    ObjectId, Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH, TextAlignV,
    TextLineSpacing, Transform3,
};
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::data_extraction::{
    data_extraction_csv, parse_data_extraction_argument, DATA_EXTRACTION_FIXED_HEADER,
};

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

fn attribute_text() -> AttributeText {
    AttributeText {
        position: cad_domain::Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
        },
        height: 2.5,
        rotation: 0.0,
        style: StyleId(0),
        width_factor: 1.0,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        line_spacing: TextLineSpacing::default(),
        font: None,
        oblique: 0.0,
        backwards: false,
        upside_down: false,
    }
}

fn attribute_value(tag: &str, value: &str) -> AttributeValue {
    AttributeValue {
        tag: tag.into(),
        value: value.into(),
        flags: AttributeFlags::default(),
        text: attribute_text(),
        layer: LayerId(0),
        appearance: Default::default(),
        source_handle: None,
    }
}

fn insert(
    id: u128,
    block: BlockId,
    space: SpaceId,
    layer: LayerId,
    values: &[(&str, &str)],
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: Some(format!("H{id}")),
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Insert {
            block,
            transform: Transform3::identity(),
            attributes: values
                .iter()
                .map(|(tag, value)| attribute_value(tag, value))
                .collect(),
        },
        draw_order: 0,
    }
}

fn line(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: cad_domain::Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    }
}

fn base_builder(id: u128) -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(id));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer 0");
    builder
        .insert_layer(Layer {
            id: LayerId(7),
            name: "TAGS".into(),
            visible: true,
        })
        .expect("layer 7");
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .expect("style");
    builder
}

fn block(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, members: Vec<EntityId>) {
    builder
        .insert_block(BlockDefinition {
            id: BlockId(id),
            entities: members,
            dynamic_visibility: None,
        })
        .expect("block");
    builder
        .set_block_metadata(
            BlockId(id),
            name,
            cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .expect("block metadata");
}

/// Two blocks (TITLE on layer 0 in model space, NOTE on the TAGS layer in a
/// paper layout), a nested INSERT inside a block definition, a LINE and an
/// unregistered block reference on the MISC layer. The nested INSERT and the
/// LINE must not become rows.
fn wide_database() -> DrawingDatabase {
    let mut builder = base_builder(11);
    builder
        .insert_layer(Layer {
            id: LayerId(55),
            name: "MISC".into(),
            visible: true,
        })
        .expect("layer 55");
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .expect("layout 1");
    let nested = insert(
        5,
        BlockId(2),
        SpaceId::Block(BlockId(1)),
        LayerId(0),
        &[("INNER", "x")],
    );
    builder.insert_entity(nested).expect("nested");
    block(&mut builder, 1, "TITLE", vec![EntityId(5)]);
    block(&mut builder, 2, "NOTE", Vec::new());
    builder.insert_entity(line(4)).expect("line");
    builder
        .insert_entity(insert(
            20,
            BlockId(1),
            SpaceId::Model,
            LayerId(0),
            &[("ROOM", "A,101"), ("FLOOR", "2")],
        ))
        .expect("insert 20");
    builder
        .insert_entity(insert(
            21,
            BlockId(1),
            SpaceId::Model,
            LayerId(0),
            &[("ROOM", "a \"quoted\" value")],
        ))
        .expect("insert 21");
    builder
        .insert_entity(insert(
            22,
            BlockId(2),
            SpaceId::Paper(cad_domain::LayoutId(1)),
            LayerId(7),
            &[("room", "B\n2")],
        ))
        .expect("insert 22");
    // Unregistered block: the row keeps its EntityId and leaves Block empty;
    // the Layer cell still comes from the registered MISC layer.
    builder
        .insert_entity(insert(23, BlockId(99), SpaceId::Model, LayerId(55), &[]))
        .expect("insert 23");
    builder.finish().expect("database")
}

fn duplicate_tag_database() -> DrawingDatabase {
    let mut builder = base_builder(12);
    block(&mut builder, 1, "ONE", Vec::new());
    block(&mut builder, 2, "TWO", Vec::new());
    builder
        .insert_entity(insert(
            30,
            BlockId(1),
            SpaceId::Model,
            LayerId(0),
            &[("ROOM", "first")],
        ))
        .expect("insert 30");
    builder
        .insert_entity(insert(
            31,
            BlockId(2),
            SpaceId::Model,
            LayerId(0),
            &[("room", "dup-1"), ("ROOM", "dup-2")],
        ))
        .expect("insert 31");
    builder.finish().expect("database")
}

fn empty_database() -> DrawingDatabase {
    let mut builder = base_builder(13);
    builder.insert_entity(line(40)).expect("line");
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
        "yacr-dataextraction-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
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

fn can_undo(session: &CadSession) -> bool {
    let controller = session.core.controller.borrow();
    controller.application.can_undo(&controller.document_id)
}

#[test]
fn dataextraction_typed_form_admits_quote_aware_csv_paths() {
    assert_eq!(
        normalize_command("DATAEXTRACTION"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::DataExtraction
        ))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"DATAEXTRACTION"));
    assert_eq!(
        typed_command_argument("DATAEXTRACTION a b/c.csv"),
        Some(("DATAEXTRACTION", "a b/c.csv"))
    );
    assert_eq!(
        parse_data_extraction_argument("\"C:\\My Folder\\out.CSV\"").as_deref(),
        Some("C:\\My Folder\\out.CSV")
    );
    assert_eq!(
        parse_data_extraction_argument("  /tmp/a b/out.csv  ").as_deref(),
        Some("/tmp/a b/out.csv")
    );
    assert_eq!(
        parse_data_extraction_argument("a.csv").as_deref(),
        Some("a.csv")
    );
    for refused in [
        "",
        "   ",
        "a.txt",
        "a",
        ".csv",
        "\"a.csv",
        "\"a.csv\" extra",
        "a\"b.csv",
        "\"\"",
        "a.csv\u{0}",
        "a\nb.csv",
    ] {
        assert_eq!(parse_data_extraction_argument(refused), None, "{refused:?}");
    }
    let session = session_without_document(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .data_extraction_argument(text, &format!("DATAEXTRACTION {text}"))
            .unwrap_err();
        assert!(error.contains("dataextraction.path"), "{text:?}: {error}");
    }
}

#[test]
fn dataextraction_writes_the_wide_table_and_never_touches_the_drawing() {
    let dir = temp_dir("wide");
    let path = dir.join("extract.csv");
    let database = wide_database();
    assert_eq!(
        data_extraction_csv(&database).0,
        concat!(
            "EntityId,Block,Layer,ROOM,FLOOR\r\n",
            "20,TITLE,0,\"A,101\",2\r\n",
            "21,TITLE,0,\"a \"\"quoted\"\" value\",\r\n",
            "22,NOTE,TAGS,\"B\n2\",\r\n",
            "23,,MISC,,\r\n",
        ),
        "nested INSERTs and LINEs are not rows; missing values stay empty"
    );
    assert_eq!(DATA_EXTRACTION_FIXED_HEADER, ["EntityId", "Block", "Layer"]);
    let session = session_with_database(database, Rc::new(NativeFiles));
    let before = revision(&session);
    let undo_before = can_undo(&session);
    session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect("the export runs");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(text, data_extraction_csv(&wide_database()).0);
    assert!(text.starts_with("EntityId,Block,Layer,ROOM,FLOOR\r\n"));
    assert!(!text.starts_with('\u{feff}'), "UTF-8 without BOM");
    assert_eq!(revision(&session), before, "no revision bump");
    assert_eq!(can_undo(&session), undo_before, "no undo entry");
}

#[test]
fn dataextraction_merges_tags_case_insensitively_and_keeps_repeated_occurrences() {
    let dir = temp_dir("dup");
    let path = dir.join("dup.csv");
    let session = session_with_database(duplicate_tag_database(), Rc::new(NativeFiles));
    session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect("the export runs");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(
        text,
        concat!(
            "EntityId,Block,Layer,ROOM,ROOM#2\r\n",
            "30,ONE,0,first,\r\n",
            "31,TWO,0,dup-1,dup-2\r\n",
        )
    );
}

#[test]
fn dataextraction_writes_the_header_only_when_no_top_level_insert_exists() {
    let dir = temp_dir("empty");
    let path = dir.join("empty.csv");
    let session = session_with_database(empty_database(), Rc::new(NativeFiles));
    let before = revision(&session);
    session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect("an empty export still writes the header");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(text, "EntityId,Block,Layer\r\n");
    assert_eq!(revision(&session), before, "no revision bump");
    assert!(!can_undo(&session), "no undo entry");
}

#[test]
fn dataextraction_refuses_without_a_document_and_creates_no_file() {
    let dir = temp_dir("no-doc");
    let path = dir.join("extract.csv");
    let session = session_without_document(Rc::new(NativeFiles));
    let error = session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect_err("no document");
    assert!(error.contains("dataextraction.no_document"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn dataextraction_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker");
    let path = dir.join("extract.csv");
    let session = session_with_database(wide_database(), Rc::new(FakeResources));
    let error = session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: data-extraction"),
        "{error}"
    );
    assert!(!path.exists());
}

#[test]
fn dataextraction_reports_a_write_failure_and_leaves_the_existing_file_untouched() {
    let dir = temp_dir("write-failed");
    let path = dir.join("extract.csv");
    std::fs::write(&path, "old").expect("seed file");
    let session = session_with_database(wide_database(), Rc::new(FailingWrite));
    let error = session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect_err("the platform refused the write");
    assert!(error.contains("dataextraction.write_failed"), "{error}");
    assert!(error.contains("disk full"), "{error}");
    assert!(!error.contains("unsupported-runtime"), "{error}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("seed still exists"),
        "old",
        "a failed write leaves the existing file untouched"
    );
}

#[test]
fn dataextraction_is_viewer_legal() {
    let dir = temp_dir("viewer");
    let path = dir.join("extract.csv");
    let session = session_with_database(wide_database(), Rc::new(NativeFiles));
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect("a read-only export is Viewer-legal");
    assert!(path.exists(), "the Viewer export wrote the file");
}
