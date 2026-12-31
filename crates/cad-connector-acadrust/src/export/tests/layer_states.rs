//! Named layer states (`ACAD_LAYERSTATES` dictionary) export → import round
//! trip through DXF and DWG.
//!
//! Writer + our reader agreement is **internal consistency**, not third-party
//! compatibility: the exports are read back by the same acadrust reader. The
//! default document (no stored layer state) must keep writing no layer-state
//! object at all.

use super::*;
use cad_db::{
    DocumentLayerStates, LayerAttributes, LayerColor, LayerLineWeight, NamedLayerStateRecord,
    LAYER_STATE_RESTORE_MASK_ALL, LAYER_STATE_SPACE_MODEL,
};
use std::collections::BTreeMap;

/// `Walls` exercises every flag, an ACI colour, a named linetype, a concrete
/// lineweight, a plot-style name and an alpha-exact opacity.
fn walls_attributes() -> LayerAttributes {
    LayerAttributes {
        off: true,
        frozen: true,
        frozen_in_new_viewport: true,
        locked: true,
        plottable: false,
        color: LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        },
        linetype: "DASHED".into(),
        lineweight: LayerLineWeight::Hundredths(35),
        opacity: 1.0 - 51.0_f32 / 255.0,
        plot_style: Some("Normal".into()),
        ..LayerAttributes::default()
    }
}

/// `Glass` exercises a true colour, the `Default` lineweight and no plot-style
/// name.
fn glass_attributes() -> LayerAttributes {
    LayerAttributes {
        color: LayerColor {
            aci: None,
            rgb: [12, 34, 56],
        },
        lineweight: LayerLineWeight::Default,
        ..LayerAttributes::default()
    }
}

/// A database with layers `0`, `Walls` and `Glass`, a `DASHED` linetype and the
/// given named layer-state block (none for the default-document tests).
fn db_with_layer_states(states: Option<DocumentLayerStates>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_linetype(DbLineType {
            id: LinetypeId(0),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            complex: false,
        })
        .unwrap();
    for (id, name, visible) in [(0u128, "0", true), (1, "Walls", false), (2, "Glass", true)] {
        builder
            .insert_layer(Layer {
                id: LayerId(id),
                name: name.into(),
                visible,
            })
            .unwrap();
    }
    builder
        .set_layer_attributes(LayerId(0), LayerAttributes::default())
        .unwrap();
    builder
        .set_layer_attributes(LayerId(1), walls_attributes())
        .unwrap();
    builder
        .set_layer_attributes(LayerId(2), glass_attributes())
        .unwrap();
    if let Some(states) = states {
        builder.set_layer_states(states).unwrap();
    }
    builder.finish().unwrap()
}

/// Two states in save order: `Plan A` (opaque, two captured layers, an ACI
/// colour, a named linetype) and `Night` (an unknown high restore-mask bit, a
/// true-colour row, the raw `290` value `1`).
fn sample_layer_states() -> DocumentLayerStates {
    let plan = NamedLayerStateRecord {
        name: "Plan A".into(),
        description: "First floor".into(),
        restore_mask: LAYER_STATE_RESTORE_MASK_ALL,
        space_raw: LAYER_STATE_SPACE_MODEL,
        attributes: BTreeMap::from([
            (LayerId(0), LayerAttributes::default()),
            (LayerId(1), walls_attributes()),
        ]),
        active_layer: LayerId(1),
        overrides: BTreeMap::new(),
    };
    let night = NamedLayerStateRecord {
        name: "Night".into(),
        description: String::new(),
        restore_mask: 0x1_07FF,
        space_raw: 1,
        attributes: BTreeMap::from([
            (LayerId(0), LayerAttributes::default()),
            (LayerId(2), glass_attributes()),
        ]),
        active_layer: LayerId(2),
        overrides: BTreeMap::new(),
    };
    DocumentLayerStates::new(vec![plan, night]).unwrap()
}

/// Import bytes through the single acadrust boundary and keep the report.
fn import_layer_states(bytes: &[u8]) -> crate::ImportedDrawing {
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.to_vec().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the exported bytes re-import")
}

fn state_names(acad: &CadDocument) -> Vec<String> {
    acad.layer_states()
        .into_iter()
        .map(|state| state.name)
        .collect()
}

fn layer_state_diagnostic_codes(report: &ExportReport) -> Vec<&str> {
    report
        .entries
        .iter()
        .filter(|entry| entry.code.starts_with("export.layer_state"))
        .map(|entry| entry.code.as_str())
        .collect()
}

#[test]
fn named_layer_states_round_trip_through_dxf() {
    let expected = sample_layer_states();
    let db = db_with_layer_states(Some(expected.clone()));
    let (bytes, report) = export_db(&db);
    assert_eq!(report.counts.dropped, 0, "entries: {:?}", report.entries);
    assert_eq!(report.counts.converted, 0, "entries: {:?}", report.entries);
    assert!(
        layer_state_diagnostic_codes(&report).is_empty(),
        "a fully representable block reports no layer-state loss: {:?}",
        report.entries
    );

    // The native dictionary carries both records in save order.
    let acad = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the export re-reads");
    assert_eq!(state_names(&acad), vec!["Plan A", "Night"]);

    let imported = import_layer_states(&bytes);
    assert_eq!(imported.database.layer_states(), &expected);
    assert!(
        !imported
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("import.layer_state")),
        "a representable block imports cleanly: {:?}",
        imported.report.diagnostics
    );
}

#[test]
fn named_layer_states_round_trip_through_dwg() {
    let expected = sample_layer_states();
    let db = db_with_layer_states(Some(expected.clone()));
    let (bytes, report) = export_db_format(&db, ExportFormat::Dwg);
    assert_eq!(report.counts.dropped, 0, "entries: {:?}", report.entries);
    assert_eq!(report.counts.converted, 0, "entries: {:?}", report.entries);
    assert!(
        layer_state_diagnostic_codes(&report).is_empty(),
        "a fully representable block reports no layer-state loss: {:?}",
        report.entries
    );

    let acad = DwgReader::from_stream(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the DWG export re-reads");
    assert_eq!(state_names(&acad), vec!["Plan A", "Night"]);

    let imported = import_layer_states(&bytes);
    assert_eq!(imported.database.layer_states(), &expected);
    assert!(
        !imported
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("import.layer_state")),
        "a representable block imports cleanly: {:?}",
        imported.report.diagnostics
    );
}

#[test]
fn a_document_without_layer_states_writes_no_layer_state_objects() {
    let db = db_with_layer_states(None);
    let (bytes, report) = export_db(&db);
    assert_eq!(report.counts.dropped, 0);
    assert!(layer_state_diagnostic_codes(&report).is_empty());
    assert!(
        !String::from_utf8_lossy(&bytes).contains("ACAD_LAYERSTATES"),
        "an empty block adds no ACAD_LAYERSTATES dictionary to the output"
    );
    let acad = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the export re-reads");
    assert!(
        acad.layer_states().is_empty(),
        "the default output carries no native layer state"
    );

    let (dwg, report) = export_db_format(&db, ExportFormat::Dwg);
    assert_eq!(report.counts.dropped, 0);
    assert!(layer_state_diagnostic_codes(&report).is_empty());
    let acad = DwgReader::from_stream(Cursor::new(dwg))
        .expect("reader")
        .read()
        .expect("the DWG export re-reads");
    assert!(acad.layer_states().is_empty());
}

#[test]
fn a_missing_captured_layer_and_session_overrides_are_reported() {
    // The drawing has only layer "0"; the state also captures layer id 9, which
    // no longer exists (a layer deleted after the state was saved), and carries
    // one session visibility override.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(0), LayerAttributes::default())
        .unwrap();
    let state = NamedLayerStateRecord {
        name: "Orphaned".into(),
        description: String::new(),
        restore_mask: LAYER_STATE_RESTORE_MASK_ALL,
        space_raw: LAYER_STATE_SPACE_MODEL,
        attributes: BTreeMap::from([
            (LayerId(0), LayerAttributes::default()),
            (LayerId(9), LayerAttributes::default()),
        ]),
        active_layer: LayerId(0),
        overrides: BTreeMap::from([(LayerId(0), false)]),
    };
    let block = DocumentLayerStates::new(vec![state]).unwrap();
    builder.set_layer_states(block).unwrap();
    let db = builder.finish().unwrap();

    let (bytes, report) = export_db(&db);
    let codes = layer_state_diagnostic_codes(&report);
    assert!(
        codes.contains(&"export.layer_state_layer_not_written"),
        "the deleted layer's row is named: {codes:?}"
    );
    assert!(
        codes.contains(&"export.layer_state_override_dropped"),
        "the session override is named: {codes:?}"
    );
    assert_eq!(report.counts.dropped, 2);
    assert!(
        matches!(report.completeness, Completeness::Missing(_)),
        "dropped data makes the export Missing, got {:?}",
        report.completeness
    );

    // The state itself is still written with the representable row and no
    // overrides (a native layer state has no override field).
    let imported = import_layer_states(&bytes);
    let states = imported.database.layer_states().states();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].name, "Orphaned");
    assert_eq!(
        states[0]
            .attributes
            .keys()
            .map(|id| id.0)
            .collect::<Vec<_>>(),
        vec![0]
    );
    assert!(states[0].overrides.is_empty());
}

#[test]
fn a_linetype_missing_from_the_table_is_substituted_and_reported() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let attrs = LayerAttributes {
        linetype: "GHOST".into(),
        ..LayerAttributes::default()
    };
    builder
        .set_layer_attributes(LayerId(0), attrs.clone())
        .unwrap();
    let state = NamedLayerStateRecord {
        name: "Dashless".into(),
        description: String::new(),
        restore_mask: LAYER_STATE_RESTORE_MASK_ALL,
        space_raw: LAYER_STATE_SPACE_MODEL,
        attributes: BTreeMap::from([(LayerId(0), attrs)]),
        active_layer: LayerId(0),
        overrides: BTreeMap::new(),
    };
    builder
        .set_layer_states(DocumentLayerStates::new(vec![state]).unwrap())
        .unwrap();
    let db = builder.finish().unwrap();

    let (bytes, report) = export_db(&db);
    let codes = layer_state_diagnostic_codes(&report);
    assert!(
        codes.contains(&"export.layer_state_linetype_substituted"),
        "the unknown linetype is named: {codes:?}"
    );
    assert_eq!(report.counts.converted, 1);
    assert!(
        matches!(report.completeness, Completeness::Partial(_)),
        "a substitution makes the export Partial, got {:?}",
        report.completeness
    );

    let imported = import_layer_states(&bytes);
    let states = imported.database.layer_states().states();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].attributes[&LayerId(0)].linetype, "Continuous");
}
