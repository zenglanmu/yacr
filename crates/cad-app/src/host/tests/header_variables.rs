//! DXF/DWG header variables across the host seam:
//! import (`open_bytes` publishes the connector's `DocumentFileSettings` seed
//! and the fresh session restores it) and export (the live session values,
//! not the stale database seed, are written into `$CECOLOR`, `$CELTYPE`,
//! `$CELWEIGHT`, `$TEXTSTYLE`, `$TEXTSIZE`).
//!
//! The fixture DXF is produced by this build's own exporter, so the evidence is
//! writer + our reader consistency, not third-party compatibility.

use std::sync::Arc;

use crate::{ToolParameter, ToolValue};
use cad_connector_acadrust::export::{
    export as export_document, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest,
    ExportSpace,
};
use cad_db::{
    DocumentFileSettings, DrawingDatabase, DrawingDatabaseBuilder, Layer, LineType as DbLineType,
    LinetypePattern, Style,
};
use cad_domain::{DatabaseId, DocumentId, LayerId, LinetypeId, Point3, StyleId};

use super::*;

fn dxf_pairs(bytes: &[u8]) -> Vec<(i32, String)> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.lines().map(str::trim);
    let mut pairs = Vec::new();
    while let (Some(code), Some(value)) = (lines.next(), lines.next()) {
        if let Ok(code) = code.parse::<i32>() {
            pairs.push((code, value.to_string()));
        }
    }
    pairs
}

fn header_variable_pairs(bytes: &[u8], name: &str) -> Vec<(i32, String)> {
    let pairs = dxf_pairs(bytes);
    let Some(start) = pairs
        .iter()
        .position(|(code, value)| *code == 9 && value == name)
    else {
        panic!("no {name} header variable in the export");
    };
    pairs[start + 1..]
        .iter()
        .take_while(|(code, _)| *code != 9 && *code != 0)
        .cloned()
        .collect()
}

/// A source database declaring non-default values for every header variable
/// this seam round-trips. `Notes` is referenced only by `$TEXTSTYLE`, so the
/// export must also write its STYLE row for the re-import to resolve it.
fn source_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_linetype(DbLineType {
            id: LinetypeId(0),
            name: "DASHED".into(),
            pattern: LinetypePattern {
                elements: vec![0.5, -0.25],
                cycle: 0.75,
            },
            complex: false,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Notes".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .set_file_settings(DocumentFileSettings {
            current_color: 2,
            current_linetype: "DASHED".into(),
            current_lineweight: "0.25".into(),
            current_text_style: "Notes".into(),
            text_size: 4.5,
            ..DocumentFileSettings::default()
        })
        .unwrap();
    builder
        .set_insertion_base(Point3 {
            x: 1.5,
            y: -2.5,
            z: 3.5,
        })
        .unwrap();
    builder
        .set_model_limits(Some([-5.0, -2.5]), Some([100.0, 50.0]))
        .unwrap();
    builder.finish().unwrap()
}

fn source_dxf_bytes() -> Vec<u8> {
    let source = source_database();
    export_document(&ExportRequest {
        database: &source,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::R2018,
    })
    .expect("the synthetic source DXF exports")
    .0
}

fn text_height(controller: &HostController) -> f64 {
    match controller.session.tool_parameter(ToolParameter::TextHeight) {
        ToolValue::Number(height) => height,
        other => panic!("TEXTSIZE must be a number, got {other:?}"),
    }
}

#[test]
fn importing_a_dxf_header_restores_the_session_values_and_the_document_header_state() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    controller
        .open_bytes(
            Arc::from(source_dxf_bytes().into_boxed_slice()),
            "source.dxf",
        )
        .expect("the source DXF opens");

    // Session current values (the live owners).
    assert_eq!(controller.session.drafting_extras.current_color(), 2);
    assert_eq!(
        controller.session.drafting_extras.current_linetype(),
        "DASHED"
    );
    assert_eq!(
        controller.session.drafting_extras.current_lineweight(),
        "0.25"
    );
    assert_eq!(
        controller.session.drafting_extras.current_text_style(),
        "Notes"
    );
    assert_eq!(text_height(&controller), 4.5);

    // Document header state (database values + the file-settings seed).
    let drawing = controller.drawing().expect("drawing");
    assert_eq!(
        drawing.insertion_base(),
        Some(Point3 {
            x: 1.5,
            y: -2.5,
            z: 3.5
        })
    );
    assert_eq!(drawing.limits_min(), Some([-5.0, -2.5]));
    assert_eq!(drawing.limits_max(), Some([100.0, 50.0]));
    assert_eq!(
        drawing.file_settings(),
        &DocumentFileSettings {
            current_color: 2,
            current_linetype: "DASHED".into(),
            current_lineweight: "0.25".into(),
            current_text_style: "Notes".into(),
            text_size: 4.5,
            ..DocumentFileSettings::default()
        }
    );
}

#[test]
fn export_dxf_writes_the_live_session_header_values_and_the_imported_points() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    controller
        .open_bytes(
            Arc::from(source_dxf_bytes().into_boxed_slice()),
            "source.dxf",
        )
        .expect("the source DXF opens");

    // The `SAVE AS`/export request path sees the session-owned values.
    let (bytes, _report) = controller.export_dxf().expect("export_dxf");
    assert_eq!(
        header_variable_pairs(&bytes, "$CECOLOR"),
        vec![(62, "2".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$CELTYPE"),
        vec![(6, "DASHED".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$CELWEIGHT"),
        vec![(370, "25".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$TEXTSTYLE"),
        vec![(7, "Notes".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$TEXTSIZE"),
        vec![(40, "4.5".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$LIMMIN"),
        vec![(10, "-5.0".to_string()), (20, "-2.5".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$INSBASE"),
        vec![
            (10, "1.5".to_string()),
            (20, "-2.5".to_string()),
            (30, "3.5".to_string())
        ]
    );
}

#[test]
fn registry_export_uses_the_live_session_values_not_the_stale_database_seed() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    controller
        .open_bytes(
            Arc::from(source_dxf_bytes().into_boxed_slice()),
            "source.dxf",
        )
        .expect("the source DXF opens");

    // Change the session-owned values after import (the database still carries
    // the import seed). The host's file-settings sync marks the header dirty
    // and the registry export (`export_connector`, the save path) must write the
    // live values.
    controller
        .session
        .drafting_extras
        .set_current_color(3)
        .expect("ACI 3");
    controller
        .session
        .drafting_extras
        .set_current_linetype("ByBlock".to_string());
    controller
        .session
        .drafting_extras
        .set_current_lineweight("0.35".to_string());
    controller
        .session
        .drafting_extras
        .set_current_text_style("Standard".to_string());
    controller
        .session
        .set_tool_parameter(ToolParameter::TextHeight, ToolValue::Number(6.0))
        .expect("TEXTSIZE");
    assert!(controller.sync_file_settings_dirty());

    let output = controller
        .export_connector("dxf")
        .expect("registry DXF export");
    assert_eq!(
        header_variable_pairs(&output.bytes, "$CECOLOR"),
        vec![(62, "3".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&output.bytes, "$CELTYPE"),
        vec![(6, "ByBlock".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&output.bytes, "$CELWEIGHT"),
        vec![(370, "35".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&output.bytes, "$TEXTSTYLE"),
        vec![(7, "Standard".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&output.bytes, "$TEXTSIZE"),
        vec![(40, "6.0".to_string())]
    );
}
