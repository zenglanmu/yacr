//! `WBLOCK` / `-WBLOCK <block-name> <path.dxf|path.dwg>`: the typed block-definition
//! export through the host named-file channel. The drawing is never modified.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_app::{WBlockFormat, WBlockMode};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    Transform3,
};
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::wblock::parse_wblock_argument;

/// A native filesystem sink (same shape the `BOMEXPORT`/`ACADINFO` tests use).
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

/// A runtime with no filesystem: every write refuses `Unavailable`.
struct NoFiles;

impl HostResources for NoFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
}

fn fixture_drawing() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layer(Layer {
        id: LayerId(3),
        name: "PARTS".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(2),
        entities: vec![EntityId(10)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(
        BlockId(2),
        "PARTS",
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
        },
    )
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(10),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(10),
        layer: LayerId(3),
        space: SpaceId::Block(BlockId(2)),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 4.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    })
    .unwrap();
    b.finish().unwrap()
}

fn session_with_block(resources: Rc<dyn HostResources>) -> CadSession {
    session_with_drawing(resources, fixture_drawing())
}

fn session_with_drawing(
    resources: Rc<dyn HostResources>,
    drawing: cad_db::DrawingDatabase,
) -> CadSession {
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
    session
}

/// A drawing with model-space top-level entities (a LINE and an INSERT) whose
/// INSERT reaches the nested `SUB` block definition.
fn selection_fixture_drawing() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [
        (LayerId(0), "0"),
        (LayerId(3), "PARTS"),
        (LayerId(4), "NESTED"),
    ] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_block(BlockDefinition {
        id: BlockId(2),
        entities: vec![EntityId(10), EntityId(13)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(
        BlockId(2),
        "PARTS",
        Point3 {
            x: 5.0,
            y: 5.0,
            z: 0.0,
        },
    )
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(3),
        entities: vec![EntityId(12)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(
        BlockId(3),
        "SUB",
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    )
    .unwrap();
    let line = |id, layer, space| DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 4.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    };
    b.insert_entity(line(10, LayerId(3), SpaceId::Block(BlockId(2))))
        .unwrap();
    b.insert_entity(line(12, LayerId(4), SpaceId::Block(BlockId(3))))
        .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(13),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(13),
        layer: LayerId(3),
        space: SpaceId::Block(BlockId(2)),
        geometry: SemanticGeometry::Insert {
            block: BlockId(3),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 1,
    })
    .unwrap();
    b.insert_entity(line(30, LayerId(3), SpaceId::Model))
        .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(31),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(31),
        layer: LayerId(3),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(2),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 1,
    })
    .unwrap();
    b.finish().unwrap()
}

fn select_entity(session: &CadSession, entity: EntityId) {
    let mut controller = session.core.controller.borrow_mut();
    let document = controller.document_id;
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn revision(session: &CadSession) -> Revision {
    let controller = session.core.controller.borrow();
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-wblock-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn wblock_typed_form_is_admitted_for_both_spellings() {
    assert_eq!(
        normalize_command("WBLOCK"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::WBlock))
    );
    assert_eq!(
        normalize_command("-WBLOCK"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::DashWBlock))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"WBLOCK"));
    assert!(ARGUMENT_SELECTORS.contains(&"-WBLOCK"));
    assert_eq!(
        typed_command_argument("WBLOCK PARTS out/part.dxf"),
        Some(("WBLOCK", "PARTS out/part.dxf"))
    );
    assert_eq!(
        typed_command_argument("-wblock PARTS out/part.dwg"),
        Some(("-WBLOCK", "PARTS out/part.dwg"))
    );
    // A bare selector keeps the name-only funnel (and its named refusal).
    assert_eq!(typed_command_argument("WBLOCK"), None);
}

#[test]
fn wblock_argument_grammar_pins_the_block_path_and_extension_rules() {
    let block = parse_wblock_argument("PARTS out/part.dxf", "WBLOCK PARTS out/part.dxf").unwrap();
    assert_eq!(block.mode, WBlockMode::Block);
    assert_eq!(block.block, "PARTS");
    assert_eq!(block.path, "out/part.dxf");
    assert_eq!(block.format, WBlockFormat::Dxf);
    let dwg =
        parse_wblock_argument("PARTS /tmp/My Part.DWG", "WBLOCK PARTS /tmp/My Part.DWG").unwrap();
    assert_eq!(dwg.mode, WBlockMode::Block);
    assert_eq!(dwg.format, WBlockFormat::Dwg);
    for (argument, expected) in [
        ("PARTS", "wblock.argument"),
        ("", "wblock.argument"),
        ("BAD|NAME out.dxf", "wblock.block_name"),
        ("PARTS out.stl", "wblock.extension"),
        ("PARTS out", "wblock.path"),
        ("PARTS dir/", "wblock.path"),
        ("PARTS out\u{0}.dxf", "wblock.path"),
    ] {
        let error = parse_wblock_argument(argument, &format!("WBLOCK {argument}"))
            .expect_err("the typing is refused");
        assert!(error.contains(expected), "{argument:?}: {error}");
    }
}

#[test]
fn wblock_star_and_select_parse_case_insensitively_and_keep_path_spaces() {
    let whole =
        parse_wblock_argument("* /tmp/My Drawing.DXF", "WBLOCK * /tmp/My Drawing.DXF").unwrap();
    assert_eq!(whole.mode, WBlockMode::WholeDrawing);
    assert_eq!(whole.block, "");
    assert_eq!(whole.path, "/tmp/My Drawing.DXF");
    assert_eq!(whole.format, WBlockFormat::Dxf);

    let selection = parse_wblock_argument(
        "select /tmp/My Selection.dwg",
        "WBLOCK select /tmp/My Selection.dwg",
    )
    .unwrap();
    assert_eq!(selection.mode, WBlockMode::Selection);
    assert_eq!(selection.block, "");
    assert_eq!(selection.path, "/tmp/My Selection.dwg");
    assert_eq!(selection.format, WBlockFormat::Dwg);

    // Only the exact keyword reserves the mode; a longer name is a block name.
    let longer =
        parse_wblock_argument("SELECTX out/part.dxf", "WBLOCK SELECTX out/part.dxf").unwrap();
    assert_eq!(longer.mode, WBlockMode::Block);
    assert_eq!(longer.block, "SELECTX");

    for (argument, expected) in [
        ("*", "wblock.argument"),
        ("SELECT", "wblock.argument"),
        ("* out.stl", "wblock.extension"),
        ("SELECT out.stl", "wblock.extension"),
        ("* out", "wblock.path"),
        ("SELECT out", "wblock.path"),
        ("* dir/", "wblock.path"),
        ("SELECT dir/", "wblock.path"),
        ("SELECT out\u{0}.dxf", "wblock.path"),
    ] {
        let error = parse_wblock_argument(argument, &format!("WBLOCK {argument}"))
            .expect_err("the typing is refused");
        assert!(error.contains(expected), "{argument:?}: {error}");
    }
}

#[test]
fn wblock_writes_the_dxf_file_and_never_touches_the_drawing() {
    let dir = temp_dir("dxf");
    let path = dir.join("parts.dxf");
    let session = session_with_block(Rc::new(NativeFiles));
    let before = revision(&session);
    session
        .command(&format!("WBLOCK PARTS {}", path.display()))
        .expect("WBLOCK DXF runs");
    let bytes = std::fs::read(&path).expect("the standalone file exists");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("PARTS"), "the block record is written");
    assert!(
        text.contains("BLOCK_RECORD"),
        "the definition is a real block"
    );
    assert_eq!(revision(&session), before, "no revision bump");
    {
        let controller = session.core.controller.borrow();
        assert!(!controller.application.can_undo(&controller.document_id));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_dash_spelling_writes_dwg_and_reports_the_experimental_boundary() {
    let dir = temp_dir("dwg");
    let path = dir.join("parts.DWG");
    let session = session_with_block(Rc::new(NativeFiles));
    let before = revision(&session);
    session
        .command(&format!("-WBLOCK PARTS {}", path.display()))
        .expect("WBLOCK DWG runs");
    let bytes = std::fs::read(&path).expect("the standalone file exists");
    assert!(bytes.starts_with(b"AC1032"));
    assert_eq!(revision(&session), before, "no revision bump");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_refusals_leave_no_file_and_no_document_change() {
    let dir = temp_dir("refuse");
    let session = session_with_block(Rc::new(NativeFiles));
    let before = revision(&session);
    let cases: [(&str, &str); 6] = [
        ("WBLOCK NOPE out.dxf", "wblock.unknown_block"),
        ("WBLOCK PARTS out.stl", "wblock.extension"),
        ("WBLOCK PARTS out", "wblock.path"),
        ("WBLOCK PARTS dir/", "wblock.path"),
        ("WBLOCK BAD|NAME out.dxf", "wblock.block_name"),
        ("WBLOCK PARTS", "wblock.argument"),
    ];
    for (line, expected) in cases {
        let error = session.command(line).expect_err("the line is refused");
        assert!(error.contains(expected), "{line}: {error}");
        assert_eq!(revision(&session), before, "{line}: no revision bump");
        {
            let controller = session.core.controller.borrow();
            assert!(!controller.application.can_undo(&controller.document_id));
        }
    }
    let refused = dir.join("nope.dxf");
    let error = session
        .command(&format!("WBLOCK NOPE {}", refused.display()))
        .expect_err("unknown block");
    assert!(error.contains("wblock.unknown_block"), "{error}");
    assert!(!refused.exists(), "a refused export creates no file");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker");
    let path = dir.join("parts.dxf");
    let session = session_with_block(Rc::new(NoFiles));
    let before = revision(&session);
    let error = session
        .command(&format!("WBLOCK PARTS {}", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: wblock"), "{error}");
    assert!(!path.exists(), "nothing was written");
    assert_eq!(revision(&session), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bare_wblock_and_dash_wblock_keep_the_named_refusal() {
    let session = session_with_block(Rc::new(NoFiles));
    for (line, expected) in [
        ("WBLOCK", "wblock.unsupported"),
        ("-WBLOCK", "-wblock.unsupported"),
    ] {
        let error = session.command(line).expect_err("bare selector refuses");
        assert!(error.contains(expected), "{line}: {error}");
    }
}

#[test]
fn wblock_star_writes_the_whole_drawing_without_touching_the_document() {
    let dir = temp_dir("whole");
    let path = dir.join("whole.dxf");
    let session = session_with_drawing(Rc::new(NativeFiles), selection_fixture_drawing());
    let before = revision(&session);
    session
        .command(&format!("WBLOCK * {}", path.display()))
        .expect("whole-drawing export runs");
    let text =
        String::from_utf8_lossy(&std::fs::read(&path).expect("the file exists")).into_owned();
    assert!(
        text.contains("PARTS"),
        "the model INSERT's block definition is written"
    );
    assert!(
        text.contains("BLOCK_RECORD"),
        "the block definition is a real block record"
    );
    assert_eq!(revision(&session), before, "no revision bump");
    {
        let controller = session.core.controller.borrow();
        assert!(!controller.application.can_undo(&controller.document_id));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_select_writes_the_selection_and_refuses_an_empty_one() {
    let dir = temp_dir("select");
    let path = dir.join("selected.dxf");
    let session = session_with_drawing(Rc::new(NativeFiles), selection_fixture_drawing());
    let before = revision(&session);
    let error = session
        .command(&format!("WBLOCK SELECT {}", path.display()))
        .expect_err("an empty selection is refused");
    assert!(error.contains("wblock.selection_empty"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");

    select_entity(&session, EntityId(30));
    session
        .command(&format!("-WBLOCK SELECT {}", path.display()))
        .expect("selection export runs");
    let bytes = std::fs::read(&path).expect("the file exists");
    assert!(
        String::from_utf8_lossy(&bytes).contains("AcDbLine"),
        "the selected LINE is exported"
    );
    assert_eq!(revision(&session), before, "no revision bump");
    {
        let controller = session.core.controller.borrow();
        assert!(!controller.application.can_undo(&controller.document_id));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_select_refuses_a_block_member_or_instance_path_without_writing() {
    let dir = temp_dir("select-refuse");
    let path = dir.join("selected.dxf");
    let session = session_with_drawing(Rc::new(NativeFiles), selection_fixture_drawing());
    let before = revision(&session);
    select_entity(&session, EntityId(10));
    let error = session
        .command(&format!("WBLOCK SELECT {}", path.display()))
        .expect_err("a block member entity is refused");
    assert!(error.contains("wblock.selection_space"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
    assert_eq!(revision(&session), before, "no revision bump");

    {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller.session.selection.replace(vec![SelectionRef {
            document,
            entity: EntityId(10),
            instance: InstancePath(vec![EntityId(31)]),
            sub_element: None,
        }]);
    }
    let error = session
        .command(&format!("WBLOCK SELECT {}", path.display()))
        .expect_err("a block-member instance path is refused");
    assert!(error.contains("wblock.not_addressable"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_whole_and_selection_use_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker-modes");
    let session = session_with_drawing(Rc::new(NoFiles), selection_fixture_drawing());
    let before = revision(&session);
    let whole = dir.join("whole.dxf");
    let error = session
        .command(&format!("WBLOCK * {}", whole.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: wblock"), "{error}");
    assert!(!whole.exists(), "nothing was written");

    select_entity(&session, EntityId(30));
    let selected = dir.join("selected.dxf");
    let error = session
        .command(&format!("WBLOCK SELECT {}", selected.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: wblock"), "{error}");
    assert!(!selected.exists(), "nothing was written");
    assert_eq!(revision(&session), before, "no revision bump");
    let _ = std::fs::remove_dir_all(&dir);
}
