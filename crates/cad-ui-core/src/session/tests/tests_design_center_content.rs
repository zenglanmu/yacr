//! The DesignCenter content-index host read (`cad_designcenter_content` /
//! `kind: "designCenterContent"`).
//!
//! A test `HostResources` serves real committed DXF/DWG fixture bytes; the
//! session stays read-only and filesystem-free: it validates the path, asks the
//! host's bounded drawing bridge for the bytes and projects the temporary
//! import's definitions. Missing, unreadable, too-large, unsupported-format and
//! corrupt cases keep distinct stable `designcenter.*` codes, and a carrier
//! without a filesystem answers `unsupported-runtime: designCenterContent`.

use super::super::*;
use super::test_support::*;

use crate::design_center::{DESIGN_CENTER_CONTENT_MAX_ROWS, DESIGN_CENTER_CONTENT_UNSUPPORTED};
use cad_host::{HostCore, HostDrawingFileError, HostResources};
use cad_platform::NamedFileError;
use std::path::Path;

const DXF_FIXTURE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/dxf/qcad-examples/linetypes.dxf"
));
const DWG_FIXTURE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/dwg/synthetic-four-lines.dwg"
));

/// A minimal synthetic DXF whose LAYER table holds 205 named layers (more than
/// the host read's per-category row cap).
fn many_layers_dxf() -> Vec<u8> {
    let mut text = String::from(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n",
    );
    for index in 0..205 {
        text.push_str(&format!(
            "0\nLAYER\n2\nL{index:03}\n70\n0\n62\n7\n6\nContinuous\n"
        ));
    }
    text.push_str("0\nENDTAB\n0\nENDSEC\n0\nEOF\n");
    text.into_bytes()
}

struct ContentFiles;

impl HostResources for ContentFiles {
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
            "linetypes.dxf" => Ok(Arc::from(DXF_FIXTURE)),
            "four-lines.dwg" => Ok(Arc::from(DWG_FIXTURE)),
            "many-layers.dxf" => Ok(Arc::from(many_layers_dxf().into_boxed_slice())),
            "corrupt.dxf" => Ok(Arc::from(&DXF_FIXTURE[..DXF_FIXTURE.len() / 2])),
            "junk.dxf" => Ok(Arc::from(b"not a drawing at all".as_slice())),
            "missing.dwg" => Err(NamedFileError::Missing("no such file: missing.dwg".into())),
            "denied.dwg" => Err(NamedFileError::Unreadable(
                "permission denied: EACCES".into(),
            )),
            _ => Err(NamedFileError::Missing("no such file".into())),
        }
    }
    fn read_named_drawing_file(
        &self,
        path: &Path,
        max_bytes: u64,
    ) -> Result<Arc<[u8]>, HostDrawingFileError> {
        let name = path
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or_default();
        if name == "huge.dwg" {
            return Err(HostDrawingFileError::TooLarge {
                size: max_bytes + 1,
                limit: max_bytes,
            });
        }
        match self.read_named_file(path) {
            Ok(bytes) => Ok(bytes),
            Err(NamedFileError::Unavailable) => Err(HostDrawingFileError::Unavailable),
            Err(NamedFileError::Missing(reason)) => Err(HostDrawingFileError::Missing(reason)),
            Err(NamedFileError::Unreadable(reason)) => {
                Err(HostDrawingFileError::Unreadable(reason))
            }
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
    host_platform.resources = Rc::new(ContentFiles);
    session_with_platform(host_platform)
}

fn no_files_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_design_center_content_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::design_center::DESIGN_CENTER_CONTENT_KIND;
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    let request = HostReadRequest::DesignCenterContent {
        path: "/work/drawings/plan.dwg".into(),
    };
    assert_eq!(request.kind(), DESIGN_CENTER_CONTENT_KIND);
    assert_eq!(DESIGN_CENTER_CONTENT_KIND, "designCenterContent");
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        serde_json::json!({ "kind": "designCenterContent", "path": "/work/drawings/plan.dwg" })
    );
    let decoded: HostReadRequest = serde_json::from_value(serde_json::json!({
        "kind": "designCenterContent",
        "path": "/work/drawings/plan.dwg"
    }))
    .expect("decode");
    assert_eq!(decoded, request);
    let missing = serde_json::from_str::<HostReadRequest>(r#"{"kind":"designCenterContent"}"#)
        .expect_err("a missing path is refused");
    assert!(missing.to_string().contains("path"), "{missing}");
    assert_eq!(no_seam_refusal(&request), DESIGN_CENTER_CONTENT_UNSUPPORTED);
    assert_eq!(
        DESIGN_CENTER_CONTENT_UNSUPPORTED,
        "unsupported-runtime: designCenterContent"
    );
    let answer = HostReadAnswer::DesignCenterContent(
        crate::design_center::DesignCenterContentResponse::from_inspection(
            "/work/drawings/plan.dwg",
            cad_app::design_center::DesignCenterContentInspection {
                format: "dwg".into(),
                blocks: Vec::new(),
                layers: Vec::new(),
                linetypes: Vec::new(),
                text_styles: Vec::new(),
                dim_styles: Vec::new(),
                counts: Default::default(),
                truncated: false,
            },
        ),
    );
    assert!(matches!(answer, HostReadAnswer::DesignCenterContent(_)));

    // The wire row exists on both transports; it is a read row, not a CAD
    // command in the router's admissible vocabulary.
    assert!(crate::session::WIRE_COMMAND_NAMES.contains(&"cad_designcenter_content"));
    assert!(crate::session::SHARED_WIRE_COMMAND_NAMES.contains(&"cad_designcenter_content"));
    assert!(!crate::session::admissible_names().contains(&"cad_designcenter_content"));
}

#[test]
fn a_real_dxf_fixture_is_indexed_read_only_without_touching_the_drawing() {
    let session = files_session();
    // The shared test session starts with its demo document; a content read
    // must leave that document (revision, entities, layers) untouched rather
    // than replace or create a second one.
    let snapshot_before = {
        let controller = session.core.controller.borrow();
        let drawing = controller
            .drawing()
            .expect("the test session starts with its demo document");
        (
            drawing.revision(),
            drawing.entities().count(),
            drawing.layers().count(),
        )
    };
    let answer = session
        .design_center_content("  /work/drawings/linetypes.dxf  ")
        .expect("the DXF fixture indexes");
    let snapshot_after = {
        let controller = session.core.controller.borrow();
        let drawing = controller
            .drawing()
            .expect("the open document is still there");
        (
            drawing.revision(),
            drawing.entities().count(),
            drawing.layers().count(),
        )
    };

    assert_eq!(
        snapshot_before, snapshot_after,
        "a content read never writes, replaces or creates the session document"
    );
    assert!(answer.read_only, "the answer declares itself read-only");
    assert_eq!(answer.path, "/work/drawings/linetypes.dxf");
    assert_eq!(answer.format, "dxf");
    assert!(!answer.truncated);
    assert!(
        !answer.layers.is_empty(),
        "the real layer table is projected"
    );
    assert_eq!(answer.counts.layers, answer.layers.len());
    assert_eq!(answer.counts.linetypes, answer.linetypes.len());
    assert!(
        answer.linetypes.iter().any(|row| row.name == "Continuous"),
        "the fixture's real linetypes are present"
    );

    let routed = session
        .host_read(&crate::host_read::HostReadRequest::DesignCenterContent {
            path: "/work/drawings/linetypes.dxf".into(),
        })
        .expect("session serves the request");
    assert_eq!(
        routed,
        crate::host_read::HostReadAnswer::DesignCenterContent(answer)
    );
}

#[test]
fn a_real_dwg_fixture_is_indexed() {
    let session = files_session();
    let answer = session
        .design_center_content("/work/drawings/four-lines.dwg")
        .expect("the DWG fixture indexes");
    assert!(answer.read_only);
    assert_eq!(answer.format, "dwg");
    assert!(answer.layers.iter().any(|row| row.name == "0"));
    assert_eq!(answer.counts.layers, answer.layers.len());
    assert!(!answer.truncated);
}

#[test]
fn more_rows_than_the_cap_sets_truncated_and_keeps_the_real_totals() {
    let session = files_session();
    let answer = session
        .design_center_content("/work/drawings/many-layers.dxf")
        .expect("a large layer table still indexes");
    assert!(answer.truncated, "the row cap is reported");
    assert_eq!(answer.layers.len(), DESIGN_CENTER_CONTENT_MAX_ROWS);
    assert!(
        answer.counts.layers > answer.layers.len(),
        "counts keep the real total, not the visible rows"
    );
}

#[test]
fn invalid_url_unc_and_non_drawing_paths_refuse_by_name() {
    let session = files_session();
    let error = session
        .design_center_content("   ")
        .expect_err("empty path");
    assert!(error.starts_with("designcenter.invalid_path"), "{error}");
    assert!(error.contains("no drawing path"), "{error}");

    let error = session
        .design_center_content("/work/\u{0007}drawings/plan.dwg")
        .expect_err("control character");
    assert!(error.starts_with("designcenter.invalid_path"), "{error}");
    assert!(error.contains("control character"), "{error}");

    for url in [
        "https://example.com/plan.dwg",
        "file:///work/drawings/plan.dwg",
    ] {
        let error = session.design_center_content(url).expect_err("URL path");
        assert!(
            error.starts_with("designcenter.unsupported_path"),
            "{error}"
        );
        assert!(error.contains("URL"), "{error}");
    }
    for network in ["//server/share/plan.dwg", "\\\\server\\share\\plan.dwg"] {
        let error = session
            .design_center_content(network)
            .expect_err("UNC path");
        assert!(
            error.starts_with("designcenter.unsupported_path"),
            "{error}"
        );
        assert!(error.contains("UNC"), "{error}");
    }

    let error = session
        .design_center_content("/work/notes.txt")
        .expect_err("not a drawing path");
    assert!(
        error.starts_with("designcenter.unsupported_format"),
        "{error}"
    );
    assert!(error.contains("notes.txt"), "{error}");
}

#[test]
fn missing_unreadable_too_large_and_corrupt_drawings_refuse_with_stable_codes() {
    let session = files_session();

    let error = session
        .design_center_content("/work/missing.dwg")
        .expect_err("missing drawing");
    assert!(
        error.starts_with("designcenter.path_missing: /work/missing.dwg: "),
        "the host reason is kept verbatim: {error}"
    );
    assert!(error.contains("no such file"), "{error}");

    let error = session
        .design_center_content("/work/denied.dwg")
        .expect_err("unreadable drawing");
    assert!(
        error.starts_with("designcenter.unreadable: /work/denied.dwg: "),
        "{error}"
    );
    assert!(error.contains("permission denied"), "{error}");

    let error = session
        .design_center_content("/work/huge.dwg")
        .expect_err("too large");
    assert!(
        error.starts_with("designcenter.too_large: /work/huge.dwg is "),
        "{error}"
    );
    assert!(error.contains("limit"), "{error}");

    let error = session
        .design_center_content("/work/corrupt.dxf")
        .expect_err("truncated DXF");
    assert!(
        error.starts_with("designcenter.invalid_drawing"),
        "a broken stream is not an empty success: {error}"
    );

    let error = session
        .design_center_content("/work/junk.dxf")
        .expect_err("non-drawing bytes");
    assert!(
        error.starts_with("designcenter.unsupported_format"),
        "{error}"
    );
}

#[test]
fn a_carrier_without_a_filesystem_refuses_with_the_kind_marker() {
    let session = no_files_session();
    let error = session
        .design_center_content("/work/drawings/plan.dwg")
        .expect_err("no filesystem");
    assert!(
        error.starts_with("unsupported-runtime: designCenterContent"),
        "{error}"
    );
    assert!(
        error.contains("no filesystem"),
        "the refusal explains why: {error}"
    );
    let error = session
        .host_read(&crate::host_read::HostReadRequest::DesignCenterContent {
            path: "/work/drawings/plan.dwg".into(),
        })
        .expect_err("no lane");
    assert!(
        error.starts_with("unsupported-runtime: designCenterContent"),
        "{error}"
    );
}
