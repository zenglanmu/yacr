//! The XREF Attach dialog's source-unit/path host read
//! (`cad_xref_attach_info` / `kind: "xrefAttachInfo"`).
//!
//! A test `HostResources` serves synthetic DXF/DWG bytes through the host's
//! external-reference policy (`xref_options`), so the session stays read-only
//! and filesystem-free. The read resolves the path under `check_xref_path`,
//! reads only the named source within the bounded runtime xref limit and
//! reports the real `$INSUNITS`, host unit, factor and resolved/saved paths.

use super::super::*;
use super::test_support::*;

use cad_app::host::{XrefFileSource, XrefOptions, XrefSourceError};
use cad_domain::{Unit, UnitContext};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const DWG_FIXTURE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/dwg/synthetic-four-lines.dwg"
));

fn referenced_line_dxf_with_units(insunits: i16) -> Arc<[u8]> {
    let text = format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n{insunits}\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nLINE\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
         0\nENDSEC\n0\nEOF\n"
    );
    Arc::from(text.into_bytes().into_boxed_slice())
}

fn empty_dxf_with_units(insunits: i16) -> Arc<[u8]> {
    let text = format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n{insunits}\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n"
    );
    Arc::from(text.into_bytes().into_boxed_slice())
}

struct MemorySource {
    files: HashMap<PathBuf, Arc<[u8]>>,
    reads: Mutex<Vec<PathBuf>>,
}

impl MemorySource {
    fn new(files: &[(&str, Arc<[u8]>)]) -> Self {
        let files = files
            .iter()
            .map(|(name, bytes)| (Path::new("/drawings").join(*name), Arc::clone(bytes)))
            .collect();
        Self {
            files,
            reads: Mutex::new(Vec::new()),
        }
    }

    fn read_count(&self) -> usize {
        self.reads.lock().expect("reads lock").len()
    }
}

impl XrefFileSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        self.reads
            .lock()
            .expect("reads lock")
            .push(path.to_path_buf());
        let name = path
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or_default();
        if name == "denied.dxf" {
            return Err(XrefSourceError::Unreadable(
                "permission denied: EACCES".into(),
            ));
        }
        self.files.get(path).cloned().map(Some).ok_or_else(|| {
            XrefSourceError::Missing(format!("missing in-memory file: {}", path.display()))
        })
    }
}

struct InfoFiles {
    source: Arc<MemorySource>,
    budget: u64,
}

impl HostResources for InfoFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }

    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }

    fn xref_options(&self, _core: &HostCore) -> Option<Arc<cad_app::host::XrefOptions>> {
        let source: Arc<dyn XrefFileSource> = self.source.clone();
        let mut options = XrefOptions::new(source, "/drawings");
        options.roots = vec![PathBuf::from("/drawings")];
        options.total_bytes_budget = self.budget;
        Some(Arc::new(options))
    }
}

fn info_session(files: &[(&str, Arc<[u8]>)], budget: u64) -> (CadSession, Arc<MemorySource>) {
    let source = Arc::new(MemorySource::new(files));
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = Rc::new(InfoFiles {
        source: Arc::clone(&source),
        budget,
    });
    let session = session_with_platform(host_platform);
    session
        .core
        .set_opened_source_target(Some(FileTarget::from_path("/drawings/host.dxf")));
    (session, source)
}

fn set_host_unit(session: &CadSession, unit: Unit) {
    let mut controller = session.core.controller.borrow_mut();
    let document_id = controller.document_id;
    let document = controller
        .application
        .workspace
        .documents
        .get_mut(&document_id)
        .expect("the test session has an open document");
    document.units = UnitContext {
        source: unit.clone(),
        display: unit,
        display_per_source: Some(1.0),
        decimal_places: 3,
    };
}

fn drawing_snapshot(session: &CadSession) -> (u64, usize, usize) {
    let controller = session.core.controller.borrow();
    let drawing = controller
        .drawing()
        .expect("the test session starts with its demo document");
    (
        drawing.revision().0,
        drawing.entities().count(),
        drawing.layers().count(),
    )
}

#[test]
fn the_xref_attach_info_row_is_a_registered_shared_read_not_a_command() {
    assert!(WIRE_COMMAND_NAMES.contains(&"cad_xref_attach_info"));
    assert!(SHARED_WIRE_COMMAND_NAMES.contains(&"cad_xref_attach_info"));
    assert!(!admissible_names().contains(&"cad_xref_attach_info"));
    assert_eq!(
        crate::xref_attach_info::XREF_ATTACH_INFO_KIND,
        "xrefAttachInfo"
    );
    assert_eq!(
        crate::xref_attach_info::XREF_ATTACH_INFO_UNSUPPORTED,
        "unsupported-runtime: xrefAttachInfo"
    );
    let _ = crate::session::host_read::xref_attach_info;
}

#[test]
fn a_relative_dxf_reports_its_real_unit_host_unit_factor_and_paths_read_only() {
    let (session, source) = info_session(
        &[
            ("refs/inch.dxf", referenced_line_dxf_with_units(1)),
            ("refs/mm.dxf", referenced_line_dxf_with_units(4)),
            ("refs/unknown.dxf", referenced_line_dxf_with_units(0)),
            ("mm.dxf", referenced_line_dxf_with_units(4)),
        ],
        64 * 1024 * 1024,
    );
    set_host_unit(&session, Unit::Millimeter);
    let before = drawing_snapshot(&session);

    let answer = session
        .xref_attach_info("  refs/inch.dxf  ", "relative")
        .expect("relative attach info");
    assert!(answer.read_only);
    assert_eq!(answer.path, "refs/inch.dxf");
    assert_eq!(answer.path_type, "relative");
    assert_eq!(answer.source_unit, "in");
    assert_eq!(answer.host_unit, "mm");
    assert_eq!(answer.format.as_deref(), Some("dxf"));
    assert_eq!(
        answer.resolved_path.as_deref(),
        Some("/drawings/refs/inch.dxf")
    );
    assert_eq!(answer.found_in.as_deref(), Some("/drawings/refs"));
    assert_eq!(answer.saved_path.as_deref(), Some("refs/inch.dxf"));
    let preview = answer.preview.as_ref().expect("real linework preview");
    assert_eq!(preview.entity_count, 1);
    assert_eq!(preview.segment_count, 1);
    assert!(!preview.truncated);
    assert_eq!(preview.bounds, [0.0, 0.0, 1.0, 0.0]);
    assert_eq!(preview.paths.len(), 1);
    assert!(!preview.paths[0].closed);
    assert_eq!(preview.paths[0].points, vec![[0.0, 0.5], [1.0, 0.5]]);
    assert!(
        answer.factor_known,
        "inch to millimetre is a known conversion"
    );
    let factor = answer.factor.expect("known factor");
    assert!((factor - 25.4).abs() < 1e-9, "factor was {factor}");
    assert_eq!(source.read_count(), 1, "only the named source file is read");
    assert_eq!(
        drawing_snapshot(&session),
        before,
        "a source info read never changes the open drawing"
    );

    let routed = session
        .host_read(&crate::host_read::HostReadRequest::XrefAttachInfo {
            path: "refs/inch.dxf".into(),
            path_type: "relative".into(),
        })
        .expect("session serves the request");
    assert_eq!(
        routed,
        crate::host_read::HostReadAnswer::XrefAttachInfo(answer)
    );
}

#[test]
fn absolute_source_paths_are_stored_relative_under_the_host_folder() {
    let (session, _source) = info_session(
        &[("refs/mm.dxf", referenced_line_dxf_with_units(4))],
        64 * 1024 * 1024,
    );
    set_host_unit(&session, Unit::Meter);
    let answer = session
        .xref_attach_info("/drawings/refs/mm.dxf", "relative")
        .expect("absolute path under the host folder");
    assert_eq!(answer.source_unit, "mm");
    assert_eq!(answer.host_unit, "m");
    assert_eq!(answer.saved_path.as_deref(), Some("refs/mm.dxf"));
    assert_eq!(
        answer.resolved_path.as_deref(),
        Some("/drawings/refs/mm.dxf")
    );
    let factor = answer.factor.expect("known factor");
    assert!((factor - 0.001).abs() < 1e-12, "factor was {factor}");
}

#[test]
fn unknown_units_and_no_path_never_guess_a_factor_or_path() {
    let (session, source) = info_session(
        &[
            ("refs/mm.dxf", referenced_line_dxf_with_units(4)),
            ("refs/unknown.dxf", referenced_line_dxf_with_units(0)),
        ],
        64 * 1024 * 1024,
    );
    set_host_unit(&session, Unit::Millimeter);

    let unknown = session
        .xref_attach_info("refs/unknown.dxf", "relative")
        .expect("unitless source still reports its path");
    assert_eq!(unknown.source_unit, "unknown");
    assert_eq!(unknown.host_unit, "mm");
    assert_eq!(unknown.factor, None);
    assert!(!unknown.factor_known);
    assert_eq!(
        unknown.resolved_path.as_deref(),
        Some("/drawings/refs/unknown.dxf")
    );

    set_host_unit(&session, Unit::DrawingUnits);
    let unknown_host = session
        .xref_attach_info("refs/mm.dxf", "relative")
        .expect("known source with unknown host");
    assert_eq!(unknown_host.source_unit, "mm");
    assert_eq!(unknown_host.host_unit, "unknown");
    assert_eq!(unknown_host.factor, None);
    assert!(!unknown_host.factor_known);

    let reads_before = source.read_count();
    let none = session
        .xref_attach_info("refs/mm.dxf", "none")
        .expect("No path never reads the source");
    assert!(none.read_only);
    assert_eq!(none.path_type, "none");
    assert_eq!(none.resolved_path, None);
    assert_eq!(none.found_in, None);
    assert_eq!(none.saved_path, None);
    assert_eq!(none.format, None);
    assert_eq!(none.source_unit, "unknown");
    assert_eq!(none.host_unit, "unknown");
    assert_eq!(none.factor, None);
    assert!(!none.factor_known);
    assert_eq!(none.preview, None, "No path never previews the source");
    assert_eq!(
        source.read_count(),
        reads_before,
        "No path does not touch the source file"
    );
}

#[test]
fn an_empty_source_has_no_preview_instead_of_an_invented_sketch() {
    let (session, source) =
        info_session(&[("empty.dxf", empty_dxf_with_units(4))], 64 * 1024 * 1024);
    set_host_unit(&session, Unit::Millimeter);
    let answer = session
        .xref_attach_info("empty.dxf", "full")
        .expect("empty source still reports its unit and paths");
    assert_eq!(answer.source_unit, "mm");
    assert_eq!(answer.format.as_deref(), Some("dxf"));
    assert_eq!(
        answer.preview, None,
        "no drawable linework answers no preview"
    );
    assert_eq!(source.read_count(), 1);
}

#[test]
fn missing_unreadable_large_bad_format_invalid_path_and_old_host_refuse_by_code() {
    let (session, source) = info_session(
        &[
            ("refs/mm.dxf", referenced_line_dxf_with_units(4)),
            ("notes.txt", Arc::from(b"not a drawing".as_slice())),
            ("junk.dxf", Arc::from(b"not a drawing at all".as_slice())),
            ("large.dxf", referenced_line_dxf_with_units(4)),
        ],
        64 * 1024 * 1024,
    );
    set_host_unit(&session, Unit::Millimeter);

    let error = session
        .xref_attach_info("missing.dxf", "full")
        .expect_err("missing source");
    assert!(error.starts_with("xref.attach_info_missing: "), "{error}");
    assert!(error.contains("missing.dxf"), "{error}");

    let error = session
        .xref_attach_info("denied.dxf", "full")
        .expect_err("unreadable source");
    assert!(
        error.starts_with("xref.attach_info_unreadable: "),
        "{error}"
    );
    assert!(error.contains("permission denied"), "{error}");

    let error = session
        .xref_attach_info("notes.txt", "full")
        .expect_err("not a drawing name");
    assert!(
        error.starts_with("xref.attach_info_unsupported_format: "),
        "{error}"
    );
    assert!(error.contains("notes.txt"), "{error}");

    let error = session
        .xref_attach_info("junk.dxf", "full")
        .expect_err("junk bytes");
    assert!(
        error.starts_with("xref.attach_info_unsupported_format: "),
        "{error}"
    );

    let reads_before_syntax = source.read_count();
    for bad in ["", "   ", "refs/bad\u{0007}.dxf"] {
        let error = session
            .xref_attach_info(bad, "full")
            .expect_err("invalid path");
        assert!(
            error.starts_with("xref.attach_info_invalid_path: "),
            "{bad:?}: {error}"
        );
    }
    for unsupported in [
        "https://example.com/plan.dxf",
        "file:///drawings/plan.dxf",
        "//server/share/plan.dxf",
        "\\\\server\\share\\plan.dxf",
        "/elsewhere/plan.dxf",
        "../plan.dxf",
    ] {
        let error = session
            .xref_attach_info(unsupported, "full")
            .expect_err("unsupported path");
        assert!(
            error.starts_with("xref.attach_info_unsupported_path: "),
            "{unsupported}: {error}"
        );
    }
    let error = session
        .xref_attach_info("refs/mm.dxf", "bogus")
        .expect_err("unknown path type");
    assert!(
        error.starts_with("xref.attach_info_invalid_path_type: "),
        "{error}"
    );
    assert_eq!(
        source.read_count(),
        reads_before_syntax,
        "syntax refusals read nothing"
    );

    // The old-host default: a HostResources with no external-reference policy.
    let old = super::test_support::session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = old
        .xref_attach_info("refs/mm.dxf", "relative")
        .expect_err("old host has no source");
    assert!(
        error.starts_with("unsupported-runtime: xrefAttachInfo"),
        "{error}"
    );
    assert!(
        error.contains("no external-reference file source"),
        "{error}"
    );

    // A tight tree budget refuses the source as too large before parsing.
    let (tight, tight_source) =
        info_session(&[("large.dxf", referenced_line_dxf_with_units(4))], 4);
    let error = tight
        .xref_attach_info("large.dxf", "full")
        .expect_err("over budget");
    assert!(error.starts_with("xref.attach_info_too_large: "), "{error}");
    assert!(error.contains("limit is 4 bytes"), "{error}");
    assert_eq!(
        tight_source.read_count(),
        1,
        "one read, refused before parse"
    );
}

#[test]
fn a_dwg_source_reports_its_format_paths_and_unknown_unit_without_guessing() {
    let (session, _source) = info_session(
        &[("four-lines.dwg", Arc::from(DWG_FIXTURE))],
        64 * 1024 * 1024,
    );
    set_host_unit(&session, Unit::Millimeter);
    let answer = session
        .xref_attach_info("four-lines.dwg", "full")
        .expect("DWG source info");
    assert_eq!(answer.format.as_deref(), Some("dwg"));
    assert_eq!(
        answer.resolved_path.as_deref(),
        Some("/drawings/four-lines.dwg")
    );
    assert_eq!(answer.found_in.as_deref(), Some("/drawings"));
    assert_eq!(answer.saved_path.as_deref(), Some("four-lines.dwg"));
    assert_eq!(answer.source_unit, "unknown");
    assert_eq!(answer.host_unit, "mm");
    assert_eq!(answer.factor, None);
    assert!(!answer.factor_known);
}
