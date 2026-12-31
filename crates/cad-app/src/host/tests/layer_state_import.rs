//! Imported DXF/DWG named layer states (`ACAD_LAYERSTATES`) are installed into
//! the session and recorded as the header baseline.
//!
//! The connector's own import/export round trip is covered in
//! `cad-connector-acadrust`; this test covers the host publication step that
//! makes the imported block visible to `LAYERSTATE` and keeps it from looking
//! like a dirty header edit.

use super::*;
use std::sync::Arc;

use cad_connector_acadrust::export::{
    export as export_document, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest,
    ExportSpace,
};
use cad_connector_acadrust::ImportedDrawing;
use cad_db::{
    DocumentLayerStates, DrawingDatabaseBuilder, Layer, LayerAttributes, NamedLayerStateRecord,
    LAYER_STATE_RESTORE_MASK_ALL, LAYER_STATE_SPACE_MODEL,
};
use cad_domain::{DatabaseId, DocumentId, LayerId, TaskStamp};
use std::collections::BTreeMap;

fn imported_with_layer_states() -> (ImportedDrawing, DocumentLayerStates) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    let block = DocumentLayerStates::new(vec![NamedLayerStateRecord {
        name: "Plan A".into(),
        description: "from DXF".into(),
        restore_mask: LAYER_STATE_RESTORE_MASK_ALL,
        space_raw: LAYER_STATE_SPACE_MODEL,
        attributes: BTreeMap::from([(LayerId(0), LayerAttributes::default())]),
        active_layer: LayerId(0),
        overrides: BTreeMap::new(),
    }])
    .expect("layer-state block");
    builder.set_layer_states(block.clone()).expect("seed");
    let database = builder.finish().expect("database");
    (
        ImportedDrawing {
            database,
            units: cad_domain::UnitContext::drawing_units(),
            report: cad_connector_acadrust::ImportReport {
                identity: cad_domain::DocumentIdentity::Temporary(3),
                capabilities: Vec::new(),
                completeness: cad_domain::Completeness::Complete,
                diagnostics: Vec::new(),
                connector: None,
                parse_ms: None,
                object_xdata: Vec::new(),
            },
            constraint_rows: Vec::new(),
            vendor_records: Vec::new(),
        },
        block,
    )
}

/// DXF bytes of a source database carrying one native layer state, produced by
/// this build's own exporter (writer + our reader consistency, not third-party
/// compatibility).
fn source_dxf_with_layer_state() -> Vec<u8> {
    let (imported, _) = imported_with_layer_states();
    export_document(&ExportRequest {
        database: &imported.database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::R2018,
    })
    .expect("the source DXF exports")
    .0
}

#[test]
fn imported_native_layer_states_are_installed_and_recorded_as_the_baseline() {
    let (imported, block) = imported_with_layer_states();
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    controller
        .publish_imported(imported, &TaskStamp::new(DocumentId(1), 0))
        .expect("publish");
    assert_eq!(controller.session.layer_states.len(), 1);
    let snapshot = controller
        .session
        .layer_states
        .resolve("Plan A")
        .expect("the imported state is live in the session");
    assert_eq!(snapshot.description, "from DXF");
    assert_eq!(snapshot.attributes.len(), 1);
    assert_eq!(snapshot.active_layer, LayerId(0));
    let document = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document open");
    assert_eq!(
        document.persistence.header.layer_states, block,
        "the import is the header baseline, not a pending dirty edit"
    );
}

#[test]
fn a_layer_state_saved_in_the_session_reaches_dxf_export_and_reopens() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    controller
        .open_bytes(
            Arc::from(source_dxf_with_layer_state().into_boxed_slice()),
            "source.dxf",
        )
        .expect("the source DXF opens");
    assert!(
        controller.session.layer_states.resolve("Plan A").is_some(),
        "the imported native layer state is live in the session"
    );
    controller.session.layer_states.save(
        "Live",
        BTreeMap::from([(LayerId(0), LayerAttributes::default())]),
        LayerId(0),
        Default::default(),
    );
    let (bytes, report) = controller.export_dxf().expect("the live document exports");
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code.starts_with("export.layer_state")),
        "the layer states are written without a layer-state loss: {:?}",
        report.entries
    );
    controller
        .open_bytes(Arc::from(bytes.into_boxed_slice()), "exported.dxf")
        .expect("the exported DXF re-opens");
    assert!(
        controller.session.layer_states.resolve("Plan A").is_some(),
        "the imported state survives export and re-open"
    );
    let live = controller
        .session
        .layer_states
        .resolve("Live")
        .expect("the session-saved state reaches the DXF export");
    assert_eq!(live.attributes.len(), 1);
}
