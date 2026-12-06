//! Imported source surfaces (`tables/source-views.json`, `.ymodel` minor 58).
//!
//! A source surface is **metadata about the imported file's own view/sheet
//! structure**, not a Yacr named view. RVT projects carry hundreds of views,
//! sheets and viewports; this table records their identity so the project
//! browser can show them without inventing a camera or a `VIEW RESTORE` action.
//!
//! # What is stored
//!
//! * `view`: a `DBView*` record. `is_3d` is `true` only for a `DBView3d`;
//!   `has_camera` says whether the source record carried a readable camera.
//!   `restore` names the Yacr named view created from a camera **that also had a
//!   target**; a source view without a target stays informational.
//! * `sheet`: a sheet record with its number.
//! * `viewport`: a placed viewport; `parent` is the sheet's source id and
//!   `name` is its detail number (or the source view name when it has none).
//!
//! # Honest boundaries
//!
//! The row is a fact read from the source file, nothing more. It never carries
//! a synthesized camera, a saved 2D camera or a work plane, so it cannot be
//! mistaken for a restorable named view. A document with no source rows writes
//! no table and stays at its lower minor.

#![allow(unused_imports, unused_macros)]
use serde_json::{Map, Value};

use crate::{CadError, CadResult};

/// Maximum source rows retained per document.
///
/// A real RVT project can be large (the local 2024 sample has 165 views, 8
/// sheets and 161 viewports); the cap is a refusal, never a truncation.
pub const SOURCE_SURFACE_CAP: usize = 4096;
/// Maximum stored name / number / class length, in characters.
const MAX_TEXT: usize = 256;
/// Maximum connector token length.
const MAX_SOURCE: usize = 32;

/// Stable refusal markers.
pub mod markers {
    pub const SOURCE_SURFACE_INVALID: &str = "source_surface.invalid";
    pub const SOURCE_SURFACE_DUPLICATE: &str = "source_surface.duplicate";
    pub const SOURCE_SURFACE_CAP: &str = "source_surface.cap_exceeded";
}

/// What kind of source record a row describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceSurfaceKind {
    /// A `DBView*` view.
    View,
    /// A sheet.
    Sheet,
    /// A viewport placed on a sheet.
    Viewport,
}

impl SourceSurfaceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SourceSurfaceKind::View => "view",
            SourceSurfaceKind::Sheet => "sheet",
            SourceSurfaceKind::Viewport => "viewport",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "view" => Some(SourceSurfaceKind::View),
            "sheet" => Some(SourceSurfaceKind::Sheet),
            "viewport" => Some(SourceSurfaceKind::Viewport),
            _ => None,
        }
    }
}

/// One imported source view/sheet/viewport row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSurface {
    /// The source file's own element id.
    pub id: u64,
    pub kind: SourceSurfaceKind,
    /// The source view's name (or the viewport's detail number / view name).
    pub name: String,
    /// A sheet number, for `kind = sheet`.
    pub number: Option<String>,
    /// The owning sheet's source id, for `kind = viewport`.
    pub parent: Option<u64>,
    /// The source class token (`DBView3d`, `Viewport`, …).
    pub class: Option<String>,
    /// `Some(true)` only for a `DBView3d`.
    pub is_3d: Option<bool>,
    /// Whether the source record carried a readable camera. The camera itself is
    /// deliberately not stored.
    pub has_camera: bool,
    /// The connector token (`rvt`).
    pub source: String,
    /// An existing Yacr named view this source row can restore, when the source
    /// camera was readable and had a target. `None` means the row is
    /// informational only.
    pub restore: Option<String>,
}

impl SourceSurface {
    /// Check one row. Nothing is clamped and no default is invented.
    pub fn validate(&self) -> CadResult<()> {
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > MAX_TEXT || name.chars().any(char::is_control)
        {
            return Err(invalid(
                "name",
                format!("{:?} is not a usable source-surface name", self.name),
            ));
        }
        if self.source.trim().is_empty()
            || self.source.chars().count() > MAX_SOURCE
            || self.source.chars().any(char::is_control)
        {
            return Err(invalid(
                "source",
                format!("{:?} is not a connector token", self.source),
            ));
        }
        if let Some(restore) = self.restore.as_deref() {
            if self.kind != SourceSurfaceKind::View || restore.trim().is_empty() {
                return Err(invalid(
                    "restore",
                    "only a named source view may point at a restorable named view",
                ));
            }
        }
        for (field, value) in [
            ("number", &self.number),
            ("class", &self.class),
            ("restore", &self.restore),
        ] {
            if let Some(value) = value {
                if value.chars().count() > MAX_TEXT || value.chars().any(char::is_control) {
                    return Err(invalid(
                        field,
                        format!("{value:?} is too long or has controls"),
                    ));
                }
            }
        }
        match self.kind {
            SourceSurfaceKind::Sheet => {
                if self.number.as_deref().unwrap_or("").trim().is_empty() {
                    return Err(invalid("number", "a sheet row needs its sheet number"));
                }
                if self.parent.is_some() {
                    return Err(invalid("parent", "a sheet is not placed on another sheet"));
                }
            }
            SourceSurfaceKind::View => {
                if self.parent.is_some() {
                    return Err(invalid("parent", "a view has no sheet parent"));
                }
            }
            SourceSurfaceKind::Viewport => {
                if self.has_camera {
                    return Err(invalid("has_camera", "a viewport is not a camera view"));
                }
            }
        }
        Ok(())
    }

    /// Encode one row.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("kind".into(), Value::from(self.kind.as_str()));
        row.insert("name".into(), Value::from(self.name.as_str()));
        row.insert(
            "number".into(),
            self.number.as_deref().map_or(Value::Null, Value::from),
        );
        row.insert(
            "parent".into(),
            self.parent.map_or(Value::Null, Value::from),
        );
        row.insert(
            "class".into(),
            self.class.as_deref().map_or(Value::Null, Value::from),
        );
        row.insert("is_3d".into(), self.is_3d.map_or(Value::Null, Value::from));
        row.insert("has_camera".into(), Value::from(self.has_camera));
        row.insert("source".into(), Value::from(self.source.as_str()));
        row.insert(
            "restore".into(),
            self.restore.as_deref().map_or(Value::Null, Value::from),
        );
        Value::Object(row)
    }

    /// Decode one row strictly (unknown and missing fields are refused).
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(map) = value else {
            return Err(invalid("row", "expected a JSON object"));
        };
        let mut map = map.clone();
        let id = take_u64(&mut map, "id")?;
        let kind_text = take_string(&mut map, "kind")?;
        let kind = SourceSurfaceKind::parse(&kind_text)
            .ok_or_else(|| invalid("kind", format!("unknown source-surface kind {kind_text:?}")))?;
        let name = take_string(&mut map, "name")?;
        let number = take_opt_string(&mut map, "number")?;
        let parent = take_opt_u64(&mut map, "parent")?;
        let class = take_opt_string(&mut map, "class")?;
        let is_3d = match map.remove("is_3d") {
            Some(Value::Null) => None,
            Some(Value::Bool(value)) => Some(value),
            Some(other) => {
                return Err(invalid(
                    "is_3d",
                    format!("expected a bool or null, got {other:?}"),
                ))
            }
            None => return Err(invalid("is_3d", "missing field")),
        };
        let has_camera = match map.remove("has_camera") {
            Some(Value::Bool(value)) => value,
            Some(other) => {
                return Err(invalid(
                    "has_camera",
                    format!("expected a bool, got {other:?}"),
                ))
            }
            None => return Err(invalid("has_camera", "missing field")),
        };
        let source = take_string(&mut map, "source")?;
        let restore = take_opt_string(&mut map, "restore")?;
        if let Some(key) = map.keys().min() {
            return Err(invalid(
                "row",
                format!("unknown field {key:?} (this writer cannot preserve it)"),
            ));
        }
        let row = SourceSurface {
            id,
            kind,
            name,
            number,
            parent,
            class,
            is_3d,
            has_camera,
            source,
            restore,
        };
        row.validate()?;
        Ok(row)
    }
}

/// The bounded source-surface table.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceSurfaceTable {
    rows: Vec<SourceSurface>,
}

impl SourceSurfaceTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn rows(&self) -> &[SourceSurface] {
        &self.rows
    }

    /// Resolve one row by its source id.
    pub fn resolve(&self, id: u64) -> Option<&SourceSurface> {
        self.rows.iter().find(|row| row.id == id)
    }

    /// Clear a restore link that did not produce a named view.
    pub fn clear_restore(&mut self, id: u64) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.id == id) {
            row.restore = None;
        }
    }

    /// Build a table from already-validated rows, refusing duplicates and the cap.
    pub fn from_rows(rows: Vec<SourceSurface>) -> CadResult<Self> {
        if rows.len() > SOURCE_SURFACE_CAP {
            return Err(CadError::InvalidInput(format!(
                "{}: {} rows exceed the {SOURCE_SURFACE_CAP}-row cap",
                markers::SOURCE_SURFACE_CAP,
                rows.len()
            )));
        }
        let mut seen = std::collections::BTreeSet::new();
        for row in &rows {
            row.validate()?;
            if !seen.insert(row.id) {
                return Err(CadError::InvalidInput(format!(
                    "{}: source id {} appears twice",
                    markers::SOURCE_SURFACE_DUPLICATE,
                    row.id
                )));
            }
        }
        Ok(Self { rows })
    }

    /// Encode every row, in stored order.
    pub fn to_json(&self) -> Vec<Value> {
        self.rows.iter().map(SourceSurface::to_json).collect()
    }

    /// Decode a strict JSON row array.
    pub fn from_json(rows: &[Value]) -> CadResult<Self> {
        let mut decoded = Vec::with_capacity(rows.len());
        for value in rows {
            decoded.push(SourceSurface::from_json(value)?);
        }
        Self::from_rows(decoded)
    }
}

fn invalid(field: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!(
        "{}: {field}: {detail}",
        markers::SOURCE_SURFACE_INVALID
    ))
}

fn take_string(map: &mut Map<String, Value>, field: &str) -> CadResult<String> {
    match map.remove(field) {
        Some(Value::String(value)) => Ok(value),
        Some(other) => Err(invalid(field, format!("expected a string, got {other:?}"))),
        None => Err(invalid(field, "missing field")),
    }
}

fn take_opt_string(map: &mut Map<String, Value>, field: &str) -> CadResult<Option<String>> {
    match map.remove(field) {
        Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value)),
        Some(other) => Err(invalid(
            field,
            format!("expected a string or null, got {other:?}"),
        )),
        None => Err(invalid(field, "missing field")),
    }
}

fn take_u64(map: &mut Map<String, Value>, field: &str) -> CadResult<u64> {
    match map.remove(field) {
        Some(Value::Number(value)) => value
            .as_u64()
            .ok_or_else(|| invalid(field, format!("expected a u64, got {value}"))),
        Some(other) => Err(invalid(field, format!("expected a number, got {other:?}"))),
        None => Err(invalid(field, "missing field")),
    }
}

fn take_opt_u64(map: &mut Map<String, Value>, field: &str) -> CadResult<Option<u64>> {
    match map.remove(field) {
        Some(Value::Null) => Ok(None),
        Some(Value::Number(value)) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| invalid(field, format!("expected a u64 or null, got {value}"))),
        Some(other) => Err(invalid(
            field,
            format!("expected a number or null, got {other:?}"),
        )),
        None => Err(invalid(field, "missing field")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: u64, kind: SourceSurfaceKind, name: &str) -> SourceSurface {
        SourceSurface {
            id,
            kind,
            name: name.into(),
            number: None,
            parent: None,
            class: Some("DBView3d".into()),
            is_3d: Some(matches!(kind, SourceSurfaceKind::View)),
            has_camera: matches!(kind, SourceSurfaceKind::View),
            source: "rvt".into(),
            restore: None,
        }
    }

    #[test]
    fn a_source_surface_table_round_trips_through_json() {
        let mut sheet = row(20, SourceSurfaceKind::Sheet, "Mechanical");
        sheet.number = Some("M100".into());
        sheet.is_3d = None;
        sheet.has_camera = false;
        let mut viewport = row(21, SourceSurfaceKind::Viewport, "1");
        viewport.parent = Some(20);
        viewport.is_3d = None;
        viewport.has_camera = false;
        let table = SourceSurfaceTable::from_rows(vec![
            row(10, SourceSurfaceKind::View, "3D Duct"),
            sheet,
            viewport,
        ])
        .expect("table");
        let json = table.to_json();
        let decoded = SourceSurfaceTable::from_json(&json).expect("decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.resolve(20).unwrap().number.as_deref(), Some("M100"));
        assert_eq!(decoded.resolve(21).unwrap().parent, Some(20));
    }

    #[test]
    fn a_viewport_is_never_a_camera_view_and_a_sheet_needs_its_number() {
        let mut viewport = row(21, SourceSurfaceKind::Viewport, "1");
        viewport.has_camera = true;
        assert!(viewport.validate().is_err());
        let mut sheet = row(20, SourceSurfaceKind::Sheet, "Mechanical");
        sheet.is_3d = None;
        sheet.has_camera = false;
        assert!(sheet.validate().is_err());
        sheet.number = Some("M100".into());
        sheet.validate().expect("numbered sheet");
    }

    #[test]
    fn duplicate_source_ids_and_unknown_fields_are_refused() {
        let rows = vec![
            row(10, SourceSurfaceKind::View, "A"),
            row(10, SourceSurfaceKind::View, "B"),
        ];
        assert!(SourceSurfaceTable::from_rows(rows).is_err());
        let mut json = row(10, SourceSurfaceKind::View, "A").to_json();
        json["future"] = Value::from(1);
        assert!(SourceSurface::from_json(&json).is_err());
    }
}
