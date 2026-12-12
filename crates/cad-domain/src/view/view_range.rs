//! The BIM plan view's view range (`top`/`cut`/`bottom`/`depth`) and crop.
//!
//! This is a **view setting**, persisted with a named view/scene row (never as
//! drawing geometry). The renderer derives the plan from it: geometry above the
//! cut plane is hidden, geometry below the view depth is hidden, and the optional
//! crop is a rectangular view boundary.
//!
//! The four elevations are world coordinates in the document's drawing units.
//! The ordering is `depth <= bottom <= cut <= top`; a row outside that order is a
//! malformed view range, never clamped. The cut plane is the only plane whose
//! intersection is drawn; `top` and `bottom` describe the primary range and
//! `depth` the lower projection limit.
use serde_json::{Map, Value};

use crate::{CadError, CadResult};

/// The stable refusal marker for a malformed view range.
pub const VIEW_RANGE_INVALID: &str = "view.range_invalid";

/// A rectangular crop in world XY, inclusive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewCrop {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl ViewCrop {
    /// Validate finite bounds with a positive extent on both axes.
    pub fn validate(&self) -> CadResult<()> {
        let finite = [self.min_x, self.min_y, self.max_x, self.max_y]
            .iter()
            .all(|value| value.is_finite());
        if !finite || self.max_x <= self.min_x || self.max_y <= self.min_y {
            return Err(CadError::InvalidInput(format!(
                "{VIEW_RANGE_INVALID}: the crop must be finite with max > min on both axes"
            )));
        }
        Ok(())
    }

    pub(crate) fn to_json(self) -> Value {
        let mut row = Map::new();
        row.insert("min_x".into(), Value::from(self.min_x));
        row.insert("min_y".into(), Value::from(self.min_y));
        row.insert("max_x".into(), Value::from(self.max_x));
        row.insert("max_y".into(), Value::from(self.max_y));
        Value::Object(row)
    }

    pub(crate) fn from_json(value: &Value) -> Result<Self, String> {
        let Value::Object(map) = value else {
            return Err("crop: expected a JSON object".into());
        };
        let mut map = map.clone();
        let crop = ViewCrop {
            min_x: take_number(&mut map, "min_x")?,
            min_y: take_number(&mut map, "min_y")?,
            max_x: take_number(&mut map, "max_x")?,
            max_y: take_number(&mut map, "max_y")?,
        };
        if let Some(key) = map.keys().min() {
            return Err(format!("crop: unknown field {key:?}"));
        }
        crop.validate().map_err(|error| error.to_string())?;
        Ok(crop)
    }
}

/// The plan view's four range elevations plus an optional crop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewRange {
    pub top: f64,
    pub cut: f64,
    pub bottom: f64,
    pub depth: f64,
    pub crop: Option<ViewCrop>,
}

impl ViewRange {
    /// Our default range for one level: cut at `level + 1.2 m`, top 1.2 m above
    /// the cut, bottom at the level, view depth 1.2 m below the level.
    ///
    /// `metres_in_units` converts 1.2 m into the document's drawing units; this
    /// is **our declared default**, not a claim about a Revit template.
    pub fn default_for_level(level: f64, metres_in_units: f64) -> Self {
        let offset = metres_in_units.max(f64::MIN_POSITIVE);
        ViewRange {
            top: level + offset * 2.0,
            cut: level + offset,
            bottom: level,
            depth: level - offset,
            crop: None,
        }
    }

    /// Validate finite values and the documented ordering.
    pub fn validate(&self) -> CadResult<()> {
        let values = [self.top, self.cut, self.bottom, self.depth];
        if !values.iter().all(|value| value.is_finite()) {
            return Err(CadError::InvalidInput(format!(
                "{VIEW_RANGE_INVALID}: every elevation must be finite"
            )));
        }
        if !(self.depth <= self.bottom && self.bottom <= self.cut && self.cut <= self.top) {
            return Err(CadError::InvalidInput(format!(
                "{VIEW_RANGE_INVALID}: the range must satisfy depth <= bottom <= cut <= top"
            )));
        }
        if let Some(crop) = self.crop {
            crop.validate()?;
        }
        Ok(())
    }

    /// Encode one row. `crop` is omitted when unset so a range-only row stays
    /// byte-identical to the pre-crop writer.
    pub(crate) fn to_json(self) -> Value {
        let mut row = Map::new();
        row.insert("top".into(), Value::from(self.top));
        row.insert("cut".into(), Value::from(self.cut));
        row.insert("bottom".into(), Value::from(self.bottom));
        row.insert("depth".into(), Value::from(self.depth));
        if let Some(crop) = self.crop {
            row.insert("crop".into(), crop.to_json());
        }
        Value::Object(row)
    }

    /// Decode one row strictly.
    pub(crate) fn from_json(value: &Value) -> Result<Self, String> {
        let Value::Object(map) = value else {
            return Err("view_range: expected a JSON object".into());
        };
        let mut map = map.clone();
        let range = ViewRange {
            top: take_number(&mut map, "top")?,
            cut: take_number(&mut map, "cut")?,
            bottom: take_number(&mut map, "bottom")?,
            depth: take_number(&mut map, "depth")?,
            crop: map
                .remove("crop")
                .map(|crop| ViewCrop::from_json(&crop))
                .transpose()?,
        };
        if let Some(key) = map.keys().min() {
            return Err(format!("view_range: unknown field {key:?}"));
        }
        range.validate().map_err(|error| error.to_string())?;
        Ok(range)
    }
}

fn take_number(map: &mut Map<String, Value>, key: &str) -> Result<f64, String> {
    let value = map
        .remove(key)
        .ok_or_else(|| format!("view_range: missing field {key:?}"))?;
    value
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| format!("view_range: field {key:?} must be a finite number"))
}
