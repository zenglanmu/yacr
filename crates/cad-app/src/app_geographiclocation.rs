//! `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]`: the stored document
//! georeference (`tables/georeference.json`, `.ymodel` minor 117).
//!
//! The command is the typed command-line face of the model the Round 55 GEODATA
//! lane already persists and the connector already imports/exports. It is
//! **bounded to read/write the stored record**:
//!
//! * bare `GEOGRAPHICLOCATION` / `GEOGRAPHICLOCATION REPORT` — read-only report,
//!   Viewer-legal, writes nothing;
//! * `GEOGRAPHICLOCATION SET <crs_name> [...]` — replace the whole record; one
//!   revision, one `TableKind::Georeference` dirty mark, one transaction and one
//!   undo step; layers/entities are untouched;
//! * `GEOGRAPHICLOCATION RESET` / `CLEAR` — clear the slot (one revision/undo
//!   step; a named no-op when nothing is stored).
//!
//! No coordinate transformation, projection, geodetic calculation, online map
//! or GIS lookup is performed: the fields are stored and reported exactly as
//! typed. Viewer refuses SET/RESET (`PermissionDenied`); the report stays
//! readable. A SET that would store the same record is a named no-op
//! (`geographiclocation.unchanged`) and writes nothing.
//!
//! The one write path is `DrawingDatabase::apply_georeference`; the history
//! step carries the whole-slot `GeoReferencePatch` and is replayed by
//! `app_drawing::georeference_replay`.

use super::*;
use crate::GeographicLocationCommand;
use cad_domain::GeoReference;
use cad_history::DrawingUndoRecord;

impl Application {
    /// Apply one typed (or bare) `GEOGRAPHICLOCATION` line.
    pub(crate) fn geographiclocation_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let option =
            match &command.payload {
                CommandPayload::GeographicLocation(option) => option.clone(),
                // The name-only funnel reaches this arm with `CommandPayload::None`;
                // the bare selector is the read-only report.
                CommandPayload::None => GeographicLocationCommand::Report,
                _ => return Err(CadError::InvalidInput(
                    "GEOGRAPHICLOCATION takes REPORT, RESET, CLEAR or SET <crs_name> [options]; \
                     nothing was written"
                        .into(),
                )),
            };
        if session.app_mode() == AppMode::Viewer
            && !matches!(option, GeographicLocationCommand::Report)
        {
            return Err(CadError::PermissionDenied);
        }
        let current = self.drawing(command.document)?.georeference();
        match option {
            GeographicLocationCommand::Report => Ok(geographiclocation_outcome(
                "geographiclocation.report",
                report_georeference(current.as_ref()),
            )),
            GeographicLocationCommand::Reset => {
                let Some(stored) = current else {
                    return Ok(geographiclocation_outcome(
                        "geographiclocation.unchanged",
                        "GEOGRAPHICLOCATION: no georeference is stored; nothing was written"
                            .to_string(),
                    ));
                };
                self.write_georeference(
                    command.document,
                    Some(stored),
                    None,
                    "GEOGRAPHICLOCATION RESET",
                )?;
                Ok(geographiclocation_outcome(
                    "geographiclocation.cleared",
                    "GEOGRAPHICLOCATION: the stored georeference was cleared".to_string(),
                ))
            }
            GeographicLocationCommand::Set(spec) => {
                // Field validation keeps the stable `geographiclocation.<field>`
                // markers; a refusal happens before the write path is entered.
                let next = spec.into_georeference()?;
                if current.as_ref() == Some(&next) {
                    return Ok(geographiclocation_outcome(
                        "geographiclocation.unchanged",
                        format!(
                            "GEOGRAPHICLOCATION: the stored georeference already holds these \
                             values; nothing was written ({})",
                            describe_georeference(&next)
                        ),
                    ));
                }
                let message = format!("GEOGRAPHICLOCATION: {}", describe_georeference(&next));
                self.write_georeference(
                    command.document,
                    current,
                    Some(next),
                    "GEOGRAPHICLOCATION SET",
                )?;
                Ok(geographiclocation_outcome(
                    "geographiclocation.saved",
                    message,
                ))
            }
        }
    }

    /// Commit one whole-slot georeference write and record it as one undo step.
    ///
    /// A history refusal puts the record back, so a failed record never leaves
    /// a write the user cannot undo (same contract as `write_display`).
    pub(crate) fn write_georeference(
        &mut self,
        document: DocumentId,
        before: Option<GeoReference>,
        after: Option<GeoReference>,
        label: &str,
    ) -> CadResult<()> {
        let transaction = crate::app_drawing::next_transaction_id();
        let patch = cad_db::GeoReferencePatch {
            before,
            after: after.clone(),
        };
        {
            let document = self
                .workspace
                .documents
                .get_mut(&document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            Arc::make_mut(&mut document.drawing).apply_georeference(after, transaction, label)?;
        }
        let record = DrawingUndoRecord::entity_only(transaction, label.to_string(), Vec::new());
        if let Err(error) = self
            .history
            .entry(document)
            .or_default()
            .record_drawing_with_georeference(record, vec![patch.clone()])
        {
            // Put the record back: a refused history record must not leave a
            // write the user cannot undo.
            let document = self
                .workspace
                .documents
                .get_mut(&document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            Arc::make_mut(&mut document.drawing).apply_georeference_patches(
                std::slice::from_ref(&patch.inverse()),
                crate::app_drawing::next_transaction_id(),
                "GEOGRAPHICLOCATION rollback",
            )?;
            return Err(error);
        }
        Ok(())
    }
}

/// The read-only report text (the bare selector and `REPORT`).
fn report_georeference(current: Option<&GeoReference>) -> String {
    match current {
        None => "GEOGRAPHICLOCATION: no georeference is stored (all fields unset)".to_string(),
        Some(georeference) => format!(
            "GEOGRAPHICLOCATION: {}",
            describe_georeference(georeference)
        ),
    }
}

/// One stable single-line summary of the stored record.
///
/// The field names match `tables/georeference.json`. `datum` is not a stored
/// field in this model (the raw `definition` may carry it) and is reported as
/// `not separately modelled`; `definition`/`wkt` are reported by presence and
/// length rather than dumping a possibly megabyte string. Optional fields that
/// are unset say `not set`/`none`.
fn describe_georeference(georeference: &GeoReference) -> String {
    let kind = georeference.kind.map_or("not set", |kind| kind.key());
    let crs_name = match &georeference.crs_name {
        Some(name) => format!("{name:?}"),
        None => "not set".to_string(),
    };
    let epsg = match georeference.epsg {
        Some(code) => code.to_string(),
        None => "none".to_string(),
    };
    let unit = match &georeference.unit {
        Some(unit) => format!("{unit:?}"),
        None => "not set".to_string(),
    };
    let axes = match georeference.axes {
        Some([first, second]) => format!("[{}, {}]", first.key(), second.key()),
        None => "not set".to_string(),
    };
    let definition = if georeference.definition.is_empty() {
        "not stored".to_string()
    } else {
        format!("stored ({} chars)", georeference.definition.chars().count())
    };
    let wkt = match &georeference.wkt {
        Some(wkt) => format!("present ({} chars)", wkt.chars().count()),
        None => "none".to_string(),
    };
    format!(
        "is_georeferenced={}; kind={}; crs_name={}; epsg={}; unit={}; axes={}; datum=not separately \
         modelled; design_point={}; reference_point={}; north_direction={}; up_direction={}; \
         horizontal_unit_scale={}; vertical_unit_scale={}; horizontal_units={}; vertical_units={}; \
         scale_estimation_method={}; user_scale_factor={}; sea_level_correction={}; \
         sea_level_elevation={}; coordinate_projection_radius={}; definition={}; wkt={}",
        georeference.is_georeferenced,
        kind,
        crs_name,
        epsg,
        unit,
        axes,
        vector(&georeference.design_point),
        vector(&georeference.reference_point),
        describe_north(georeference.north_direction),
        vector(&georeference.up_direction),
        georeference.horizontal_unit_scale,
        georeference.vertical_unit_scale,
        georeference.horizontal_units,
        georeference.vertical_units,
        georeference.scale_estimation_method,
        georeference.user_scale_factor,
        georeference.sea_level_correction,
        georeference.sea_level_elevation,
        georeference.coordinate_projection_radius,
        definition,
        wkt,
    )
}

fn vector<const N: usize>(values: &[f64; N]) -> String {
    let mut out = String::from("[");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!("{value}"));
    }
    out.push(']');
    out
}

/// `north_direction` as the stored vector plus the clockwise-from-+Y angle when
/// the vector is non-zero (the R2009 GEODATA north-angle convention).
///
/// Display only: a component below `1e-12` (the `cos 90°`-style rounding dust
/// of a typed angle) is shown as `0`, and the angle is rounded to 1e-9 degree,
/// so a typed `NORTH 90` reports `[1, 0] (90 deg clockwise from +Y)`. The
/// stored `f64` values are not rounded by the write.
fn describe_north(direction: [f64; 2]) -> String {
    let [x, y] = direction;
    let component = |value: f64| {
        if value.abs() < 1e-12 {
            "0".to_string()
        } else {
            format!("{value}")
        }
    };
    if (x * x + y * y).sqrt() > 0.0 {
        let degrees = ((x.atan2(y).to_degrees().rem_euclid(360.0)) * 1e9).round() / 1e9;
        format!(
            "[{}, {}] ({degrees} deg clockwise from +Y)",
            component(x),
            component(y)
        )
    } else {
        format!(
            "[{}, {}] (zero vector: the north angle is undefined)",
            component(x),
            component(y)
        )
    }
}

fn geographiclocation_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
