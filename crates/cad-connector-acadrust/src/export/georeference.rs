//! GEODATA georeference export (domain `GeoReference` → acadrust `GeoData`).
//!
//! The document's stored georeference is rebuilt into the model-space GEODATA
//! object through acadrust's own `GeoData::georeference` and
//! `GeoCoordinateSystem::{projected,geographic}` / `apply_to` API, then the
//! stored points, directions, unit settings and raw definition are written back
//! over the defaults so a re-import produces the same domain values.
//!
//! A georeference whose structured CRS fields are incomplete (no kind, EPSG
//! code, name, unit or axes) is **not** written half-way: the export reports a
//! named dropped entry (`export.georeference.not_expressible`) naming the
//! missing fields. The legacy `coordinate_system_wkt` field is not written by
//! the upstream R2013+ (version 3) GEODATA writer in either DXF or DWG, so a
//! stored WKT is reported as a named loss (`export.georeference.wkt_not_written`)
//! while the definition and the other fields are written.
//!
//! Evidence boundary: only acadrust's own writer/reader roundtrip is exercised
//! (synthetic documents); no real geodetic sample and no external EPSG database
//! are involved, and no third-party CAD application verifies the output.

use acadrust::objects::GeoData;
use acadrust::types::{Vector2, Vector3};
use acadrust::{CadDocument, GeoAxis, GeoCoordinateSystem};
use cad_db::DrawingDatabase;
use cad_domain::{GeoReference, GeoReferenceAxis, GeoReferenceKind};

use super::report::{ExportDiagnostic, ExportOutcome, ExportReport};

/// Write the stored georeference as model-space GEODATA. Returns
/// `(converted, dropped)` so the caller can fold the counts in after the
/// entity pass replaces the report counters.
pub(crate) fn write_georeference(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) -> (usize, usize) {
    let Some(georeference) = database.georeference() else {
        return (0, 0);
    };
    if let Err(error) = georeference.validate() {
        report.entries.push(ExportDiagnostic {
            object: None,
            code: "export.georeference.invalid".into(),
            outcome: ExportOutcome::Dropped,
            message: format!("the stored georeference is not written: {error}"),
        });
        return (0, 1);
    }
    if !georeference.is_georeferenced {
        report.entries.push(ExportDiagnostic {
            object: None,
            code: "export.georeference.not_georeferenced".into(),
            outcome: ExportOutcome::Dropped,
            message: "the stored georeference record is marked is_georeferenced=false, so no \
                      GEODATA object is written"
                .into(),
        });
        return (0, 1);
    }
    let missing = missing_crs_fields(&georeference);
    if !missing.is_empty() {
        report.entries.push(ExportDiagnostic {
            object: None,
            code: "export.georeference.not_expressible".into(),
            outcome: ExportOutcome::Dropped,
            message: format!(
                "the stored georeference cannot be expressed as a GEODATA coordinate system \
                 because the structured CRS field(s) {} are missing; no partial GEODATA is \
                 written",
                missing.join(", ")
            ),
        });
        return (0, 1);
    }

    let kind = georeference.kind.unwrap_or(GeoReferenceKind::Projected);
    let epsg = georeference.epsg.unwrap_or_default();
    let name = georeference.crs_name.clone().unwrap_or_default();
    let unit = georeference.unit.clone().unwrap_or_default();
    let axes = georeference
        .axes
        .unwrap_or([GeoReferenceAxis::East, GeoReferenceAxis::North]);
    let mapped_axes = [map_axis(axes[0]), map_axis(axes[1])];
    let mut crs = match kind {
        GeoReferenceKind::Projected => {
            GeoCoordinateSystem::projected(epsg, name, unit, mapped_axes)
        }
        GeoReferenceKind::Geographic => {
            GeoCoordinateSystem::geographic(epsg, name, unit, mapped_axes)
        }
    };
    if let Some(wkt) = &georeference.wkt {
        crs = crs.with_wkt(wkt.clone());
    }

    let mut geodata = GeoData::georeference(
        &crs,
        doc.header.insertion_units,
        Vector3::new(
            georeference.design_point[0],
            georeference.design_point[1],
            georeference.design_point[2],
        ),
        Vector3::new(
            georeference.reference_point[0],
            georeference.reference_point[1],
            georeference.reference_point[2],
        ),
    );
    // The stored values are the authority over `GeoData::georeference` defaults:
    // the source's own unit codes/scales, directions and scale settings are
    // written back verbatim, independent of the export's $INSUNITS context.
    geodata.north_direction = Vector2::new(
        georeference.north_direction[0],
        georeference.north_direction[1],
    );
    geodata.up_direction = Vector3::new(
        georeference.up_direction[0],
        georeference.up_direction[1],
        georeference.up_direction[2],
    );
    geodata.horizontal_unit_scale = georeference.horizontal_unit_scale;
    geodata.vertical_unit_scale = georeference.vertical_unit_scale;
    geodata.horizontal_units = georeference.horizontal_units;
    geodata.vertical_units = georeference.vertical_units;
    geodata.scale_estimation_method = georeference.scale_estimation_method;
    geodata.user_scale_factor = georeference.user_scale_factor;
    geodata.sea_level_correction = georeference.sea_level_correction;
    geodata.sea_level_elevation = georeference.sea_level_elevation;
    geodata.coordinate_projection_radius = georeference.coordinate_projection_radius;
    if !georeference.definition.is_empty() {
        geodata.coordinate_system_definition = georeference.definition.clone();
    }

    if doc.set_model_space_geodata(geodata).is_none() {
        report.entries.push(ExportDiagnostic {
            object: None,
            code: "export.georeference.model_space_missing".into(),
            outcome: ExportOutcome::Dropped,
            message: "the export document has no *Model_Space block record, so the georeference \
                      cannot be linked as model-space GEODATA"
                .into(),
        });
        return (0, 1);
    }

    let mut dropped = 0usize;
    if georeference.wkt.is_some() {
        dropped += 1;
        report.entries.push(ExportDiagnostic {
            object: None,
            code: "export.georeference.wkt_not_written".into(),
            outcome: ExportOutcome::Dropped,
            message: "the upstream R2013+ (version 3) GEODATA writer writes no WKT group in DXF \
                      or DWG, so the optional coordinate-system WKT is not present in the \
                      exported drawing; the definition and the other georeference fields are \
                      written"
                .into(),
        });
    }
    (0, dropped)
}

fn missing_crs_fields(georeference: &GeoReference) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if georeference.kind.is_none() {
        missing.push("kind");
    }
    if georeference.epsg.is_none() {
        missing.push("epsg");
    }
    if georeference.crs_name.is_none() {
        missing.push("crs_name");
    }
    if georeference.unit.is_none() {
        missing.push("unit");
    }
    if georeference.axes.is_none() {
        missing.push("axes");
    }
    missing
}

fn map_axis(axis: GeoReferenceAxis) -> GeoAxis {
    match axis {
        GeoReferenceAxis::East => GeoAxis::East,
        GeoReferenceAxis::West => GeoAxis::West,
        GeoReferenceAxis::North => GeoAxis::North,
        GeoReferenceAxis::South => GeoAxis::South,
    }
}
