//! `ATTOUT <path.csv>` / `ATTIN <path.csv>`: the host file half of the
//! block-attribute family (ADR-0055).
//!
//! The CSV helpers are pure, so they are pinned directly. The two commands are
//! pinned through the ordinary session funnel with a real file strategy and
//! with the browser's no-filesystem strategy, exactly like `TABLEEXPORT`:
//!
//! * `ATTOUT` is a read-only export (Viewer-legal, no revision/undo);
//! * `ATTIN` validates the whole file before writing and applies all rows as
//!   one transaction/one undo step;
//! * a refusal writes neither the drawing nor the file.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

use std::path::{Path, PathBuf};

use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Style};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    InstancePath, LayerId, ObjectId, Revision, SelectionRef, SemanticGeometry, SpaceId, StyleId,
    TextAlignH, TextAlignV, TextLineSpacing, Transform3,
};
use cad_host::HostResources;
use cad_platform::NamedFileError;

use crate::session::commands::{
    parse_attribute_csv, write_attribute_csv, AttributeCsvError, AttributeCsvRow, ATTIN_SELECTOR,
    ATTOUT_SELECTOR, ATTRIBUTE_CSV_HEADER,
};

// ---------------------------------------------------------------------------
// CSV grammar.
// ---------------------------------------------------------------------------

fn row(block: &str, entity: u128, tag: &str, value: &str) -> AttributeCsvRow {
    AttributeCsvRow {
        block: block.into(),
        entity,
        tag: tag.into(),
        value: value.into(),
    }
}

#[test]
fn attin_csv_quotes_fields_and_round_trips_through_the_writer() {
    let rows = vec![
        row("TITLE", 42, "ROOM", "A,101"),
        row("TITLE", 42, "NOTE", "a \"quoted\" value"),
        row("TITLE", 43, "MULTI", "line one\r\nline two"),
    ];
    let text = write_attribute_csv(&rows);
    assert!(text.starts_with("block,entity,tag,value\r\n"), "{text}");
    assert!(text.contains("\"A,101\""), "{text}");
    assert!(text.contains("\"a \"\"quoted\"\" value\""), "{text}");
    assert!(text.ends_with("\r\n"), "every record ends in CRLF");
    assert_eq!(parse_attribute_csv(&text).expect("round trip"), rows);
}

#[test]
fn attin_csv_refuses_a_bad_header_a_bad_row_and_a_duplicate() {
    assert_eq!(
        parse_attribute_csv("").expect_err("empty"),
        AttributeCsvError::Empty
    );
    assert_eq!(
        parse_attribute_csv("Block,Entity,Tag,Value\r\nTITLE,1,ROOM,A\r\n")
            .expect_err("header is exact"),
        AttributeCsvError::Header
    );
    assert!(matches!(
        parse_attribute_csv("block,entity,tag,value\r\nTITLE,1,ROOM\r\n")
            .expect_err("three fields"),
        AttributeCsvError::Row { record: 2, .. }
    ));
    assert!(matches!(
        parse_attribute_csv("block,entity,tag,value\r\nTITLE,x,ROOM,A\r\n")
            .expect_err("entity is decimal"),
        AttributeCsvError::Row { record: 2, .. }
    ));
    assert_eq!(
        parse_attribute_csv("block,entity,tag,value\r\nTITLE,1,room,A\r\nTITLE,1,ROOM,B\r\n")
            .expect_err("duplicate is case-insensitive"),
        AttributeCsvError::Duplicate {
            entity: 1,
            tag: "ROOM".into()
        }
    );
    assert_eq!(
        parse_attribute_csv("block,entity,tag,value\r\n").expect_err("header only"),
        AttributeCsvError::Empty
    );
    assert_eq!(ATTRIBUTE_CSV_HEADER, ["block", "entity", "tag", "value"]);
}

// ---------------------------------------------------------------------------
// Fixture: one block with two attribute definitions and N INSERTs.
// ---------------------------------------------------------------------------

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

fn definition_geometry(tag: &str, order: u32) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: tag.into(),
        prompt: format!("{tag}?"),
        default_value: String::new(),
        flags: AttributeFlags::default(),
        order,
        text: attribute_text(),
        source_handle: None,
    }))
}

fn entity(id: u128, space: SpaceId, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: match &geometry {
                SemanticGeometry::AttributeDefinition(_) => "AcDbAttributeDefinition",
                SemanticGeometry::Insert { .. } => "AcDbBlockReference",
                _ => "AcDbLine",
            }
            .into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: 0,
    }
}

/// A session whose drawing holds block `TITLE` (members: one LINE, two ATTDEFs)
/// and one model-space INSERT per value list.
fn session_with_inserts(
    resources: Rc<dyn HostResources>,
    inserts: &[Vec<(&str, &str)>],
) -> (CadSession, Vec<EntityId>) {
    let block = BlockId(1);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    let mut members = Vec::new();
    let mut next = 10u128;
    let line = entity(
        next,
        SpaceId::Block(block),
        SemanticGeometry::Line {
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
    );
    builder.insert_entity(line).unwrap();
    members.push(EntityId(next));
    next += 1;
    for (order, tag) in ["ROOM", "FLOOR"].into_iter().enumerate() {
        let member = entity(
            next,
            SpaceId::Block(block),
            definition_geometry(tag, order as u32),
        );
        builder.insert_entity(member).unwrap();
        members.push(EntityId(next));
        next += 1;
    }
    builder
        .insert_block(BlockDefinition {
            id: block,
            entities: members,
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(
            block,
            "TITLE",
            cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    let mut ids = Vec::new();
    for values in inserts {
        let attributes = values
            .iter()
            .map(|(tag, value)| attribute_value(tag, value))
            .collect();
        let insert = entity(
            next,
            SpaceId::Model,
            SemanticGeometry::Insert {
                block,
                transform: Transform3::identity(),
                attributes,
            },
        );
        builder.insert_entity(insert).unwrap();
        ids.push(EntityId(next));
        next += 1;
    }
    let drawing = builder.finish().unwrap();
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    let session = session_with_platform(host_platform);
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    (session, ids)
}

fn select(session: &CadSession, ids: &[EntityId]) {
    let mut controller = session.core.controller.borrow_mut();
    let document = controller.document_id;
    let refs: Vec<SelectionRef> = ids
        .iter()
        .map(|id| SelectionRef {
            document,
            entity: *id,
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    controller.session.selection.replace(refs);
}

fn values_of(session: &CadSession, id: EntityId) -> Vec<(String, String)> {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a drawing");
    let SemanticGeometry::Insert { attributes, .. } =
        &drawing.entity(id).expect("the insert").geometry
    else {
        panic!("not an insert");
    };
    attributes
        .iter()
        .map(|value| (value.tag.clone(), value.value.clone()))
        .collect()
}

fn revision(session: &CadSession) -> Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing")
        .revision()
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-attribute-file-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

/// A strategy that serves a real filesystem through the platform carrier.
struct NativeFiles;
impl HostResources for NativeFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        cad_platform::read_named_file(path)
    }
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        cad_platform::write_named_file(path, bytes)
    }
}

/// A strategy with no filesystem at all (the browser carrier's behaviour).
struct BrowserFiles;
impl HostResources for BrowserFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// ATTOUT / ATTIN through the session.
// ---------------------------------------------------------------------------

#[test]
fn attout_exports_the_selected_inserts_and_attin_restores_the_same_values() {
    let dir = temp_dir("roundtrip");
    let path = dir.join("attributes.csv");
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[
            vec![("ROOM", "A1"), ("FLOOR", "1")],
            vec![("ROOM", "B1"), ("FLOOR", "2")],
        ],
    );
    let (first, second) = (ids[0], ids[1]);
    select(&session, &[first, second]);
    let before = revision(&session);
    session
        .command(&format!("ATTOUT {}", path.display()))
        .expect("the export runs");
    assert_eq!(revision(&session), before, "ATTOUT is read-only");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(
        text,
        format!(
            "block,entity,tag,value\r\nTITLE,{},ROOM,A1\r\nTITLE,{},FLOOR,1\r\nTITLE,{},ROOM,B1\r\n\
             TITLE,{},FLOOR,2\r\n",
            first.0, first.0, second.0, second.0
        ),
        "the export writes every value under the exact header"
    );

    // Change both references, then import the exported file back.
    select(&session, &[first]);
    session
        .command("ATTEDIT TITLE ROOM X1")
        .expect("the first reference changes");
    select(&session, &[second]);
    session
        .command("ATTEDIT TITLE ROOM X2")
        .expect("the second reference changes");
    select(&session, &[first, second]);
    let after_edits = revision(&session);
    session
        .command(&format!("ATTIN {}", path.display()))
        .expect("the import applies the file");
    assert_eq!(
        revision(&session),
        Revision(after_edits.0 + 1),
        "one transaction for the whole file"
    );
    assert_eq!(
        values_of(&session, first),
        vec![
            ("ROOM".to_string(), "A1".to_string()),
            ("FLOOR".to_string(), "1".to_string())
        ]
    );
    assert_eq!(
        values_of(&session, second),
        vec![
            ("ROOM".to_string(), "B1".to_string()),
            ("FLOOR".to_string(), "2".to_string())
        ]
    );
}

#[test]
fn attout_without_a_csv_extension_is_refused_and_writes_nothing() {
    let dir = temp_dir("export-ext");
    let path = dir.join("attributes.txt");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    select(&session, &ids);
    let error = session
        .command(&format!("ATTOUT {}", path.display()))
        .expect_err("not a .csv path");
    assert!(error.contains("attout.path"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn attout_with_nothing_selected_and_of_a_non_insert_is_refused_by_name() {
    let dir = temp_dir("export-selection");
    let path = dir.join("attributes.csv");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    let error = session
        .command(&format!("ATTOUT {}", path.display()))
        .expect_err("nothing selected");
    assert!(error.contains("attout.no_selection"), "{error}");
    assert!(!path.exists());

    // Selecting a block member (the ATTDEF at id 11) is not a top-level INSERT.
    select(&session, &[EntityId(11)]);
    let error = session
        .command(&format!("ATTOUT {}", path.display()))
        .expect_err("an ATTDEF is not an INSERT");
    assert!(error.contains("attout.not_insert"), "{error}");
    assert!(!path.exists());
    // Silence the unused fixture id warning without changing the contract.
    assert_eq!(ids.len(), 1);
}

#[test]
fn attout_of_an_insert_with_no_values_is_refused_by_name() {
    let dir = temp_dir("export-empty");
    let path = dir.join("attributes.csv");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[Vec::new()]);
    select(&session, &ids);
    let error = session
        .command(&format!("ATTOUT {}", path.display()))
        .expect_err("no values");
    assert!(error.contains("attout.empty"), "{error}");
    assert!(
        !path.exists(),
        "an empty table is never an empty file success"
    );
}

#[test]
fn a_browser_runtime_answers_unsupported_runtime_for_attout_and_attin() {
    let dir = temp_dir("browser");
    let path = dir.join("attributes.csv");
    let (session, ids) = session_with_inserts(Rc::new(BrowserFiles), &[vec![("ROOM", "A")]]);
    select(&session, &ids);
    let error = session
        .command(&format!("ATTOUT {}", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: attout"), "{error}");
    assert!(!path.exists());
    let error = session
        .command(&format!("ATTIN {}", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: attin"), "{error}");
}

#[test]
fn attin_validates_the_whole_file_before_writing_any_row() {
    let dir = temp_dir("import-validate");
    let path = dir.join("attributes.csv");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    let revision_before = revision(&session);
    // The first row is valid; the second names an entity that does not exist.
    std::fs::write(
        &path,
        format!(
            "block,entity,tag,value\r\nTITLE,{},ROOM,Z\r\nTITLE,999999,ROOM,Z\r\n",
            ids[0].0
        ),
    )
    .expect("write the fixture file");
    let error = session
        .command(&format!("ATTIN {}", path.display()))
        .expect_err("the bad row refuses the whole file");
    assert!(error.contains("attin.unknown_entity"), "{error}");
    assert_eq!(
        revision(&session),
        revision_before,
        "a refused import writes nothing"
    );
    assert_eq!(
        values_of(&session, ids[0]),
        vec![("ROOM".to_string(), "A".to_string())],
        "the valid row was not written either"
    );
}

#[test]
fn attin_refuses_a_mismatched_block_an_unknown_tag_and_a_duplicate_before_writing() {
    let dir = temp_dir("import-codes");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    let id = ids[0].0;
    for (label, text, code) in [
        (
            "block",
            format!("block,entity,tag,value\r\nOTHER,{id},ROOM,Z\r\n"),
            "attin.block_mismatch",
        ),
        (
            "tag",
            format!("block,entity,tag,value\r\nTITLE,{id},MISSING,Z\r\n"),
            "attin.unknown_tag",
        ),
        (
            "duplicate",
            format!("block,entity,tag,value\r\nTITLE,{id},ROOM,Z\r\nTITLE,{id},ROOM,Y\r\n"),
            "attin.duplicate",
        ),
        (
            "header",
            format!("Block,Entity,Tag,Value\r\nTITLE,{id},ROOM,Z\r\n"),
            "attin.header",
        ),
    ] {
        let path = dir.join(format!("{label}.csv"));
        std::fs::write(&path, text).expect("write the fixture file");
        let revision_before = revision(&session);
        let error = session
            .command(&format!("ATTIN {}", path.display()))
            .expect_err(label);
        assert!(error.contains(code), "{label}: {error}");
        assert_eq!(
            revision(&session),
            revision_before,
            "{label} writes nothing"
        );
        assert_eq!(
            values_of(&session, ids[0]),
            vec![("ROOM".to_string(), "A".to_string())],
            "{label} writes nothing"
        );
    }
}

#[test]
fn attin_reports_a_missing_or_malformed_path_by_name() {
    let dir = temp_dir("import-path");
    let (session, _) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    let error = session
        .command(&format!("ATTIN {}", dir.join("missing.csv").display()))
        .expect_err("no such file");
    assert!(error.contains("attin.read_failed"), "{error}");
    let error = session
        .command(&format!("ATTIN {}", dir.join("attributes.txt").display()))
        .expect_err("not .csv");
    assert!(error.contains("attin.path"), "{error}");
}

#[test]
fn attout_and_attin_are_admitted_argument_selectors() {
    for selector in [ATTOUT_SELECTOR, ATTIN_SELECTOR] {
        assert!(
            crate::session::commands::ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be an admitted argument form"
        );
        assert!(
            crate::session::commands::COMMAND_TABLE
                .iter()
                .any(|(name, _)| *name == selector),
            "{selector} keeps its canonical command row"
        );
    }
}

/// `cad_status.blockAttributes`: the real definition rows, the selected
/// `INSERT`'s values, and the honest omissions (no selection, no document).
#[test]
fn block_attributes_project_definitions_and_the_selected_insert() {
    let (session, ids) =
        session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "B"), ("FLOOR", "2")]]);
    select(&session, &[ids[0]]);
    let status = session.snapshot(None, None, 0);
    let attributes = status
        .block_attributes
        .as_ref()
        .expect("a document reports the block-attribute rows");
    assert_eq!(attributes.blocks.len(), 1, "one block owns definitions");
    let block = &attributes.blocks[0];
    assert_eq!(block.name.as_deref(), Some("TITLE"));
    assert_eq!(block.reference_count, 1);
    assert_eq!(block.current_space_reference_count, 1);
    let tags: Vec<&str> = block
        .attributes
        .iter()
        .map(|row| row.tag.as_str())
        .collect();
    assert_eq!(tags, vec!["ROOM", "FLOOR"]);
    assert_eq!(block.attributes[0].prompt, "ROOM?");
    assert!(!block.attributes[0].flags.constant);
    let selected = attributes
        .selected_insert
        .as_ref()
        .expect("the one selected INSERT");
    assert_eq!(selected.entity_id, ids[0].0.to_string());
    assert_eq!(selected.block.as_deref(), Some("TITLE"));
    assert_eq!(selected.attributes.len(), 2);
    assert_eq!(selected.attributes[0].prompt.as_deref(), Some("ROOM?"));
    assert_eq!(selected.attributes[0].value, "B");

    // The wire shape is the additive `blockAttributes` key with camelCase rows.
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["blockAttributes"]["blocks"][0]["name"], "TITLE");
    assert_eq!(
        value["blockAttributes"]["blocks"][0]["attributes"][1]["tag"],
        "FLOOR"
    );
    assert_eq!(
        value["blockAttributes"]["selectedInsert"]["attributes"][1]["value"],
        "2"
    );

    // A real typed `EATTEDIT` write is visible on the next status read.
    session
        .command("EATTEDIT TITLE ROOM=C")
        .expect("the selection is one direct INSERT of TITLE");
    let after = session.snapshot(None, None, 0);
    let selected = after
        .block_attributes
        .as_ref()
        .and_then(|rows| rows.selected_insert.as_ref())
        .expect("still selected");
    assert_eq!(selected.attributes[0].value, "C");
    session
        .command("EATTEDIT TITLE ROOM=C BACKWARDS ON UPSIDEDOWN ON")
        .expect("the generation flags are writable from the typed line");
    let flagged = session.snapshot(None, None, 0);
    let selected = flagged
        .block_attributes
        .as_ref()
        .and_then(|rows| rows.selected_insert.as_ref())
        .expect("still selected");
    assert!(selected.attributes[0].text.backwards);
    assert!(selected.attributes[0].text.upside_down);
    let wire = serde_json::to_value(&flagged).unwrap();
    assert_eq!(
        wire["blockAttributes"]["selectedInsert"]["attributes"][0]["text"]["backwards"].as_bool(),
        Some(true)
    );
    assert_eq!(
        wire["blockAttributes"]["selectedInsert"]["attributes"][0]["text"]["upsideDown"].as_bool(),
        Some(true)
    );

    // No selection: the block rows stay, `selectedInsert` is omitted (never an
    // empty object that could be mistaken for a selected reference).
    select(&session, &[]);
    let cleared = serde_json::to_value(&session.snapshot(None, None, 0)).unwrap();
    assert_eq!(cleared["blockAttributes"]["blocks"][0]["name"], "TITLE");
    assert!(cleared["blockAttributes"].get("selectedInsert").is_none());
}
