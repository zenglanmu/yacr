//! `GEOGRAPHICLOCATION`: the typed document-georeference payload.
//!
//! `GEOGRAPHICLOCATION` used to be a Wave 22 named refusal. It is now a bounded
//! typed command over the **stored** document georeference
//! (`tables/georeference.json`, `.ymodel` minor 117):
//!
//! * bare `GEOGRAPHICLOCATION` / `GEOGRAPHICLOCATION REPORT` — read-only report
//!   of the stored record (Viewer-legal);
//! * `GEOGRAPHICLOCATION SET <crs_name> [options]` — replace the whole record
//!   with the typed modeled fields (Work-only, one revision / one undo step);
//! * `GEOGRAPHICLOCATION RESET` / `CLEAR` — clear the slot (Work-only, named
//!   no-op when nothing is stored).
//!
//! The command only stores and reports the record: it performs no coordinate
//! transformation, no projection, no geodetic calculation and no online-map or
//! GIS lookup. `SET` replaces the whole record; every unspecified modeled field
//! takes its documented default (no CRS field is guessed from another one).
//! `definition` is written empty and `wkt` is unset for a command-created
//! record: the connector export builds the coordinate-system definition from
//! the structured fields (`kind`/`epsg`/`crs_name`/`unit`/`axes`), and a
//! record missing any of those structured fields is still a valid *stored*
//! record (the export then reports `export.georeference.not_expressible`
//! instead of writing half a GEODATA).

use cad_domain::georeference::{
    GeoReferenceAxis, GeoReferenceKind, GEOREFERENCE_NAME_MAX_CHARS, GEOREFERENCE_UNIT_MAX_CHARS,
};
use cad_domain::{CadError, CadResult, GeoReference};

/// One typed `GEOGRAPHICLOCATION` payload.
#[derive(Debug, Clone, PartialEq)]
pub enum GeographicLocationCommand {
    /// `GEOGRAPHICLOCATION` / `GEOGRAPHICLOCATION REPORT`: read-only report.
    Report,
    /// `GEOGRAPHICLOCATION RESET` / `CLEAR`: clear the stored georeference.
    Reset,
    /// `GEOGRAPHICLOCATION SET <crs_name> [options]`: replace the record.
    Set(GeoReferenceSpec),
}

/// The typed fields of `GEOGRAPHICLOCATION SET`.
///
/// Only the modeled fields a typed line can name are here; `definition`, `wkt`,
/// `horizontal_units`/`vertical_units`, `horizontal_unit_scale`/
/// `vertical_unit_scale`, `scale_estimation_method`, `sea_level_*` and
/// `coordinate_projection_radius` are not typed options and take their
/// documented defaults on a full replacement.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoReferenceSpec {
    /// The CRS name (the one required field).
    pub crs_name: String,
    /// `EPSG <code>`: positive EPSG code.
    pub epsg: Option<u32>,
    /// `KIND PROJECTED|GEOGRAPHIC`.
    pub kind: Option<GeoReferenceKind>,
    /// `UNIT <unit>`: the linear unit name (`m`, `ft`, `degree`, ...).
    pub unit: Option<String>,
    /// `AXES <a1> <a2>`: the two coordinate-system axes in order.
    pub axes: Option<[GeoReferenceAxis; 2]>,
    /// `NORTH <deg>`: north direction in degrees clockwise from drawing +Y
    /// (0 = +Y, 90 = +X), the R2009 GEODATA north-angle convention; stored as
    /// the unit vector `(sin, cos)`.
    pub north_degrees: Option<f64>,
    /// `UP <x> <y> <z>`: the up direction vector.
    pub up_direction: Option<[f64; 3]>,
    /// `DESIGN <x> <y> <z>`: the design point in drawing coordinates.
    pub design_point: Option<[f64; 3]>,
    /// `REFERENCE <x> <y> <z>`: the reference point in the coordinate system.
    pub reference_point: Option<[f64; 3]>,
    /// `SCALE <factor>`: the user scale factor (positive).
    pub user_scale_factor: Option<f64>,
}

impl GeoReferenceSpec {
    /// Build the whole persisted record from the typed fields, validating every
    /// value with the stable `geographiclocation.<field>` markers.
    ///
    /// A refusal writes nothing: this function only builds a value; the caller
    /// knows it did not reach the database.
    pub fn into_georeference(self) -> CadResult<GeoReference> {
        let crs_name = self.crs_name.trim().to_string();
        if crs_name.is_empty() || crs_name.chars().count() > GEOREFERENCE_NAME_MAX_CHARS {
            return Err(invalid(
                "crs_name",
                format!(
                    "expected 1..={GEOREFERENCE_NAME_MAX_CHARS} non-blank characters, got {:?}",
                    self.crs_name
                ),
            ));
        }
        let unit = match self.unit {
            None => None,
            Some(unit) => {
                let unit = unit.trim().to_string();
                if unit.is_empty() || unit.chars().count() > GEOREFERENCE_UNIT_MAX_CHARS {
                    return Err(invalid(
                        "unit",
                        format!(
                            "expected 1..={GEOREFERENCE_UNIT_MAX_CHARS} non-blank characters, \
                             got {:?}",
                            unit
                        ),
                    ));
                }
                Some(unit)
            }
        };
        if self.epsg == Some(0) {
            return Err(invalid("epsg", "the EPSG code must be a positive integer"));
        }
        if self
            .north_degrees
            .is_some_and(|degrees| !degrees.is_finite())
        {
            return Err(invalid("north", "the north angle must be finite"));
        }
        for (field, values) in [
            ("up", self.up_direction.as_ref()),
            ("design", self.design_point.as_ref()),
            ("reference", self.reference_point.as_ref()),
        ] {
            if values.is_some_and(|values| values.iter().any(|value| !value.is_finite())) {
                return Err(invalid(field, "every coordinate must be finite"));
            }
        }
        if self
            .user_scale_factor
            .is_some_and(|scale| !scale.is_finite() || scale <= 0.0)
        {
            return Err(invalid(
                "scale",
                "the scale factor must be finite and positive",
            ));
        }
        let north_direction = match self.north_degrees {
            Some(degrees) => {
                let radians = degrees.to_radians();
                [radians.sin(), radians.cos()]
            }
            None => [0.0, 1.0],
        };
        let georeference = GeoReference {
            is_georeferenced: true,
            kind: self.kind,
            crs_name: Some(crs_name),
            epsg: self.epsg,
            unit,
            axes: self.axes,
            wkt: None,
            definition: String::new(),
            design_point: self.design_point.unwrap_or([0.0, 0.0, 0.0]),
            reference_point: self.reference_point.unwrap_or([0.0, 0.0, 0.0]),
            north_direction,
            up_direction: self.up_direction.unwrap_or([0.0, 0.0, 1.0]),
            horizontal_unit_scale: 1.0,
            vertical_unit_scale: 1.0,
            horizontal_units: 0,
            vertical_units: 0,
            scale_estimation_method: 1,
            user_scale_factor: self.user_scale_factor.unwrap_or(1.0),
            sea_level_correction: false,
            sea_level_elevation: 0.0,
            coordinate_projection_radius: 0.0,
        };
        georeference.validate()?;
        Ok(georeference)
    }
}

fn invalid(field: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!(
        "geographiclocation.{field}: {}; nothing was written",
        detail.into()
    ))
}
