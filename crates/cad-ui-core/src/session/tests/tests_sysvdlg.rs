//! `SYSVDLG` command-line contracts: read one value, edit, and the versioned
//! save/restore file. The file is written through the host named-file bridge
//! exactly like the action recorder; the values come from the one `cad-app`
//! reader.

use super::super::*;
use super::test_support::*;

use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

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

fn sysvdlg_session() -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = Rc::new(NativeFiles);
    session_with_platform(host_platform)
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-sysvdlg-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn pdmode(session: &CadSession) -> i16 {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a document")
        .point_display_mode()
}

#[test]
fn sysvdlg_reads_and_edits_through_the_one_command_path() {
    let session = sysvdlg_session();
    session
        .command("SYSVDLG PDMODE 3")
        .expect("a typed edit is admitted");
    assert_eq!(pdmode(&session), 3);
    session
        .command("SYSVDLG SNAPUNIT 25")
        .expect("session value");
    assert_eq!(session.core.controller.borrow().snap_spacing(), 25.0);
    // A read never changes a value.
    session.command("SYSVDLG PDMODE").expect("read one value");
    assert_eq!(pdmode(&session), 3);
    // An unmodelled name is refused by name.
    let error = session
        .command("SYSVDLG PLOTSTYLE")
        .expect_err("an unmodelled name is refused");
    assert!(error.contains("sysvdlg.unknown_variable"), "{error}");

    // TEXTSTYLE is in the closed set: read the default, edit to an existing
    // derived style, refuse an absent one and an empty name.
    session
        .command("STYLE NEW Title")
        .expect("create a second text style for the token test");
    session
        .command("SYSVDLG TEXTSTYLE")
        .expect("the default TEXTSTYLE read is admitted");
    let error = session
        .command("SYSVDLG TEXTSTYLE Missing")
        .expect_err("an absent text style is refused");
    assert!(error.contains("sysvdlg.unknown_text_style"), "{error}");
    let error = session
        .command("SYSVDLG TEXTSTYLE \"\"")
        .expect_err("an empty text style name is refused");
    assert!(error.contains("sysvdlg.invalid_value"), "{error}");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .current_text_style_name(),
        "Standard",
        "refusals changed nothing"
    );
    session
        .command("SYSVDLG TEXTSTYLE Title")
        .expect("an existing text style applies");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .current_text_style_name(),
        "Title"
    );
}

#[test]
fn sysvdlg_saves_and_restores_a_versioned_file() {
    let session = sysvdlg_session();
    let dir = temp_dir("roundtrip");
    let path = dir.join("sysvars.json");
    let path_text = path.to_string_lossy().to_string();
    session.command("SYSVDLG PDMODE 3").expect("header edit");
    session
        .command("SYSVDLG SNAPUNIT 25")
        .expect("session edit");
    session
        .command("STYLE NEW Title")
        .expect("create a second text style for the round trip");
    session
        .command("STYLE NEW Other")
        .expect("create a third text style to change away from");
    session
        .command("SYSVDLG TEXTSTYLE Title")
        .expect("session text-style edit");
    session
        .command(&format!("SYSVDLG SAVE {path_text}"))
        .expect("save");
    let text = std::fs::read_to_string(&path).expect("the settings file exists");
    let file: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert_eq!(file["format"], "yacr.sysvar");
    assert_eq!(file["version"], 1);
    assert_eq!(file["variables"]["PDMODE"], "3");
    assert_eq!(file["variables"]["SNAPUNIT"], "25");
    assert_eq!(file["variables"]["TEXTSTYLE"], "Title");

    session.command("SYSVDLG PDMODE 0").expect("change header");
    session
        .command("SYSVDLG SNAPUNIT 10")
        .expect("change session");
    session
        .command("SYSVDLG TEXTSTYLE Other")
        .expect("change the text style");
    session
        .command(&format!("SYSVDLG RESTORE {path_text}"))
        .expect("restore");
    assert_eq!(pdmode(&session), 3);
    assert_eq!(session.core.controller.borrow().snap_spacing(), 25.0);
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .current_text_style_name(),
        "Title"
    );
}

#[test]
fn sysvdlg_refuses_unknown_file_names_before_any_write() {
    let session = sysvdlg_session();
    let dir = temp_dir("unknown");
    let path = dir.join("sysvars.json");
    std::fs::write(
        &path,
        r#"{"format":"yacr.sysvar","version":1,"variables":{"PDMODE":"3","PLOTSTYLE":"x"}}"#,
    )
    .expect("write fixture");
    let error = session
        .command(&format!("SYSVDLG RESTORE {}", path.to_string_lossy()))
        .expect_err("an unknown variable refuses the whole restore");
    assert!(error.contains("sysvdlg.unknown_variable"), "{error}");
    assert_eq!(pdmode(&session), 0, "nothing was written");
}

#[test]
fn sysvdlg_refuses_a_non_json_target_and_a_missing_file() {
    let session = sysvdlg_session();
    let dir = temp_dir("refusals");
    let svf = dir.join("settings.svf");
    let error = session
        .command(&format!("SYSVDLG SAVE {}", svf.to_string_lossy()))
        .expect_err("a .svf target is refused");
    assert!(error.contains("sysvdlg.file_extension"), "{error}");
    assert!(!svf.exists(), "no file was written");

    let missing = dir.join("missing.json");
    let error = session
        .command(&format!("SYSVDLG RESTORE {}", missing.to_string_lossy()))
        .expect_err("a missing file is refused");
    assert!(error.contains("sysvdlg.file_missing"), "{error}");

    let bad = dir.join("bad.json");
    std::fs::write(&bad, "not json").expect("write fixture");
    let error = session
        .command(&format!("SYSVDLG RESTORE {}", bad.to_string_lossy()))
        .expect_err("malformed JSON is refused");
    assert!(error.contains("sysvdlg.invalid_file"), "{error}");
    assert_eq!(pdmode(&session), 0);
}

#[test]
fn sysvdlg_reads_edits_validates_and_round_trips_the_osm_mode_bitcode() {
    let session = sysvdlg_session();
    let dir = temp_dir("osmode");
    let path = dir.join("osvars.json");
    let path_text = path.to_string_lossy().to_string();

    // The default is AutoCAD 2024's initial OSMODE 4133.
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4133);
    session
        .command("SYSVDLG OSMODE")
        .expect("the default OSMODE read is admitted");

    // Apply a value with unmodelled bits set; it is stored verbatim.
    session
        .command("SYSVDLG OSMODE 4097")
        .expect("OSMODE apply is admitted");
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4097);

    // SYSVDLG SAVE includes OSMODE and RESTORE applies it again.
    session
        .command(&format!("SYSVDLG SAVE {path_text}"))
        .expect("save");
    let file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("settings file exists"))
            .expect("valid JSON");
    assert_eq!(file["variables"]["OSMODE"], "4097");
    // Restore from a minimal OSMODE-only session-variable file (the demo
    // document stores no "Standard" text style row, and RESTORE validates every
    // saved value before writing).
    std::fs::write(
        &path,
        r#"{"format":"yacr.sysvar","version":1,"variables":{"OSMODE":"4097"}}"#,
    )
    .expect("write minimal restore fixture");
    session
        .command("SYSVDLG OSMODE 0")
        .expect("change the session bitcode");
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 0);
    session
        .command(&format!("SYSVDLG RESTORE {path_text}"))
        .expect("restore");
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4097);

    // Out-of-range / non-integer values refuse before any write.
    for bad in [
        "SYSVDLG OSMODE -1",
        "SYSVDLG OSMODE 32768",
        "SYSVDLG OSMODE 1.5",
        "SYSVDLG OSMODE ON",
    ] {
        let error = session.command(bad).expect_err("invalid OSMODE refused");
        assert!(error.contains("sysvdlg.invalid_value"), "{bad}: {error}");
        assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4097);
    }
}

#[test]
fn sysvdlg_reads_edits_validates_and_round_trips_quick_properties_tokens() {
    let session = sysvdlg_session();
    let dir = temp_dir("qpmode");
    let path = dir.join("qpvars.json");
    let path_text = path.to_string_lossy().to_string();

    // AutoCAD 2024 initial values: QPMODE -1, QPLOCATION 0.
    assert_eq!(session.core.controller.borrow().session.qp_mode(), -1);
    assert_eq!(session.core.controller.borrow().session.qp_location(), 0);
    session
        .command("SYSVDLG QPMODE")
        .expect("the default QPMODE read is admitted");
    session
        .command("SYSVDLG QPLOCATION")
        .expect("the default QPLOCATION read is admitted");

    // Apply: 2 (CUI-supported) and a negative retained value are stored
    // verbatim; QPLOCATION takes 0 or 1.
    session
        .command("SYSVDLG QPMODE 2")
        .expect("QPMODE apply is admitted");
    assert_eq!(session.core.controller.borrow().session.qp_mode(), 2);
    session
        .command("SYSVDLG QPMODE -5")
        .expect("negative QPMODE is retained");
    assert_eq!(session.core.controller.borrow().session.qp_mode(), -5);
    session
        .command("SYSVDLG QPLOCATION 1")
        .expect("QPLOCATION apply is admitted");
    assert_eq!(session.core.controller.borrow().session.qp_location(), 1);

    // SYSVDLG SAVE includes both tokens and RESTORE applies them again.
    session
        .command(&format!("SYSVDLG SAVE {path_text}"))
        .expect("save");
    let file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("settings file exists"))
            .expect("valid JSON");
    assert_eq!(file["variables"]["QPMODE"], "-5");
    assert_eq!(file["variables"]["QPLOCATION"], "1");
    std::fs::write(
        &path,
        r#"{"format":"yacr.sysvar","version":1,"variables":{"QPMODE":"2","QPLOCATION":"0"}}"#,
    )
    .expect("write minimal restore fixture");
    session.command("SYSVDLG QPMODE 0").expect("change QPMODE");
    assert_eq!(session.core.controller.borrow().session.qp_mode(), 0);
    session
        .command(&format!("SYSVDLG RESTORE {path_text}"))
        .expect("restore");
    assert_eq!(session.core.controller.borrow().session.qp_mode(), 2);
    assert_eq!(session.core.controller.borrow().session.qp_location(), 0);

    // Out-of-range / non-integer values refuse before any write.
    for bad in [
        "SYSVDLG QPMODE 32768",
        "SYSVDLG QPMODE -32769",
        "SYSVDLG QPMODE 1.5",
        "SYSVDLG QPMODE ON",
        "SYSVDLG QPMODE +1",
    ] {
        let error = session.command(bad).expect_err("invalid QPMODE refused");
        assert!(error.contains("sysvdlg.invalid_value"), "{bad}: {error}");
        assert_eq!(session.core.controller.borrow().session.qp_mode(), 2);
    }
    for bad in [
        "SYSVDLG QPLOCATION 2",
        "SYSVDLG QPLOCATION -1",
        "SYSVDLG QPLOCATION 1.5",
        "SYSVDLG QPLOCATION ON",
    ] {
        let error = session
            .command(bad)
            .expect_err("invalid QPLOCATION refused");
        assert!(error.contains("sysvdlg.invalid_value"), "{bad}: {error}");
        assert_eq!(session.core.controller.borrow().session.qp_location(), 0);
    }
}
