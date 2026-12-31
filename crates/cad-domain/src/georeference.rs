//! Document-level georeference (`tables/georeference.json`, `.ymodel` minor
//! 117).
//!
//! The table is one JSON object (the single row of the table) holding the
//! drawing's model-space georeference as read from / written to an acadrust
//! `GeoData` object:
//!
//! ```json
//! {
//!   "is_georeferenced": true,
//!   "kind": "projected",
//!   "crs_name": "S-JTSK / Krovak East North",
//!   "epsg": 5514,
//!   "unit": "m",
//!   "axes": ["east", "north"],
//!   "definition": "<?xml ...>",
//!   "design_point": [0.0, 0.0, 0.0],
//!   "reference_point": [-742900.0, -1043000.0, 0.0],
//!   "north_direction": [0.0, 1.0],
//!   "up_direction": [0.0, 0.0, 1.0],
//!   "horizontal_unit_scale": 1.0,
//!   "vertical_unit_scale": 1.0,
//!   "horizontal_units": 6,
//!   "vertical_units": 6,
//!   "scale_estimation_method": 1,
//!   "user_scale_factor": 1.0,
//!   "sea_level_correction": false,
//!   "sea_level_elevation": 0.0,
//!   "coordinate_projection_radius": 0.0
//! }
//! ```
//!
//! * `is_georeferenced` is the document-level flag: it is true when the source
//!   GEODATA declared a projected or geographic coordinate system
//!   (`coordinate_type` 2/3). A persisted table record is only kept when it is
//!   true; the snapshot/store codec normalizes a false record away (no table).
//! * `kind`, `crs_name`, `epsg`, `unit`, `axes` and `wkt` are the parsed
//!   structured view of the coordinate-system definition. They are optional
//!   because a source definition acadrust understands may still be outside the
//!   MapGuide short form this build parses: the connector reports a named
//!   partial diagnostic and stores only what was actually parsed. There is no
//!   EPSG database here; the code, name, unit and axes are whatever the source
//!   definition carried, never a lookup.
//! * `definition` is the raw coordinate-system definition string (MapGuide XML
//!   on R2010+, a WKT PROJCS string on R2009), kept verbatim so a re-export
//!   writes the same definition back. `wkt` is the separate legacy WKT field
//!   (`coordinate_system_wkt` in acadrust).
//! * The geometry/unit fields are the `GeoData` scalars this build consumes and
//!   writes back: the design/reference points, north/up directions, horizontal
//!   and vertical unit codes/scales, scale estimation method, user scale factor,
//!   sea-level correction/elevation and the coordinate-projection radius.
//!   Everything is finite (no NaN/inf is ever stored).
//!
//! The codec is strict: a present table must hold exactly one object row,
//! unknown keys and wrong value types are refused rather than defaulted, and
//! missing required keys are refused. The writer emits the table only when the
//! database actually holds a georeference, so a document without one keeps its
//! lower minor.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{CadError, CadResult};

/// Stable refusal markers.
pub mod markers {
    /// The row or one of its values is malformed.
    pub const GEOREFERENCE_INVALID: &str = "georeference.invalid";
    /// The write would not change the stored georeference.
    pub const GEOREFERENCE_NO_CHANGE: &str = "georeference.no_change";
}

/// Longest accepted CRS name, in characters.
pub const GEOREFERENCE_NAME_MAX_CHARS: usize = 256;
/// Longest accepted unit token, in characters.
pub const GEOREFERENCE_UNIT_MAX_CHARS: usize = 64;
/// Longest accepted coordinate-system definition, in characters.
pub const GEOREFERENCE_DEFINITION_MAX_CHARS: usize = 1_048_576;
/// Longest accepted WKT string, in characters.
pub const GEOREFERENCE_WKT_MAX_CHARS: usize = 1_048_576;

/// Whether the declared coordinate system is projected or geographic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeoReferenceKind {
    /// A projected grid (acadrust `coordinate_type` 2).
    Projected,
    /// Latitude/longitude (acadrust `coordinate_type` 3).
    Geographic,
}

impl GeoReferenceKind {
    /// The canonical JSON token.
    pub const fn key(self) -> &'static str {
        match self {
            GeoReferenceKind::Projected => "projected",
            GeoReferenceKind::Geographic => "geographic",
        }
    }

    /// Parse the canonical JSON token (ASCII case-insensitive).
    pub fn parse(token: &str) -> Option<Self> {
        match token.to_ascii_lowercase().as_str() {
            "projected" => Some(GeoReferenceKind::Projected),
            "geographic" => Some(GeoReferenceKind::Geographic),
            _ => None,
        }
    }
}

/// One axis direction of the coordinate system (acadrust `GeoAxis`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeoReferenceAxis {
    East,
    West,
    North,
    South,
}

impl GeoReferenceAxis {
    /// The canonical JSON token.
    pub const fn key(self) -> &'static str {
        match self {
            GeoReferenceAxis::East => "east",
            GeoReferenceAxis::West => "west",
            GeoReferenceAxis::North => "north",
            GeoReferenceAxis::South => "south",
        }
    }

    /// Parse the canonical JSON token (ASCII case-insensitive).
    pub fn parse(token: &str) -> Option<Self> {
        match token.to_ascii_lowercase().as_str() {
            "east" | "e" | "easting" => Some(GeoReferenceAxis::East),
            "west" | "w" | "westing" => Some(GeoReferenceAxis::West),
            "north" | "n" | "northing" => Some(GeoReferenceAxis::North),
            "south" | "s" | "southing" => Some(GeoReferenceAxis::South),
            _ => None,
        }
    }
}

/// One persisted georeference record (`tables/georeference.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoReference {
    /// The document-level georeference flag (see the module docs).
    pub is_georeferenced: bool,
    /// Parsed projected/geographic kind; `None` when the definition could not be
    /// parsed or disagreed with the source coordinate type.
    pub kind: Option<GeoReferenceKind>,
    /// CRS name parsed from the definition.
    pub crs_name: Option<String>,
    /// EPSG code parsed from the definition (there is no EPSG database here).
    pub epsg: Option<u32>,
    /// Unit name parsed from the definition (`m`, `ft`, `degree`, ...).
    pub unit: Option<String>,
    /// First and second axis in the definition's order.
    pub axes: Option<[GeoReferenceAxis; 2]>,
    /// The legacy WKT field (`GeoData::coordinate_system_wkt`), when non-empty.
    pub wkt: Option<String>,
    /// The raw coordinate-system definition string, kept verbatim.
    pub definition: String,
    /// Design point in drawing coordinates.
    pub design_point: [f64; 3],
    /// Reference point in the coordinate system.
    pub reference_point: [f64; 3],
    /// North direction vector.
    pub north_direction: [f64; 2],
    /// Up direction vector.
    pub up_direction: [f64; 3],
    /// Horizontal unit scale (metres per drawing unit).
    pub horizontal_unit_scale: f64,
    /// Vertical unit scale.
    pub vertical_unit_scale: f64,
    /// Horizontal unit code (`$INSUNITS`-compatible, 0 = unitless/unknown).
    pub horizontal_units: i32,
    /// Vertical unit code.
    pub vertical_units: i32,
    /// Scale estimation method.
    pub scale_estimation_method: i32,
    /// User scale factor.
    pub user_scale_factor: f64,
    /// Sea-level correction enabled flag.
    pub sea_level_correction: bool,
    /// Sea-level elevation.
    pub sea_level_elevation: f64,
    /// Coordinate projection radius.
    pub coordinate_projection_radius: f64,
}

impl GeoReference {
    /// Validate every field: finite scalars, bounded strings, and a
    /// non-georeferenced record must not carry a CRS.
    pub fn validate(&self) -> CadResult<()> {
        if self.kind.is_some() && !self.is_georeferenced {
            return Err(invalid(
                "kind is set but is_georeferenced is false; a coordinate-system kind declares a \
                 georeference",
            ));
        }
        if !self.is_georeferenced
            && (self.crs_name.is_some()
                || self.epsg.is_some()
                || self.unit.is_some()
                || self.axes.is_some()
                || self.wkt.is_some())
        {
            return Err(invalid(
                "a non-georeferenced record must not carry CRS fields",
            ));
        }
        for (key, value) in [
            ("design_point", self.design_point[0]),
            ("design_point", self.design_point[1]),
            ("design_point", self.design_point[2]),
            ("reference_point", self.reference_point[0]),
            ("reference_point", self.reference_point[1]),
            ("reference_point", self.reference_point[2]),
            ("north_direction", self.north_direction[0]),
            ("north_direction", self.north_direction[1]),
            ("up_direction", self.up_direction[0]),
            ("up_direction", self.up_direction[1]),
            ("up_direction", self.up_direction[2]),
            ("horizontal_unit_scale", self.horizontal_unit_scale),
            ("vertical_unit_scale", self.vertical_unit_scale),
            ("user_scale_factor", self.user_scale_factor),
            ("sea_level_elevation", self.sea_level_elevation),
            (
                "coordinate_projection_radius",
                self.coordinate_projection_radius,
            ),
        ] {
            if !value.is_finite() {
                return Err(invalid(format!("{key} must be finite")));
            }
        }
        if let Some(name) = &self.crs_name {
            if name.trim().is_empty() || name.chars().count() > GEOREFERENCE_NAME_MAX_CHARS {
                return Err(invalid(format!(
                    "crs_name must be 1..={GEOREFERENCE_NAME_MAX_CHARS} non-blank characters"
                )));
            }
        }
        if let Some(unit) = &self.unit {
            if unit.trim().is_empty() || unit.chars().count() > GEOREFERENCE_UNIT_MAX_CHARS {
                return Err(invalid(format!(
                    "unit must be 1..={GEOREFERENCE_UNIT_MAX_CHARS} non-blank characters"
                )));
            }
        }
        if let Some(wkt) = &self.wkt {
            if wkt.trim().is_empty() || wkt.chars().count() > GEOREFERENCE_WKT_MAX_CHARS {
                return Err(invalid(format!(
                    "wkt must be 1..={GEOREFERENCE_WKT_MAX_CHARS} non-blank characters"
                )));
            }
        }
        if self.definition.chars().count() > GEOREFERENCE_DEFINITION_MAX_CHARS {
            return Err(invalid(format!(
                "definition must be at most {GEOREFERENCE_DEFINITION_MAX_CHARS} characters"
            )));
        }
        if self.epsg == Some(0) {
            return Err(invalid("epsg must be a positive code when set"));
        }
        Ok(())
    }

    /// Encode the one table row: required fields always, optional fields only
    /// when set.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert(
            "is_georeferenced".into(),
            Value::Bool(self.is_georeferenced),
        );
        if let Some(kind) = self.kind {
            row.insert("kind".into(), Value::from(kind.key()));
        }
        if let Some(name) = &self.crs_name {
            row.insert("crs_name".into(), Value::from(name.clone()));
        }
        if let Some(epsg) = self.epsg {
            row.insert("epsg".into(), Value::from(epsg));
        }
        if let Some(unit) = &self.unit {
            row.insert("unit".into(), Value::from(unit.clone()));
        }
        if let Some(axes) = self.axes {
            row.insert(
                "axes".into(),
                Value::Array(vec![Value::from(axes[0].key()), Value::from(axes[1].key())]),
            );
        }
        if let Some(wkt) = &self.wkt {
            row.insert("wkt".into(), Value::from(wkt.clone()));
        }
        row.insert("definition".into(), Value::from(self.definition.clone()));
        row.insert("design_point".into(), f64_array(&self.design_point));
        row.insert("reference_point".into(), f64_array(&self.reference_point));
        row.insert("north_direction".into(), f64_array(&self.north_direction));
        row.insert("up_direction".into(), f64_array(&self.up_direction));
        row.insert(
            "horizontal_unit_scale".into(),
            Value::from(self.horizontal_unit_scale),
        );
        row.insert(
            "vertical_unit_scale".into(),
            Value::from(self.vertical_unit_scale),
        );
        row.insert(
            "horizontal_units".into(),
            Value::from(self.horizontal_units),
        );
        row.insert("vertical_units".into(), Value::from(self.vertical_units));
        row.insert(
            "scale_estimation_method".into(),
            Value::from(self.scale_estimation_method),
        );
        row.insert(
            "user_scale_factor".into(),
            Value::from(self.user_scale_factor),
        );
        row.insert(
            "sea_level_correction".into(),
            Value::Bool(self.sea_level_correction),
        );
        row.insert(
            "sea_level_elevation".into(),
            Value::from(self.sea_level_elevation),
        );
        row.insert(
            "coordinate_projection_radius".into(),
            Value::from(self.coordinate_projection_radius),
        );
        Value::Object(row)
    }

    /// Decode one row strictly; unknown keys, wrong types, missing required
    /// keys and invalid values are refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("a georeference row must be a JSON object"));
        };
        const KEYS: [&str; 21] = [
            "is_georeferenced",
            "kind",
            "crs_name",
            "epsg",
            "unit",
            "axes",
            "wkt",
            "definition",
            "design_point",
            "reference_point",
            "north_direction",
            "up_direction",
            "horizontal_unit_scale",
            "vertical_unit_scale",
            "horizontal_units",
            "vertical_units",
            "scale_estimation_method",
            "user_scale_factor",
            "sea_level_correction",
            "sea_level_elevation",
            "coordinate_projection_radius",
        ];
        if let Some(key) = row.keys().find(|key| !KEYS.contains(&key.as_str())) {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let is_georeferenced = decode_bool(row.get("is_georeferenced"), "is_georeferenced")?;
        let kind = match row.get("kind") {
            None | Some(Value::Null) => None,
            Some(value) => {
                let token = decode_string(value, "kind")?;
                Some(GeoReferenceKind::parse(&token).ok_or_else(|| {
                    invalid(format!(
                        "kind: expected \"projected\" or \"geographic\", got {token:?}"
                    ))
                })?)
            }
        };
        let crs_name = decode_optional_string(row.get("crs_name"), "crs_name")?;
        let epsg = match row.get("epsg") {
            None | Some(Value::Null) => None,
            Some(value) => {
                let raw = value
                    .as_u64()
                    .ok_or_else(|| invalid("epsg: expected an unsigned integer"))?;
                Some(
                    u32::try_from(raw)
                        .map_err(|_| invalid("epsg: value is out of range for a u32"))?,
                )
            }
        };
        let unit = decode_optional_string(row.get("unit"), "unit")?;
        let axes = match row.get("axes") {
            None | Some(Value::Null) => None,
            Some(Value::Array(items)) if items.len() == 2 => {
                let first = decode_string(&items[0], "axes[0]")?;
                let second = decode_string(&items[1], "axes[1]")?;
                let first = GeoReferenceAxis::parse(&first)
                    .ok_or_else(|| invalid(format!("axes[0]: unknown axis {first:?}")))?;
                let second = GeoReferenceAxis::parse(&second)
                    .ok_or_else(|| invalid(format!("axes[1]: unknown axis {second:?}")))?;
                Some([first, second])
            }
            Some(_) => {
                return Err(invalid("axes: expected an array of two axis names"));
            }
        };
        let wkt = decode_optional_string(row.get("wkt"), "wkt")?;
        let definition = decode_required_string(row.get("definition"), "definition")?;
        let design_point = decode_f64_array::<3>(row.get("design_point"), "design_point")?;
        let reference_point = decode_f64_array::<3>(row.get("reference_point"), "reference_point")?;
        let north_direction = decode_f64_array::<2>(row.get("north_direction"), "north_direction")?;
        let up_direction = decode_f64_array::<3>(row.get("up_direction"), "up_direction")?;
        let horizontal_unit_scale =
            decode_f64(row.get("horizontal_unit_scale"), "horizontal_unit_scale")?;
        let vertical_unit_scale =
            decode_f64(row.get("vertical_unit_scale"), "vertical_unit_scale")?;
        let horizontal_units = decode_i32(row.get("horizontal_units"), "horizontal_units")?;
        let vertical_units = decode_i32(row.get("vertical_units"), "vertical_units")?;
        let scale_estimation_method = decode_i32(
            row.get("scale_estimation_method"),
            "scale_estimation_method",
        )?;
        let user_scale_factor = decode_f64(row.get("user_scale_factor"), "user_scale_factor")?;
        let sea_level_correction =
            decode_bool(row.get("sea_level_correction"), "sea_level_correction")?;
        let sea_level_elevation =
            decode_f64(row.get("sea_level_elevation"), "sea_level_elevation")?;
        let coordinate_projection_radius = decode_f64(
            row.get("coordinate_projection_radius"),
            "coordinate_projection_radius",
        )?;
        let georeference = GeoReference {
            is_georeferenced,
            kind,
            crs_name,
            epsg,
            unit,
            axes,
            wkt,
            definition,
            design_point,
            reference_point,
            north_direction,
            up_direction,
            horizontal_unit_scale,
            vertical_unit_scale,
            horizontal_units,
            vertical_units,
            scale_estimation_method,
            user_scale_factor,
            sea_level_correction,
            sea_level_elevation,
            coordinate_projection_radius,
        };
        georeference.validate()?;
        Ok(georeference)
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!(
        "{}: {}",
        markers::GEOREFERENCE_INVALID,
        detail.into()
    ))
}

fn f64_array(values: &[f64]) -> Value {
    Value::Array(values.iter().map(|value| Value::from(*value)).collect())
}

fn decode_string(value: &Value, key: &str) -> CadResult<String> {
    value
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| invalid(format!("{key}: expected a string")))
}

fn decode_required_string(value: Option<&Value>, key: &str) -> CadResult<String> {
    let value = value.ok_or_else(|| invalid(format!("{key}: missing")))?;
    decode_string(value, key)
}

fn decode_optional_string(value: Option<&Value>, key: &str) -> CadResult<Option<String>> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(value) => Ok(Some(decode_string(value, key)?)),
    }
}

fn decode_bool(value: Option<&Value>, key: &str) -> CadResult<bool> {
    value
        .and_then(Value::as_bool)
        .ok_or_else(|| invalid(format!("{key}: expected a boolean")))
}

fn decode_f64(value: Option<&Value>, key: &str) -> CadResult<f64> {
    let number = value
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid(format!("{key}: expected a number")))?;
    if !number.is_finite() {
        return Err(invalid(format!("{key}: must be finite")));
    }
    Ok(number)
}

fn decode_i32(value: Option<&Value>, key: &str) -> CadResult<i32> {
    let number = value
        .and_then(Value::as_i64)
        .ok_or_else(|| invalid(format!("{key}: expected an integer")))?;
    i32::try_from(number).map_err(|_| invalid(format!("{key}: value is out of range for i32")))
}

fn decode_f64_array<const N: usize>(value: Option<&Value>, key: &str) -> CadResult<[f64; N]> {
    let Some(Value::Array(items)) = value else {
        return Err(invalid(format!("{key}: expected an array of {N} numbers")));
    };
    if items.len() != N {
        return Err(invalid(format!(
            "{key}: expected an array of {N} numbers, got {}",
            items.len()
        )));
    }
    let mut result = [0.0; N];
    for (index, item) in items.iter().enumerate() {
        let number = item
            .as_f64()
            .ok_or_else(|| invalid(format!("{key}[{index}]: expected a number")))?;
        if !number.is_finite() {
            return Err(invalid(format!("{key}[{index}]: must be finite")));
        }
        result[index] = number;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> GeoReference {
        GeoReference {
            is_georeferenced: true,
            kind: Some(GeoReferenceKind::Projected),
            crs_name: Some("S-JTSK / Krovak East North".into()),
            epsg: Some(5514),
            unit: Some("m".into()),
            axes: Some([GeoReferenceAxis::East, GeoReferenceAxis::North]),
            wkt: Some("PROJCS[\"S-JTSK / Krovak East North\"]".into()),
            definition: "<Dictionary/>".into(),
            design_point: [-742_925.25, -1_043_020.5, 0.0],
            reference_point: [-742_900.0, -1_043_000.0, 0.0],
            north_direction: [0.0, 1.0],
            up_direction: [0.0, 0.0, 1.0],
            horizontal_unit_scale: 1.0,
            vertical_unit_scale: 1.0,
            horizontal_units: 6,
            vertical_units: 6,
            scale_estimation_method: 1,
            user_scale_factor: 1.0,
            sea_level_correction: false,
            sea_level_elevation: 0.0,
            coordinate_projection_radius: 0.0,
        }
    }

    #[test]
    fn a_georeference_row_round_trips_through_json() {
        let georeference = sample();
        let row = georeference.to_json();
        assert_eq!(GeoReference::from_json(&row).unwrap(), georeference);
    }

    #[test]
    fn optional_fields_are_omitted_when_unset() {
        let mut georeference = sample();
        georeference.kind = None;
        georeference.crs_name = None;
        georeference.epsg = None;
        georeference.unit = None;
        georeference.axes = None;
        georeference.wkt = None;
        georeference.is_georeferenced = false;
        georeference.definition = String::new();
        let row = georeference.to_json();
        let object = row.as_object().unwrap();
        for key in ["kind", "crs_name", "epsg", "unit", "axes", "wkt"] {
            assert!(!object.contains_key(key), "{key} must be omitted");
        }
        assert_eq!(GeoReference::from_json(&row).unwrap(), georeference);
    }

    #[test]
    fn unknown_keys_and_wrong_types_are_refused() {
        let mut row = sample().to_json();
        row.as_object_mut()
            .unwrap()
            .insert("extra".into(), Value::Bool(true));
        let error = GeoReference::from_json(&row).unwrap_err();
        assert!(error.to_string().contains("unknown field"), "{error}");
        let mut row = sample().to_json();
        row.as_object_mut()
            .unwrap()
            .insert("epsg".into(), Value::from("5514"));
        assert!(GeoReference::from_json(&row).is_err());
    }

    #[test]
    fn kind_and_non_georeferenced_contradictions_are_refused() {
        let mut georeference = sample();
        georeference.is_georeferenced = false;
        assert!(georeference.validate().is_err());
        let mut georeference = sample();
        georeference.kind = None;
        georeference.is_georeferenced = false;
        georeference.crs_name = None;
        georeference.epsg = None;
        georeference.unit = None;
        georeference.axes = None;
        georeference.wkt = None;
        assert!(georeference.validate().is_ok());
    }

    #[test]
    fn non_finite_scalars_are_refused() {
        let mut georeference = sample();
        georeference.horizontal_unit_scale = f64::NAN;
        assert!(georeference.validate().is_err());
    }

    #[test]
    fn the_serde_shape_matches_the_table_shape() {
        let georeference = sample();
        let text = serde_json::to_string(&georeference).unwrap();
        let decoded: GeoReference = serde_json::from_str(&text).unwrap();
        assert_eq!(decoded, georeference);
    }
}
