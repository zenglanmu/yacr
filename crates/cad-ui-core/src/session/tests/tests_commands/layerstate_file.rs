//! `LAYERSTATE EXPORT <name> <path.las>` / `LAYERSTATE IMPORT <path.las>
//! [REPLACE]`: the user-named-file half of the layer-state store.

use super::super::super::*;
use super::super::test_support::*;

use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;
use std::path::{Path, PathBuf};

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
    fn supports_named_files(&self) -> bool {
        true
    }
}

fn session_with(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    session_with_platform(host_platform)
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-layerstate-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn exported_las(name: &str) -> Vec<u8> {
    let mut text = String::new();
    let push = |text: &mut String, code: i32, value: &str| {
        text.push_str(&code.to_string());
        text.push('\n');
        text.push_str(value);
        text.push('\n');
    };
    push(&mut text, 0, "LAYERSTATEDICTIONARY");
    push(&mut text, 0, "LAYERSTATE");
    push(&mut text, 1, name);
    push(&mut text, 91, "2047");
    push(&mut text, 301, "");
    push(&mut text, 290, "0");
    push(&mut text, 302, "0");
    push(&mut text, 8, "0");
    push(&mut text, 90, "8");
    push(&mut text, 62, "7");
    push(&mut text, 370, "-1");
    push(&mut text, 6, "Continuous");
    push(&mut text, 2, "");
    push(&mut text, 440, "0");
    text.into_bytes()
}

fn drawing_revision(session: &CadSession) -> cad_domain::Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

#[test]
fn layerstate_export_writes_a_decodable_las_and_import_round_trips_through_read_back() {
    let session = session_with(Rc::new(NativeFiles));
    let dir = temp_dir("roundtrip");
    let path = dir.join("plan a.las");
    session
        .command("LAYERSTATE SAVE Plan A")
        .expect("save a state");
    let revision = drawing_revision(&session);
    session
        .command(&format!(
            "LAYERSTATE EXPORT \"Plan A\" \"{}\"",
            path.display()
        ))
        .expect("export runs");
    let bytes = std::fs::read(&path).expect("the .las file exists");
    let decoded = cad_app::decode_layer_state_las(&bytes).expect("exported LAS decodes");
    assert_eq!(decoded.name, "Plan A");
    assert!(!decoded.layers.is_empty());
    assert_eq!(drawing_revision(&session), revision, "export is read-only");
    let status = session.core.last_status().expect("export status");
    let cad_engine::protocol::StatusMessage::ExternalText(text) = status else {
        panic!("expected external status, got {status:?}");
    };
    assert!(text.starts_with("layerstate.exported: "), "{text}");
    assert!(text.contains("\"name\":\"Plan A\""), "{text}");

    // A same-name import without REPLACE is refused before any store write.
    let error = session
        .command(&format!("LAYERSTATE IMPORT \"{}\"", path.display()))
        .expect_err("conflict without REPLACE");
    assert!(error.contains("layerstate.import_exists"), "{error}");
    assert_eq!(
        session.core.controller.borrow().session.layer_states.len(),
        1
    );

    // Delete, then import the file: the store has the state again and the
    // drawing revision/undo history were not touched.
    session
        .command("LAYERSTATE DELETE Plan A")
        .expect("delete the state");
    assert_eq!(
        session.core.controller.borrow().session.layer_states.len(),
        0
    );
    session
        .command(&format!("LAYERSTATE IMPORT \"{}\"", path.display()))
        .expect("import runs");
    let controller = session.core.controller.borrow();
    assert_eq!(controller.session.layer_states.len(), 1);
    assert!(controller.session.layer_states.resolve("Plan A").is_some());
    assert_eq!(
        drawing_revision(&session),
        revision,
        "import writes no drawing row"
    );
    let status = session.core.last_status().expect("import status");
    let cad_engine::protocol::StatusMessage::ExternalText(text) = status else {
        panic!("expected external status, got {status:?}");
    };
    assert!(text.starts_with("layerstate.imported: "), "{text}");
    assert!(text.contains("\"name\":\"Plan A\""), "{text}");

    // The status projection follows the imported baseline: the live session's
    // `cad_status.layerStates` block carries the imported state with the store's
    // cap and the imported layer count/mask, in save order.
    drop(controller);
    let read = session.layer_states();
    let block = session
        .snapshot(None, None, 0)
        .layer_states
        .expect("a live session publishes the layer-states block");
    assert_eq!(block.capacity, 32);
    assert_eq!(block.states.len(), 1);
    assert_eq!(block.states[0].name, "Plan A");
    assert_eq!(block.states[0].layer_count, read.states[0].layer_count);
    assert_eq!(block.states[0].description, read.states[0].description);
    assert_eq!(
        block.states[0].restore_mask,
        Some(read.states[0].restore_mask)
    );
}

#[test]
fn layerstate_import_replaces_with_replace_and_refuses_bad_paths_and_malformed_files() {
    let session = session_with(Rc::new(NativeFiles));
    let dir = temp_dir("refusals");
    let path = dir.join("state.las");
    session
        .command("LAYERSTATE SAVE Plan A")
        .expect("save a state");
    std::fs::write(&path, exported_las("Plan A")).expect("fixture file");
    session
        .command(&format!("LAYERSTATE IMPORT \"{}\" REPLACE", path.display()))
        .expect("REPLACE imports");
    assert_eq!(
        session.core.controller.borrow().session.layer_states.len(),
        1
    );
    let status = session.core.last_status().expect("import status");
    let cad_engine::protocol::StatusMessage::ExternalText(text) = status else {
        panic!("expected external status, got {status:?}");
    };
    assert!(text.contains("\"replace\":true"), "{text}");

    // A non-.las destination is refused before the host write.
    let wrong = dir.join("state.txt");
    let error = session
        .command(&format!(
            "LAYERSTATE EXPORT \"Plan A\" \"{}\"",
            wrong.display()
        ))
        .expect_err("non-.las destination");
    assert!(error.contains("layerstate.path"), "{error}");
    assert!(!wrong.exists());

    // Unknown state names are refused and write nothing.
    let unknown = dir.join("unknown.las");
    let error = session
        .command(&format!(
            "LAYERSTATE EXPORT Missing \"{}\"",
            unknown.display()
        ))
        .expect_err("unknown state");
    assert!(error.contains("layerstate.unknown_name"), "{error}");
    assert!(!unknown.exists());

    // Malformed files are refused with the codec's line-numbered reason and
    // leave the store untouched.
    let mut malformed = exported_las("Plan A");
    let text = String::from_utf8(malformed.clone()).unwrap();
    let mut lines: Vec<&str> = text.split('\n').collect();
    lines[6] = "92";
    malformed = lines.join("\n").into_bytes();
    let bad = dir.join("bad.las");
    std::fs::write(&bad, &malformed).expect("fixture file");
    let error = session
        .command(&format!("LAYERSTATE IMPORT \"{}\" REPLACE", bad.display()))
        .expect_err("malformed file");
    assert!(error.contains("layerstate.import_invalid"), "{error}");
    assert!(error.contains("las.unexpected_code"), "{error}");
    assert!(error.contains("line 7"), "{error}");
    assert_eq!(
        session.core.controller.borrow().session.layer_states.len(),
        1
    );

    // Point-cloud LAS content (LASF) is sniffed and refused before UTF-8.
    let cloud = dir.join("cloud.las");
    std::fs::write(&cloud, b"LASF\x00\x00\x00point cloud").expect("fixture file");
    let error = session
        .command(&format!("LAYERSTATE IMPORT \"{}\"", cloud.display()))
        .expect_err("LASF content");
    assert!(error.contains("las.point_cloud"), "{error}");

    // A missing named file surfaces the host's own reason.
    let missing = dir.join("missing.las");
    let error = session
        .command(&format!("LAYERSTATE IMPORT \"{}\"", missing.display()))
        .expect_err("missing file");
    assert!(error.contains("layerstate.import_read_failed"), "{error}");
}

#[test]
fn layerstate_file_commands_refuse_a_host_without_a_named_file_bridge() {
    let session = session_with(Rc::new(FakeResources));
    let dir = temp_dir("browser");
    let path = dir.join("plan.las");
    session
        .command("LAYERSTATE SAVE Plan A")
        .expect("save a state");
    let error = session
        .command(&format!(
            "LAYERSTATE EXPORT \"Plan A\" \"{}\"",
            path.display()
        ))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: layerstate-export"),
        "{error}"
    );
    assert!(!path.exists());
    let error = session
        .command(&format!("LAYERSTATE IMPORT \"{}\"", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: layerstate-import"),
        "{error}"
    );
}
