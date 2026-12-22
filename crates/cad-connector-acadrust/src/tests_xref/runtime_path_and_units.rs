//! Runtime path-type resolution (`-XREF ATTACH`/`PATH`/`RELOAD`) and the
//! source-unit → host-unit conversion factor.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::XrefPathType;
use cad_domain::Unit;

fn site_source() -> Arc<MemorySource> {
    Arc::new(MemorySource::new(&[
        ("site.dxf", dxf_bytes(&reference_line_doc("0", 1.0))),
        ("refs/site.dxf", dxf_bytes(&reference_line_doc("0", 2.0))),
    ]))
}

fn expect_load_error(
    result: Result<(String, LoadedRuntimeXref), RuntimeXrefLoadError>,
    context: &str,
) -> RuntimeXrefLoadError {
    match result {
        Ok(_) => panic!("{context}: expected a load error"),
        Err(error) => error,
    }
}

#[test]
fn a_relative_path_resolves_against_the_host_directory_and_is_stored_relative() {
    let source = site_source();
    let options = Arc::new(options(Arc::clone(&source)));
    let host = PathBuf::from("/drawings/host.dxf");
    let (saved, loaded) = load_runtime_xref_with_path_type(
        XrefPathType::Relative,
        "site.dxf",
        Some(&options),
        Some(&host),
    )
    .expect("relative load succeeds");
    assert_eq!(saved, "site.dxf", "the typed relative spelling is stored");
    assert_eq!(loaded.normalized_path, "/drawings/site.dxf");
    assert_eq!(source.read_count(), 1);
}

#[test]
fn a_relative_path_type_stores_an_absolute_path_under_the_host_directory_as_relative() {
    let source = site_source();
    let options = Arc::new(options(Arc::clone(&source)));
    let host = PathBuf::from("/drawings/host.dxf");
    let (saved, loaded) = load_runtime_xref_with_path_type(
        XrefPathType::Relative,
        "/drawings/refs/site.dxf",
        Some(&options),
        Some(&host),
    )
    .expect("relative load succeeds");
    assert_eq!(
        saved, "refs/site.dxf",
        "an absolute path under the host directory is stored relative"
    );
    assert_eq!(loaded.normalized_path, "/drawings/refs/site.dxf");
}

#[test]
fn a_relative_path_type_without_a_host_directory_is_refused() {
    let source = site_source();
    let options = Arc::new(options(Arc::clone(&source)));
    for host in [None, Some(Path::new("host.dxf"))] {
        let error = expect_load_error(
            load_runtime_xref_with_path_type(
                XrefPathType::Relative,
                "site.dxf",
                Some(&options),
                host,
            ),
            "no host directory refuses",
        );
        assert_eq!(error, RuntimeXrefLoadError::RelativeNoHost);
    }
    assert_eq!(source.read_count(), 0, "nothing was read");
}

#[test]
fn a_relative_path_type_refuses_an_absolute_path_outside_the_host_directory() {
    let source = site_source();
    let options = Arc::new(options(Arc::clone(&source)));
    let host = PathBuf::from("/drawings/host.dxf");
    let error = expect_load_error(
        load_runtime_xref_with_path_type(
            XrefPathType::Relative,
            "/elsewhere/site.dxf",
            Some(&options),
            Some(&host),
        ),
        "outside path refuses",
    );
    assert!(
        matches!(error, RuntimeXrefLoadError::RefusedPath(_)),
        "{error:?}"
    );
    assert_eq!(source.read_count(), 0, "nothing was read");
}

#[test]
fn a_full_path_type_keeps_the_typed_spelling_and_legacy_resolution() {
    let source = site_source();
    let options = Arc::new(options(Arc::clone(&source)));
    let host = PathBuf::from("/drawings/host.dxf");
    let (saved, loaded) = load_runtime_xref_with_path_type(
        XrefPathType::Full,
        "site.dxf",
        Some(&options),
        Some(&host),
    )
    .expect("full load succeeds");
    assert_eq!(saved, "site.dxf");
    assert_eq!(loaded.normalized_path, "/drawings/site.dxf");
}

#[test]
fn a_none_path_type_never_loads_here() {
    let source = site_source();
    let options = Arc::new(options(Arc::clone(&source)));
    let host = PathBuf::from("/drawings/host.dxf");
    let error = expect_load_error(
        load_runtime_xref_with_path_type(
            XrefPathType::None,
            "site.dxf",
            Some(&options),
            Some(&host),
        ),
        "None is handled by the command, not the loader",
    );
    assert!(
        matches!(error, RuntimeXrefLoadError::RefusedPath(_)),
        "{error:?}"
    );
    assert_eq!(source.read_count(), 0);
}

#[test]
fn the_unit_factor_is_source_metres_over_host_metres_and_unknown_units_have_none() {
    let close = |source: Unit, host: Unit, expected: f64| {
        let factor = xref_unit_factor(source.clone(), host.clone())
            .unwrap_or_else(|| panic!("{source:?} -> {host:?} has a factor"));
        assert!(
            (factor - expected).abs() < 1e-9,
            "{source:?} -> {host:?}: expected {expected}, got {factor}"
        );
    };
    close(Unit::Inch, Unit::Millimeter, 25.4);
    close(Unit::Millimeter, Unit::Meter, 0.001);
    close(Unit::Centimeter, Unit::Millimeter, 10.0);
    close(Unit::Foot, Unit::Inch, 12.0);
    assert_eq!(xref_unit_factor(Unit::Meter, Unit::Meter), Some(1.0));
    assert_eq!(xref_unit_factor(Unit::DrawingUnits, Unit::Millimeter), None);
    assert_eq!(xref_unit_factor(Unit::Millimeter, Unit::DrawingUnits), None);
    assert_eq!(
        xref_unit_factor(Unit::DrawingUnits, Unit::DrawingUnits),
        None
    );
    assert_eq!(metres_per_unit(Unit::Millimeter), Some(0.001));
    assert_eq!(metres_per_unit(Unit::DrawingUnits), None);
    assert_eq!(xref_unit_token(Unit::Inch), "in");
    assert_eq!(xref_unit_token(Unit::Millimeter), "mm");
    assert_eq!(xref_unit_token(Unit::DrawingUnits), "drawing-units");
}
