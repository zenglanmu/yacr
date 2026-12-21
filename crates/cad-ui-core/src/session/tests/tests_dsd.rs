//! The DSD sheet-list inspector's host read (`cad_dsd` / `kind: "dsd"`).
//!
//! Real DSD text is served by a test `HostResources`; the read is read-only
//! (no document revision, undo entry or publish state changes), reports the
//! real sheets/target/options/unknowns and reduces `PWD=` to `hasPwd` without
//! ever returning the password.

use super::super::*;
use super::test_support::*;

use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;
use std::path::Path;

const FIXTURE: &str = "[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n\
[DWF6Sheet:Plan-Sheet A]\nDWG=C:\\Work\\Plan.dwg\nLayout=Sheet A\nSetup=\n\
OriginalSheetPath=C:\\Work\\Plan.dwg\nHas Plot Port=0\nHas3DDWF=0\nExtra=kept\n\
[DWF6Sheet:Plan-Sheet B]\nDWG=C:\\Work\\Plan.dwg\nLayout=Sheet B\nSetup=Monochrome\n\
Has Plot Port=1\nHas3DDWF=0\n\
[Target]\nType=2\nDWF=C:\\Out\\set.dwfx\nOUT=C:\\Out\nPWD=fixture-secret\n\
[AutoCAD Block Data]\nIncludeBlockInfo=0\nBlockTmplFilePath=\n\
[SheetSet Properties]\nIsSheetSet=FALSE\nNoOfCopies=1\n3DDWFOptions=0 0\n\
[Vendor Section]\nVendorKey=VendorValue\n";

const BROKEN_FIXTURE: &str = "[DWF6Version]\nVer=1\n";

struct DsdFiles;

impl HostResources for DsdFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        let name = path
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or_default();
        match name {
            "fixture.dsd" => Ok(Arc::from(FIXTURE.as_bytes())),
            "broken.dsd" => Ok(Arc::from(BROKEN_FIXTURE.as_bytes())),
            "missing.dsd" => Err(NamedFileError::Missing("no such file".into())),
            "unreadable.dsd" => Err(NamedFileError::Unreadable("permission denied".into())),
            _ => Err(NamedFileError::Missing("no such file".into())),
        }
    }
    fn supports_named_files(&self) -> bool {
        true
    }
}

fn files_session() -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = Rc::new(DsdFiles);
    session_with_platform(host_platform)
}

fn no_files_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_dsd_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    let request = HostReadRequest::Dsd {
        path: "fixture.dsd".into(),
    };
    assert_eq!(request.kind(), crate::dsd::DSD_KIND);
    assert_eq!(crate::dsd::DSD_KIND, "dsd");
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({ "kind": "dsd", "path": "fixture.dsd" })
    );
    let decoded: HostReadRequest =
        serde_json::from_value(serde_json::json!({ "kind": "dsd", "path": "fixture.dsd" }))
            .expect("decode");
    assert_eq!(decoded, request);
    let missing = serde_json::from_str::<HostReadRequest>(r#"{"kind":"dsd"}"#)
        .expect_err("a missing path is refused");
    assert!(missing.to_string().contains("path"), "{missing}");
    assert_eq!(no_seam_refusal(&request), crate::dsd::DSD_UNSUPPORTED);
    assert_eq!(crate::dsd::DSD_UNSUPPORTED, "unsupported-runtime: dsd");

    let document = cad_app::dsd::parse_dsd(FIXTURE.as_bytes()).expect("fixture parses");
    let answer = HostReadAnswer::Dsd(crate::dsd::DsdResponse::from_document(
        "fixture.dsd",
        document,
    ));
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], "dsd");
    assert_eq!(value["readOnly"], true);
    assert_eq!(value["applied"], false);
    assert_eq!(value["sheets"][0]["sheetName"], "Plan-Sheet A");
    assert_eq!(value["target"]["hasPwd"], true);
    assert_eq!(value["target"]["targetType"], "2");
    let text = value.to_string();
    assert!(!text.contains("fixture-secret"), "{text}");
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);
}

#[test]
fn a_dsd_file_is_inspected_read_only_with_real_sheets_and_unknowns() {
    let session = files_session();
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());
    let answer = session.dsd("fixture.dsd").expect("the DSD fixture loads");
    let revision_after = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());
    assert_eq!(
        revision_before, revision_after,
        "a read never writes the drawing"
    );

    assert!(answer.read_only, "the answer declares itself read-only");
    assert!(!answer.applied, "no target or option is applied");
    assert_eq!(answer.path, "fixture.dsd");
    assert_eq!(answer.name, "fixture.dsd");
    assert_eq!(answer.version, "1");
    assert_eq!(answer.minor_version, "1");
    assert_eq!(answer.sheets.len(), 2);
    assert_eq!(answer.sheets[0].index, 1);
    assert_eq!(answer.sheets[0].sheet_name, "Plan-Sheet A");
    assert_eq!(answer.sheets[0].dwg, "C:\\Work\\Plan.dwg");
    assert_eq!(answer.sheets[0].layout, "Sheet A");
    assert_eq!(answer.sheets[0].setup, "");
    assert_eq!(
        answer.sheets[0].original_sheet_path.as_deref(),
        Some("C:\\Work\\Plan.dwg")
    );
    assert_eq!(answer.sheets[0].has_plot_port, Some(false));
    assert_eq!(answer.sheets[0].has_3ddwf, Some(false));
    assert_eq!(
        answer.sheets[0].unknown_keys,
        vec![crate::dsd::DsdKeyValueRow {
            key: "Extra".into(),
            value: "kept".into()
        }]
    );
    assert_eq!(answer.sheets[1].index, 2);
    assert_eq!(answer.sheets[1].sheet_name, "Plan-Sheet B");
    assert_eq!(answer.sheets[1].setup, "Monochrome");
    assert_eq!(answer.sheets[1].has_plot_port, Some(true));
    assert_eq!(answer.target.target_type, "2");
    assert_eq!(answer.target.dwf.as_deref(), Some("C:\\Out\\set.dwfx"));
    assert_eq!(answer.target.out.as_deref(), Some("C:\\Out"));
    assert!(answer.target.has_pwd);
    assert!(answer.has_pwd);
    assert_eq!(answer.block_data.len(), 2);
    assert_eq!(answer.sheet_set_properties.len(), 3);
    assert_eq!(answer.unknown_sections.len(), 1);
    assert_eq!(answer.unknown_sections[0].name, "Vendor Section");
    assert_eq!(answer.unknown_sections[0].keys[0].key, "VendorKey");

    // The password never reaches the response in any field.
    let serialized = serde_json::to_string(&answer).expect("serialize");
    assert!(!serialized.contains("fixture-secret"), "{serialized}");
    assert!(!serialized.contains("PWD"), "{serialized}");
}

#[test]
fn dsd_refusals_are_stable_and_leave_no_state_changed() {
    let session = files_session();
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());

    let error = session.dsd("broken.dsd").unwrap_err();
    assert!(error.contains("publish.dsd.missing_section"), "{error}");
    let error = session.dsd("missing.dsd").unwrap_err();
    assert!(error.contains("publish.dsd.not_found"), "{error}");
    let error = session.dsd("unreadable.dsd").unwrap_err();
    assert!(error.contains("publish.dsd.unreadable"), "{error}");
    let error = session.dsd("out.bp3").unwrap_err();
    assert!(error.contains("publish.bp3.unsupported"), "{error}");
    let error = session.dsd("out.txt").unwrap_err();
    assert!(error.contains("publish.dsd.path"), "{error}");
    let error = session.dsd("   ").unwrap_err();
    assert!(error.contains("publish.dsd.path"), "{error}");
    let error = session.dsd("bad\u{0007}.dsd").unwrap_err();
    assert!(error.contains("publish.dsd.path"), "{error}");

    let revision_after = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());
    assert_eq!(revision_before, revision_after);
}

#[test]
fn a_carrier_without_a_filesystem_answers_the_dsd_runtime_marker() {
    let session = no_files_session();
    let error = session.dsd("fixture.dsd").unwrap_err();
    assert!(error.starts_with("unsupported-runtime: dsd"), "{error}");
    assert!(error.contains("no filesystem"), "{error}");
}

#[test]
fn cad_dsd_is_a_registered_shared_read_and_not_a_drawing_command() {
    assert!(crate::session::WIRE_COMMAND_NAMES.contains(&"cad_dsd"));
    assert!(crate::session::SHARED_WIRE_COMMAND_NAMES.contains(&"cad_dsd"));
    assert!(!crate::session::admissible_names().contains(&"cad_dsd"));
    assert!(!crate::session::wire::commands().contains(&"cad_dsd"));
}
