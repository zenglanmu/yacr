//! The read-only XREF Attach source-unit/path inspection.
//!
//! Synthetic DXF/DWG documents are written by acadrust itself, so the source
//! units come from a real parsed header. The in-memory xref source records
//! every read, which pins that refusals happen before any file access.

use super::*;
use crate::xref_attach_info::{
    inspect_xref_attach_source, XrefAttachSourceError, XREF_ATTACH_INFO_MAX_BYTES,
};
use cad_db::XrefPathType;
use cad_domain::Unit;

fn unit_dxf(code: i16) -> Arc<[u8]> {
    let mut document = acadrust::CadDocument::new();
    document.header.insertion_units = code;
    document
        .add_entity(EntityType::Line(acadrust::entities::Line::from_coords(
            0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
        )))
        .expect("add line");
    dxf_bytes(&document)
}

fn unit_dwg(code: i16) -> Arc<[u8]> {
    let mut document = acadrust::CadDocument::new();
    document.header.insertion_units = code;
    document
        .add_entity(EntityType::Line(acadrust::entities::Line::from_coords(
            0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
        )))
        .expect("add line");
    let bytes = acadrust::DwgWriter::write_to_vec(&document).expect("synthetic DWG writes");
    Arc::from(bytes.into_boxed_slice())
}

fn memory_source(files: &[(&str, Arc<[u8]>)]) -> Arc<MemorySource> {
    Arc::new(MemorySource::new(files))
}

struct UnreadableSource;

impl XrefFileSource for UnreadableSource {
    fn read(&self, _path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        Err(XrefSourceError::Unreadable(
            "permission denied: EACCES".into(),
        ))
    }
}

struct BrowserSource;

impl XrefFileSource for BrowserSource {
    fn read(&self, _path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        Ok(None)
    }
}

#[test]
fn the_source_limit_matches_the_runtime_xref_file_bound() {
    assert_eq!(XREF_ATTACH_INFO_MAX_BYTES, RUNTIME_XREF_MAX_FILE_BYTES);
}

#[test]
fn a_full_path_reads_the_real_dxf_unit_resolved_path_and_folder() {
    let source = memory_source(&[("mm.dxf", unit_dxf(4))]);
    let options = Arc::new(options(Arc::clone(&source)));
    let info = inspect_xref_attach_source(
        XrefPathType::Full,
        "mm.dxf",
        Some(&options),
        Some(Path::new("/drawings/host.dxf")),
    )
    .expect("full path read");
    assert_eq!(info.format, "dxf");
    assert_eq!(info.units.source, Unit::Millimeter);
    assert_eq!(info.saved_path, "mm.dxf");
    assert_eq!(info.resolved_path, "/drawings/mm.dxf");
    assert_eq!(info.found_in.as_deref(), Some("/drawings"));
    assert_eq!(source.read_count(), 1, "only the one source file is read");
}

#[test]
fn a_relative_path_resolves_against_the_host_folder_and_stores_the_relative_spelling() {
    let source = memory_source(&[
        ("refs/inch.dxf", unit_dxf(1)),
        ("refs/unknown.dxf", unit_dxf(0)),
    ]);
    let options = Arc::new(options(Arc::clone(&source)));
    let host = Path::new("/drawings/host.dxf");

    let info = inspect_xref_attach_source(
        XrefPathType::Relative,
        "refs/inch.dxf",
        Some(&options),
        Some(host),
    )
    .expect("relative path read");
    assert_eq!(info.units.source, Unit::Inch);
    assert_eq!(info.saved_path, "refs/inch.dxf");
    assert_eq!(info.resolved_path, "/drawings/refs/inch.dxf");
    assert_eq!(info.found_in.as_deref(), Some("/drawings/refs"));

    let absolute = inspect_xref_attach_source(
        XrefPathType::Relative,
        "/drawings/refs/inch.dxf",
        Some(&options),
        Some(host),
    )
    .expect("absolute path under the host folder");
    assert_eq!(
        absolute.saved_path, "refs/inch.dxf",
        "an absolute path under the host folder is stored relative"
    );
    assert_eq!(absolute.resolved_path, "/drawings/refs/inch.dxf");

    let unknown = inspect_xref_attach_source(
        XrefPathType::Relative,
        "refs/unknown.dxf",
        Some(&options),
        Some(host),
    )
    .expect("unitless source still reports its path");
    assert_eq!(unknown.units.source, Unit::DrawingUnits);
    assert_eq!(unknown.units.display_per_source, None);
}

#[test]
fn a_dwg_source_reports_its_header_unit_through_the_importer_reader() {
    let source = memory_source(&[("plan.dwg", unit_dwg(5))]);
    let options = Arc::new(options(Arc::clone(&source)));
    let info = inspect_xref_attach_source(
        XrefPathType::Full,
        "plan.dwg",
        Some(&options),
        Some(Path::new("/drawings/host.dxf")),
    )
    .expect("DWG source read");
    assert_eq!(info.format, "dwg");
    assert_eq!(info.units.source, Unit::Centimeter);
    assert_eq!(info.resolved_path, "/drawings/plan.dwg");
}

#[test]
fn relative_paths_without_a_host_folder_refuse_before_reading() {
    let source = memory_source(&[("refs/site.dxf", unit_dxf(4))]);
    let options = Arc::new(options(Arc::clone(&source)));
    for host in [None, Some(Path::new("host.dxf"))] {
        let error = inspect_xref_attach_source(
            XrefPathType::Relative,
            "refs/site.dxf",
            Some(&options),
            host,
        )
        .expect_err("no host folder");
        assert!(
            matches!(error, XrefAttachSourceError::UnsupportedPath(_)),
            "{error:?}"
        );
    }
    assert_eq!(source.read_count(), 0);
}

#[test]
fn browser_missing_unreadable_budget_cycle_and_bad_bytes_keep_distinct_refusals() {
    let browser = memory_source(&[]);
    let browser_source: Arc<dyn XrefFileSource> = Arc::new(BrowserSource);
    let browser_options = Arc::new(XrefOptions::new(browser_source, DIR));
    let error =
        inspect_xref_attach_source(XrefPathType::Full, "plan.dxf", Some(&browser_options), None)
            .expect_err("browser has no source");
    assert_eq!(error, XrefAttachSourceError::UnsupportedRuntime);

    let missing_options = Arc::new(options(Arc::clone(&browser)));
    let error = inspect_xref_attach_source(
        XrefPathType::Full,
        "missing.dxf",
        Some(&missing_options),
        None,
    )
    .expect_err("missing source");
    assert!(
        matches!(error, XrefAttachSourceError::Missing(_)),
        "{error:?}"
    );

    let unreadable: Arc<dyn XrefFileSource> = Arc::new(UnreadableSource);
    let mut unreadable_options = XrefOptions::new(unreadable, DIR);
    unreadable_options.roots = vec![PathBuf::from(DIR)];
    let error = inspect_xref_attach_source(
        XrefPathType::Full,
        "denied.dxf",
        Some(&Arc::new(unreadable_options)),
        None,
    )
    .expect_err("unreadable source");
    assert!(
        matches!(error, XrefAttachSourceError::Unreadable(_)),
        "{error:?}"
    );

    let large = memory_source(&[("large.dxf", unit_dxf(4))]);
    let mut tight_options = XrefOptions::new(Arc::clone(&large) as Arc<dyn XrefFileSource>, DIR);
    tight_options.roots = vec![PathBuf::from(DIR)];
    tight_options.total_bytes_budget = 4;
    let error = inspect_xref_attach_source(
        XrefPathType::Full,
        "large.dxf",
        Some(&Arc::new(tight_options)),
        None,
    )
    .expect_err("over the tree budget");
    match error {
        XrefAttachSourceError::TooLarge { size, limit } => {
            assert!(size > 4);
            assert_eq!(limit, 4);
        }
        other => panic!("expected TooLarge, got {other:?}"),
    }

    let cycle_source = memory_source(&[("host.dxf", unit_dxf(4))]);
    let cycle_options = Arc::new(options(Arc::clone(&cycle_source)));
    let error = inspect_xref_attach_source(
        XrefPathType::Relative,
        "host.dxf",
        Some(&cycle_options),
        Some(Path::new("/drawings/host.dxf")),
    )
    .expect_err("self reference");
    assert_eq!(error, XrefAttachSourceError::Cycle);
    assert_eq!(cycle_source.read_count(), 0);

    let junk = memory_source(&[("junk.dxf", Arc::from(b"not a drawing at all".as_slice()))]);
    let junk_options = Arc::new(options(Arc::clone(&junk)));
    let error =
        inspect_xref_attach_source(XrefPathType::Full, "junk.dxf", Some(&junk_options), None)
            .expect_err("junk bytes");
    assert!(
        matches!(error, XrefAttachSourceError::UnsupportedFormat(_)),
        "{error:?}"
    );
}

#[test]
fn invalid_unsupported_and_none_inputs_refuse_before_any_read() {
    let source = Arc::new(MemorySource::failing());
    let full_options = Arc::new(options(Arc::clone(&source)));
    let error = inspect_xref_attach_source(XrefPathType::Full, "   ", Some(&full_options), None)
        .expect_err("empty path");
    assert!(
        matches!(error, XrefAttachSourceError::InvalidPath(_)),
        "{error:?}"
    );
    let error = inspect_xref_attach_source(
        XrefPathType::Full,
        "refs/bad\u{0007}.dxf",
        Some(&full_options),
        None,
    )
    .expect_err("control character");
    assert!(
        matches!(error, XrefAttachSourceError::InvalidPath(_)),
        "{error:?}"
    );
    for path in [
        "https://example.com/plan.dxf",
        "file:///drawings/plan.dxf",
        "//server/share/plan.dxf",
        "\\\\server\\share\\plan.dxf",
        "../plan.dxf",
        "/elsewhere/plan.dxf",
    ] {
        let error = inspect_xref_attach_source(XrefPathType::Full, path, Some(&full_options), None)
            .expect_err("refused path");
        assert!(
            matches!(error, XrefAttachSourceError::UnsupportedPath(_)),
            "{path}: {error:?}"
        );
    }
    let error =
        inspect_xref_attach_source(XrefPathType::Full, "notes.txt", Some(&full_options), None)
            .expect_err("wrong extension");
    assert!(
        matches!(error, XrefAttachSourceError::UnsupportedFormat(_)),
        "{error:?}"
    );
    let error =
        inspect_xref_attach_source(XrefPathType::None, "plan.dxf", Some(&full_options), None)
            .expect_err("No path never reads");
    assert!(
        matches!(error, XrefAttachSourceError::InvalidPath(_)),
        "{error:?}"
    );
    let error = inspect_xref_attach_source(XrefPathType::Full, "plan.dxf", None, None)
        .expect_err("no host source");
    assert_eq!(error, XrefAttachSourceError::UnsupportedRuntime);
    assert_eq!(source.read_count(), 0);

    // The tail of a valid DXF is a corrupt drawing, not an empty success.
    let mut cut = unit_dxf(4).to_vec();
    cut.truncate(cut.len() / 2);
    let cut_source = memory_source(&[("cut.dxf", Arc::from(cut.into_boxed_slice()))]);
    let cut_options = Arc::new(options(Arc::clone(&cut_source)));
    let error = inspect_xref_attach_source(XrefPathType::Full, "cut.dxf", Some(&cut_options), None)
        .expect_err("truncated source");
    assert!(
        matches!(error, XrefAttachSourceError::InvalidDrawing(_)),
        "{error:?}"
    );
}
