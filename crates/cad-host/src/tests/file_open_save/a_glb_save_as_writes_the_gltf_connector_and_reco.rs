#![allow(unused_imports, unused_macros)]
use super::*;

/// A `.glb` Save As writes the **binary** glTF container of the one `gltf`
/// connector: the status names the registry key the user typed (`glb`), while the
/// recorded report names the descriptor (`gltf`) — the report id is not the key.
#[test]
pub(crate) fn a_glb_save_as_writes_the_gltf_connector_and_records_its_report() {
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/mesh-export.glb"));
    let core = core_with_caps(files.clone(), capabilities(false));
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/stl/synthetic-quad.stl");
    let bytes = std::fs::read(&fixture).expect("committed STL fixture");
    core.deliver_external_open(FileTarget::from_path("/tmp/source.stl"), Arc::from(bytes))
        .expect("the STL fixture imports as a mesh document");
    // glTF positions are metres, so the writer refuses an unknown unit.
    core.controller
        .borrow_mut()
        .set_units(cad_domain::UnitContext::from_meter())
        .unwrap();
    let before = document_compat(&core).len();

    core.request_export().unwrap();

    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "exactly one file is written");
    assert_eq!(written[0].0, "/tmp/mesh-export.glb");
    assert!(
        written[0].1.starts_with(b"glTF"),
        "a `.glb` target must write the binary glTF container"
    );
    drop(written);

    let status = core.last_status().expect("the export grades a status");
    let (key, args) = catalog(&status);
    assert!(
        key == "save.exported_connector" || key == "save.exported_connector_partial",
        "the status must name the connector export, got {key}"
    );
    assert_eq!(args.get("format"), Some(&"glb".to_string()));

    let compat = document_compat(&core);
    assert_eq!(
        compat.len(),
        before + 1,
        "a successful export appends exactly one compat record"
    );
    let record = compat.last().expect("the export record");
    assert_eq!(
        record["connector"], "gltf",
        "the report id is the descriptor id, not the registry key"
    );
    assert_eq!(record["direction"], "export");
}
/// The compat table is a bounded recent history: repeated exports must not grow
/// the document (and its next `.ymodel`) without bound.
#[test]
pub(crate) fn export_records_are_capped_to_the_newest_32() {
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/mesh-export.stl"));
    let core = core_with_caps(files.clone(), capabilities(false));
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/stl/synthetic-quad.stl");
    let bytes = std::fs::read(&fixture).expect("committed STL fixture");
    core.deliver_external_open(FileTarget::from_path("/tmp/source.stl"), Arc::from(bytes))
        .expect("the STL fixture imports as a mesh document");

    for _ in 0..40 {
        core.request_export().unwrap();
    }
    let compat = document_compat(&core);
    let is_export = |row: &serde_json::Value| row["direction"].as_str() == Some("export");
    let export_rows = compat.iter().filter(|row| is_export(row)).count();
    assert_eq!(export_rows, 32, "the table keeps the newest 32 export rows");
    // The import provenance record is not part of the export history and is
    // never evicted by later exports.
    assert_eq!(compat.iter().filter(|row| !is_export(row)).count(), 1);
    assert_eq!(compat.last().expect("a record")["connector"], "stl");
}
/// A document whose units are unresolved drawing units refuses IFC and SKP by
/// name: neither writer may assume a length, and nothing is written.
#[test]
pub(crate) fn drawing_units_refuse_ifc_and_skp_by_name_without_writing() {
    for (extension, code) in [
        ("ifc", "export.ifc.units_unknown"),
        ("skp", "export.skp.units_unknown"),
    ] {
        let files = Rc::new(RecordingSaveFiles::new());
        let target = format!("/tmp/units-export.{extension}");
        *files.chosen.borrow_mut() = Some(FileTarget::from_path(&target));
        let core = core_with_caps(files.clone(), capabilities(false));
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/stl/synthetic-quad.stl");
        let bytes = std::fs::read(&fixture).expect("committed STL fixture");
        core.deliver_external_open(FileTarget::from_path("/tmp/source.stl"), Arc::from(bytes))
            .expect("the STL fixture imports as a mesh document");
        core.controller
            .borrow_mut()
            .set_units(cad_domain::UnitContext::drawing_units())
            .unwrap();

        core.request_export().unwrap();

        assert!(
            files.written.borrow().is_empty(),
            "{extension}: a refused unit must write nothing"
        );
        let status = core.last_status().expect("the refusal is graded");
        let (key, args) = catalog(&status);
        assert_eq!(key, "save.export_failed", "{extension}");
        let reason = args.get("reason").expect("the failure names its reason");
        assert!(
            reason.contains(code),
            "{extension}: expected {code}, got {reason}"
        );
    }
}
#[test]
pub(crate) fn exporting_over_the_opened_source_as_a_connector_target_is_allowed() {
    // ADR-0041 D4: no carrier-specific identity guard refuses this any more. The
    // previous bytes are the platform atomic write's job, not the host's.
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/source.stl"));
    let core = core_with_caps(files.clone(), capabilities(false));
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/stl/synthetic-quad.stl");
    let bytes = std::fs::read(&fixture).expect("committed STL fixture");
    core.deliver_external_open(FileTarget::from_path("/tmp/source.stl"), Arc::from(bytes))
        .expect("the STL fixture imports");

    core.request_export().unwrap();
    assert_eq!(
        files.written.borrow().len(),
        1,
        "the connector writer runs against the chosen target"
    );
    let status = core.last_status().unwrap();
    let (key, _) = catalog(&status);
    assert!(
        key == "save.exported_connector" || key == "save.exported_connector_partial",
        "a connector export keeps its own status: {key}"
    );
}
#[test]
pub(crate) fn export_on_a_dxf_source_suggests_the_dxf_name() {
    let files = Rc::new(RecordingSaveFiles::new());
    let core = core_with_caps(files.clone(), capabilities(false));
    let (bytes, _report) = core.controller.borrow().export_dxf().unwrap();
    core.deliver_external_open(FileTarget::from_path("/tmp/plan.dxf"), Arc::from(bytes))
        .expect("the synthetic DXF source opens");

    core.request_export().unwrap();
    let calls = files.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, SavePurpose::SaveExport);
    assert_eq!(calls[0].1, "plan.dxf");
}
