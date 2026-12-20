//! The Plot Style Table inspector's host read (`cad_plot_style_table` /
//! `kind: "plotStyleTable"`).
//!
//! Real CTB/STB fixture bytes (60-byte header + zlib-compressed text body, the
//! format acadrust reads) are served by a test `HostResources`; the session is
//! read-only: no document revision, undo entry or plot state changes.

use super::super::*;
use super::test_support::*;

use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;
use std::path::Path;

const CTB_HEX: &str = "50494146494c4556455253494f4e5f322e302c435442564552312c636f6d70726573730d0a706d7a6c6962636f64656340a966ab5d0300005e010000789ca592c14ec3300c8639e729a2dd99d276d5b8e480103b711a708eb2c66341691225e9a0a0bd3b6ebbb1516d07e010d9fee3d8ce272b8855d03e6967f964a1df53138056ceb826d024570688acb4e83d21b7529bcee34fcbe77b122b89e25a56c905cea62591de9bf620f429551393ab85d116de40bf6c92503a7a235bd1589d2267c7ea9f84323eb9c3ce41648466073f273be28d4b22a676c8c243adace1249b1a87c3e80f50627ca34e3fb804453d5894bb2f067e9db1bc98cdcb7996a3563b05e2dc45af09ef8cae5ade15f59b366aec28b098b04dbd82d0eb5b1d52f353eedee304009697ac9b1459789912042b224edc931be4d47ae04557472a89136f417ccb3dce216d20d9175e6b6306307c5e600c56edc31946af4edb7d882d7608758c2ebf882e1fa1fb17b2e20232761e193b22cbcbbf235bdc3e3c8e98b15f33db9dd9e1e3beb229eb56150d26e768b31b428bce16f8f2ea0b599018a1";
const STB_HEX: &str = "50494146494c4556455253494f4e5f322e302c535442564552312c636f6d70726573730d0a706d7a6c6962636f6465634d6a79a296010000df000000789c6d8ec14a033110863de72942ef4ab62ad6430e0a7a122f3e401893a91d9c4dc226abaed27777d6529a160f81ffff27f07d018b1f28574ad12e9ea1c7a0d7f455c701157872155e191d7c00f19cece3ddd3cb832a1e645d83af69b0dd855190334ffb61f7c78fa5a6de3145fc447adb5417a86486c98d916ab146654ed5953a31fe286de4e9287cb148430f2c959370e81b833b3984465aaa4f2cd8f34e629f02baa6ff459713939fec3c1c7cc4406f95ee0ee07b06fffe0f77bfb7d8dda833c646c05c996e757379bb3c35690f474ad7c74aab5969abce7e0116098668";

fn unhex(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0, "even hex length");
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex pair"))
        .collect()
}

struct TableFiles;

impl HostResources for TableFiles {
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
            "fixture.ctb" => Ok(Arc::from(unhex(CTB_HEX).into_boxed_slice())),
            "fixture.stb" => Ok(Arc::from(unhex(STB_HEX).into_boxed_slice())),
            "broken.ctb" => Ok(Arc::from(b"this is not a plot style table".as_slice())),
            "wrong.stb" => Ok(Arc::from(unhex(CTB_HEX).into_boxed_slice())),
            "missing.ctb" => Err(NamedFileError::Missing("no such file".into())),
            "unreadable.ctb" => Err(NamedFileError::Unreadable("permission denied".into())),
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
    host_platform.resources = Rc::new(TableFiles);
    session_with_platform(host_platform)
}

fn no_files_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_plot_style_table_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    let request = HostReadRequest::PlotStyleTable {
        path: "fixture.ctb".into(),
    };
    assert_eq!(request.kind(), crate::plot_style::PLOT_STYLE_TABLE_KIND);
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({ "kind": "plotStyleTable", "path": "fixture.ctb" })
    );
    let decoded: HostReadRequest = serde_json::from_value(
        serde_json::json!({ "kind": "plotStyleTable", "path": "fixture.ctb" }),
    )
    .expect("decode");
    assert_eq!(decoded, request);
    assert_eq!(
        no_seam_refusal(&request),
        crate::plot_style::PLOT_STYLE_TABLE_UNSUPPORTED
    );
    assert_eq!(
        crate::plot_style::PLOT_STYLE_TABLE_UNSUPPORTED,
        "unsupported-runtime: plotStyleTable"
    );
    let answer =
        HostReadAnswer::PlotStyleTable(crate::plot_style::PlotStyleTableResponse::from_inspection(
            "fixture.ctb",
            cad_app::plot_style::PlotStyleTableInspection {
                name: "fixture.ctb".into(),
                is_stb: false,
                description: String::new(),
                scale_factor: 1.0,
                apply_factor: false,
                custom_lineweight_display_units: 0,
                lineweights: Vec::new(),
                entries: Vec::new(),
                load_warnings: Vec::new(),
            },
        ));
    assert!(matches!(answer, HostReadAnswer::PlotStyleTable(_)));
}

#[test]
fn a_real_ctb_file_is_inspected_read_only_with_real_entries() {
    let session = files_session();
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .map(|drawing| drawing.revision());
    let answer = session
        .plot_style_table("fixture.ctb")
        .expect("the CTB fixture loads");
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
    assert!(!answer.applied, "the table is never applied");
    assert_eq!(answer.path, "fixture.ctb");
    assert_eq!(answer.name, "fixture.ctb");
    assert!(!answer.is_stb);
    assert_eq!(answer.description, "Fixture colour table");
    assert_eq!(answer.scale_factor, 0.5);
    assert!(answer.apply_factor);
    assert_eq!(answer.custom_lineweight_display_units, 0);
    assert_eq!(answer.load_warnings.len(), 0);
    assert_eq!(answer.entries.len(), 255);

    let red = &answer.entries[0];
    assert_eq!(red.aci, Some(1));
    assert_eq!(red.name, "Color_1");
    assert_eq!(red.description, "Red pen");
    assert_eq!(red.color, Some([255, 0, 0]));
    assert_eq!(red.resolved_color, Some([255, 0, 0]));
    assert_eq!(red.lineweight, 2);
    // custom lineweights [0.0, 0.05, 0.18, 0.13]; code 2 picks 0.05 mm and the
    // table's apply_factor/scale_factor 0.5 halves it.
    let mm = red.lineweight_mm.expect("a resolved lineweight");
    assert!((mm - 0.025).abs() < 1e-5, "{mm}");
    assert_eq!(red.screening, 50);
    assert!((red.screening_factor - 0.5).abs() < 1e-6);
    assert!(!red.grayscale);
    assert_eq!(red.physical_pen_number, 1);
    assert_eq!(red.virtual_pen_number, 2);
    assert_eq!(red.fill_style, 73);
    assert_eq!(red.end_style, 4);
    assert_eq!(red.join_style, 5);

    let gray = &answer.entries[1];
    assert_eq!(gray.aci, Some(2));
    assert_eq!(gray.name, "Color_2");
    assert!(gray.grayscale, "color_policy bit 2 is the greyscale policy");
    assert_eq!(gray.resolved_color, Some([76, 76, 76]));
    assert_eq!(gray.lineweight, 0);
    assert_eq!(gray.lineweight_mm, None, "code 0 uses object lineweight");
    assert_eq!(gray.screening, 25);
    assert!((gray.screening_factor - 0.25).abs() < 1e-6);

    let routed = session
        .host_read(&crate::host_read::HostReadRequest::PlotStyleTable {
            path: "fixture.ctb".into(),
        })
        .expect("session serves the request");
    assert_eq!(
        routed,
        crate::host_read::HostReadAnswer::PlotStyleTable(answer)
    );
}

#[test]
fn a_real_stb_file_reports_named_entries_normal_first() {
    let session = files_session();
    let answer = session.plot_style_table("fixture.stb").expect("STB loads");
    assert!(answer.read_only);
    assert!(!answer.applied);
    assert!(answer.is_stb);
    assert_eq!(answer.description, "Named fixture");
    let names: Vec<&str> = answer.entries.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["Normal", "Black"]);

    let normal = &answer.entries[0];
    assert_eq!(normal.aci, None);
    assert_eq!(normal.lineweight, 0);
    assert_eq!(normal.lineweight_mm, None);
    assert_eq!(normal.color, None);

    let black = &answer.entries[1];
    assert_eq!(black.aci, None);
    assert_eq!(black.description, "Black pen");
    assert_eq!(black.color, Some([0, 0, 0]));
    assert_eq!(black.resolved_color, Some([0, 0, 0]));
    assert_eq!(black.color_policy, 5);
    assert!(!black.grayscale);
    assert_eq!(black.lineweight, 8);
    // Standard lineweight table entry 7 is 0.20 mm; no apply_factor scaling.
    assert_eq!(black.lineweight_mm, Some(0.20));
}

#[test]
fn a_carrier_without_a_filesystem_refuses_with_the_kind_marker() {
    let session = no_files_session();
    let error = session
        .plot_style_table("fixture.ctb")
        .expect_err("no filesystem");
    assert!(
        error.starts_with("unsupported-runtime: plotStyleTable"),
        "{error}"
    );
    assert!(
        error.contains("no filesystem"),
        "the refusal explains why: {error}"
    );
    let error = session
        .host_read(&crate::host_read::HostReadRequest::PlotStyleTable {
            path: "fixture.ctb".into(),
        })
        .expect_err("no lane");
    assert!(
        error.starts_with("unsupported-runtime: plotStyleTable"),
        "{error}"
    );
}

#[test]
fn missing_unreadable_and_wrong_extension_paths_refuse_with_stable_codes() {
    let session = files_session();
    let error = session.plot_style_table("   ").expect_err("empty path");
    assert!(error.starts_with("plotstyle.invalid_path"), "{error}");
    let error = session
        .plot_style_table("notes.txt")
        .expect_err("not a plot style table");
    assert!(error.starts_with("plotstyle.unsupported_format"), "{error}");
    let error = session
        .plot_style_table("missing.ctb")
        .expect_err("missing file");
    assert!(
        error.starts_with("plotstyle.not_found: missing.ctb: "),
        "the host reason is kept verbatim: {error}"
    );
    assert!(error.contains("no such file"), "{error}");
    let error = session
        .plot_style_table("unreadable.ctb")
        .expect_err("unreadable file");
    assert!(
        error.starts_with("plotstyle.unreadable: unreadable.ctb: "),
        "{error}"
    );
    assert!(error.contains("permission denied"), "{error}");
}

#[test]
fn corrupt_and_mistyped_files_refuse_as_invalid_or_mismatched_format() {
    let session = files_session();
    let error = session
        .plot_style_table("broken.ctb")
        .expect_err("corrupt bytes");
    assert!(error.starts_with("plotstyle.invalid_format"), "{error}");
    let error = session
        .plot_style_table("wrong.stb")
        .expect_err("CTB header named STB");
    assert!(error.starts_with("plotstyle.format_mismatch"), "{error}");
    assert!(error.contains("CTBVER1"), "{error}");
}
