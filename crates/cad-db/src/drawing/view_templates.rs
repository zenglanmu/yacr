//! Document-level view templates (`tables/view-templates.json`, `.ymodel`
//! minor 106; a row carrying an optional `detail_level` token requires minor
//! 112 and a row carrying an optional `filters` array requires minor 113).
//!
//! The table holds one row array of named view-state templates, sorted by
//! `name`:
//!
//! ```json
//! [
//!   {
//!     "name": "Plan 1:100",
//!     "visual_style": "SHADED",
//!     "shadows_enabled": true,
//!     "shadows_cast": false,
//!     "scale": "1:100",
//!     "view_range": {
//!       "top": 2400.0,
//!       "cut": 1200.0,
//!       "bottom": 0.0,
//!       "depth": -1200.0,
//!       "crop": null
//!     },
//!     "detail_level": "medium",
//!     "filters": ["Filter A", "Filter B"]
//!   }
//! ]
//! ```
//!
//! * `name` is the template key: `1..=64` characters, stored trimmed, without
//!   control characters, strictly sorted in code-point order (so duplicate
//!   names are refused). The table holds `1..=256` rows; an absent table is the
//!   "no templates" state (`None`).
//! * `visual_style` is the canonical `VisualStyleToken` spelling (`SHADED`,
//!   `WIREFRAME` or `XRAY`); no other token is stored.
//! * `shadows_enabled` / `shadows_cast` are the captured document display
//!   record's shadow switches.
//! * `scale` is the captured active annotation scale name, or `null` when the
//!   document stored no active annotation scale. A stored name is trimmed,
//!   non-empty and free of control characters (the same rule the scale table's
//!   name check applies). Whether the name resolves in the drawing's scale table
//!   is a command-level check, not a codec rule.
//! * `view_range` is the captured plan view range (`top`/`cut`/`bottom`/`depth`
//!   plus an optional `crop` object `{min_x, min_y, max_x, max_y}`), or `null`
//!   when the active viewport had no range. The range is validated with
//!   [`cad_domain::ViewRange::validate`] (finite elevations in the documented
//!   `depth <= bottom <= cut <= top` order, crop with a positive extent).
//! * `detail_level` is an optional captured view detail token, one of the
//!   lower-case spellings `coarse`, `medium` or `fine`. Old rows omit the key
//!   and decode as `None`; a row that stores the key must hold one of those
//!   three strings. Only rows carrying the key require `.ymodel` minor 112 (a
//!   table of rows without it keeps minor 106); the read gate is owned by
//!   `cad-store-zip` through `DocumentSnapshot::has_view_template_detail_level`.
//! * `filters` is an optional captured list of active view-filter names (the
//!   session's active view-filter list at `VIEWTEMPLATE SAVE`). Old rows omit
//!   the key and decode as `None`; a row that stores the key must hold a JSON
//!   array of `0..=64` names, each `1..=64` characters, trimmed, free of
//!   control characters, strictly sorted by name with no duplicates. Only rows
//!   carrying the key require `.ymodel` minor 113 (a table of rows without it
//!   keeps its lower minor); the read gate is owned by `cad-store-zip` through
//!   `DocumentSnapshot::has_view_template_filters`.
//!
//! The codec is strict: a present table must hold at least one row, every row
//! object must carry exactly the six keys (`name`, `visual_style`,
//! `shadows_enabled`, `shadows_cast`, `scale`, `view_range`) plus the optional
//! `detail_level` and `filters` keys, `scale` is a string or `null`,
//! `view_range` is an object or `null`, unknown/missing keys and malformed
//! values are refused rather than defaulted, and the rows must be strictly
//! sorted by name.
//!
//! A write replaces the whole slot as **one** revision and one
//! `tables/view-templates.json` dirty mark; an identical write is refused as
//! `viewtemplates.no_change`. The `VIEWTEMPLATE SAVE`/`DELETE` commands treat
//! identical content as a no-op before reaching this path, so no revision is
//! recorded for them.
//!
//! # Undo
//!
//! The view-template table is document settings held in the same `cad-db`
//! side-table family as the phasing, color-scheme and worksets tables, and this
//! slice adds no undo-history lane for it (`cad-history` owns the per-table
//! patch lanes). The commands change one revision and record no undo step;
//! `UNDO` leaves the view-template table as written. The database exposes
//! [`ViewTemplatesPatch`] / [`DrawingDatabase::apply_view_templates_patches`]
//! for the future history wiring. Save/reopen and new/close still carry the
//! table through the ordinary snapshot path.

use cad_domain::{CadError, CadResult, Revision, TransactionId, ViewCrop, ViewRange};
use serde_json::{Map, Value};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Longest accepted view-template name, in characters.
pub const VIEW_TEMPLATES_NAME_MAX_CHARS: usize = 64;
/// Largest accepted number of view templates in one document.
pub const VIEW_TEMPLATES_MAX_TEMPLATES: usize = 256;
/// Largest accepted number of view-filter names captured by one template.
pub const VIEW_TEMPLATE_FILTERS_MAX: usize = 64;
/// Longest accepted view-filter name captured by one template, in characters.
pub const VIEW_TEMPLATE_FILTER_NAME_MAX_CHARS: usize = 64;

/// The canonical visual-style tokens a template stores.
pub const VIEW_TEMPLATE_VISUAL_STYLES: [&str; 3] = ["SHADED", "WIREFRAME", "XRAY"];
/// The canonical lower-case view-detail tokens a template may store.
pub const VIEW_TEMPLATE_DETAIL_LEVELS: [&str; 3] = ["coarse", "medium", "fine"];

/// One persisted view template (`tables/view-templates.json` row).
#[derive(Debug, Clone, PartialEq)]
pub struct ViewTemplate {
    /// Template name (trimmed, unique in the table).
    pub name: String,
    /// Canonical visual-style token (`SHADED`, `WIREFRAME` or `XRAY`).
    pub visual_style: String,
    /// Captured document display shadows switch.
    pub shadows_enabled: bool,
    /// Captured document cast-shadows switch.
    pub shadows_cast: bool,
    /// Captured active annotation scale name, or `None`.
    pub scale: Option<String>,
    /// Captured plan view range, or `None`.
    pub view_range: Option<ViewRange>,
    /// Captured session detail level (`coarse`, `medium` or `fine`), or `None`
    /// for an old row that never recorded one.
    pub detail_level: Option<String>,
    /// Captured active view-filter names (strictly sorted, unique), or `None`
    /// for an old row that never recorded the list.
    pub filters: Option<Vec<String>>,
}

impl ViewTemplate {
    /// Build and validate one template from already-trimmed spellings.
    pub fn new(
        name: impl Into<String>,
        visual_style: impl Into<String>,
        shadows_enabled: bool,
        shadows_cast: bool,
        scale: Option<String>,
        view_range: Option<ViewRange>,
    ) -> CadResult<Self> {
        ViewTemplate::new_with_detail_level(
            name,
            visual_style,
            shadows_enabled,
            shadows_cast,
            scale,
            view_range,
            None,
        )
    }

    /// Build and validate one template carrying an optional captured detail
    /// level token (`coarse`, `medium` or `fine`).
    pub fn new_with_detail_level(
        name: impl Into<String>,
        visual_style: impl Into<String>,
        shadows_enabled: bool,
        shadows_cast: bool,
        scale: Option<String>,
        view_range: Option<ViewRange>,
        detail_level: Option<String>,
    ) -> CadResult<Self> {
        let template = ViewTemplate {
            name: name.into(),
            visual_style: visual_style.into(),
            shadows_enabled,
            shadows_cast,
            scale,
            view_range,
            detail_level,
            filters: None,
        };
        template.validate()?;
        Ok(template)
    }

    /// Set or clear the captured detail level token and revalidate.
    pub fn with_detail_level(mut self, detail_level: Option<String>) -> CadResult<Self> {
        self.detail_level = detail_level;
        self.validate()?;
        Ok(self)
    }

    /// Set or clear the captured active view-filter names and revalidate.
    pub fn with_filters(mut self, filters: Option<Vec<String>>) -> CadResult<Self> {
        self.filters = filters;
        self.validate()?;
        Ok(self)
    }

    /// Validate the stored template.
    pub fn validate(&self) -> CadResult<()> {
        validate_stored_name(&self.name)?;
        if !VIEW_TEMPLATE_VISUAL_STYLES.contains(&self.visual_style.as_str()) {
            return Err(invalid_code(
                "viewtemplates.visual_style",
                format!(
                    "the visual style {:?} is not one of SHADED, WIREFRAME or XRAY",
                    self.visual_style
                ),
            ));
        }
        if let Some(scale) = &self.scale {
            if scale != scale.trim() || scale.is_empty() || scale.chars().any(char::is_control) {
                return Err(invalid_code(
                    "viewtemplates.scale",
                    "a stored template scale must be a non-empty trimmed name without control \
                     characters",
                ));
            }
        }
        if let Some(range) = &self.view_range {
            range
                .validate()
                .map_err(|error| invalid_code("viewtemplates.view_range", error.to_string()))?;
        }
        if let Some(detail_level) = &self.detail_level {
            if !VIEW_TEMPLATE_DETAIL_LEVELS.contains(&detail_level.as_str()) {
                return Err(invalid(format!(
                    "detail_level: {:?} is not one of coarse, medium or fine",
                    detail_level
                )));
            }
        }
        if let Some(filters) = &self.filters {
            validate_stored_filters(filters)?;
        }
        Ok(())
    }

    /// Encode one row: exactly `name`, `visual_style`, `shadows_enabled`,
    /// `shadows_cast`, `scale` and `view_range`, plus `detail_level` when the
    /// template recorded one and `filters` when the template recorded a filter
    /// list (old rows omit both keys; a recorded empty list still writes `[]`).
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("name".into(), Value::from(self.name.clone()));
        row.insert(
            "visual_style".into(),
            Value::from(self.visual_style.clone()),
        );
        row.insert("shadows_enabled".into(), Value::Bool(self.shadows_enabled));
        row.insert("shadows_cast".into(), Value::Bool(self.shadows_cast));
        row.insert(
            "scale".into(),
            self.scale
                .as_ref()
                .map(|scale| Value::from(scale.clone()))
                .unwrap_or(Value::Null),
        );
        row.insert(
            "view_range".into(),
            self.view_range
                .as_ref()
                .map(view_range_to_json)
                .unwrap_or(Value::Null),
        );
        if let Some(detail_level) = &self.detail_level {
            row.insert("detail_level".into(), Value::from(detail_level.clone()));
        }
        if let Some(filters) = &self.filters {
            row.insert(
                "filters".into(),
                Value::Array(filters.iter().cloned().map(Value::from).collect()),
            );
        }
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("a view template row must be a JSON object"));
        };
        if let Some(key) = row.keys().find(|key| {
            !matches!(
                key.as_str(),
                "name"
                    | "visual_style"
                    | "shadows_enabled"
                    | "shadows_cast"
                    | "scale"
                    | "view_range"
                    | "detail_level"
                    | "filters"
            )
        }) {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("name: expected a string"))?;
        let visual_style = row
            .get("visual_style")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("visual_style: expected a string"))?;
        let shadows_enabled = row
            .get("shadows_enabled")
            .and_then(Value::as_bool)
            .ok_or_else(|| invalid("shadows_enabled: expected a boolean"))?;
        let shadows_cast = row
            .get("shadows_cast")
            .and_then(Value::as_bool)
            .ok_or_else(|| invalid("shadows_cast: expected a boolean"))?;
        let scale = match row.get("scale") {
            None => return Err(invalid("scale: missing field")),
            Some(Value::Null) => None,
            Some(Value::String(scale)) => Some(scale.clone()),
            Some(_) => return Err(invalid("scale: expected a string or null")),
        };
        let view_range = match row.get("view_range") {
            None => return Err(invalid("view_range: missing field")),
            Some(Value::Null) => None,
            Some(value) => Some(view_range_from_json(value)?),
        };
        let detail_level = match row.get("detail_level") {
            None => None,
            Some(Value::String(detail_level)) => Some(detail_level.clone()),
            Some(_) => {
                return Err(invalid(
                    "detail_level: expected a string (coarse, medium or fine)",
                ));
            }
        };
        let filters = match row.get("filters") {
            None => None,
            Some(Value::Array(items)) => {
                let mut filters = Vec::with_capacity(items.len());
                for item in items {
                    let name = item
                        .as_str()
                        .ok_or_else(|| invalid("filters: expected an array of strings"))?;
                    filters.push(name.to_string());
                }
                Some(filters)
            }
            Some(_) => return Err(invalid("filters: expected an array of strings")),
        };
        let template = ViewTemplate {
            name: name.to_string(),
            visual_style: visual_style.to_string(),
            shadows_enabled,
            shadows_cast,
            scale,
            view_range,
            detail_level,
            filters,
        };
        template.validate()?;
        Ok(template)
    }
}

/// The persisted view-template table (row array in `tables/view-templates.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct ViewTemplates {
    /// Templates strictly sorted by name.
    pub templates: Vec<ViewTemplate>,
}

impl ViewTemplates {
    /// Build a validated table, sorting the templates by name.
    pub fn new(mut templates: Vec<ViewTemplate>) -> CadResult<Self> {
        templates.sort_by(|a, b| a.name.cmp(&b.name));
        let table = ViewTemplates { templates };
        table.validate()?;
        Ok(table)
    }

    /// Validate the stored table (non-empty, bounded, valid rows, strictly
    /// sorted by name).
    pub fn validate(&self) -> CadResult<()> {
        if self.templates.is_empty() {
            return Err(invalid(
                "the view template table must contain at least one template",
            ));
        }
        if self.templates.len() > VIEW_TEMPLATES_MAX_TEMPLATES {
            return Err(invalid(format!(
                "the view template table holds {} entries, more than the \
                 {VIEW_TEMPLATES_MAX_TEMPLATES} allowed",
                self.templates.len()
            )));
        }
        for template in &self.templates {
            template.validate()?;
        }
        for pair in self.templates.windows(2) {
            if pair[0].name.cmp(&pair[1].name).is_ge() {
                return Err(invalid_code(
                    "viewtemplates.order",
                    format!(
                        "the templates are not strictly sorted by name: {:?} precedes {:?}",
                        pair[0].name, pair[1].name
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Find one template by its exact stored name.
    pub fn get(&self, name: &str) -> Option<&ViewTemplate> {
        self.templates.iter().find(|template| template.name == name)
    }

    /// The stored template names in table order (sorted by name).
    pub fn names(&self) -> Vec<String> {
        self.templates
            .iter()
            .map(|template| template.name.clone())
            .collect()
    }

    /// Whether any stored template carries a captured detail level (the
    /// minor-112 evidence).
    pub fn has_detail_level(&self) -> bool {
        self.templates
            .iter()
            .any(|template| template.detail_level.is_some())
    }

    /// Whether any stored template carries a captured view-filter list (the
    /// minor-113 evidence).
    pub fn has_filters(&self) -> bool {
        self.templates
            .iter()
            .any(|template| template.filters.is_some())
    }

    /// Encode the row array.
    pub fn to_json(&self) -> Vec<Value> {
        self.templates.iter().map(ViewTemplate::to_json).collect()
    }

    /// Decode the row array strictly; rows must already be strictly sorted by
    /// name and an empty array is refused.
    pub fn from_json(rows: &[Value]) -> CadResult<Self> {
        if rows.is_empty() {
            return Err(invalid(
                "the view template table must contain at least one template",
            ));
        }
        let mut templates = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let template = ViewTemplate::from_json(row)
                .map_err(|error| invalid(format!("rows[{index}]: {error}")))?;
            templates.push(template);
        }
        let table = ViewTemplates { templates };
        table.validate()?;
        Ok(table)
    }
}

/// A reversible view-template write (whole slot before/after).
#[derive(Debug, Clone, PartialEq)]
pub struct ViewTemplatesPatch {
    /// The slot before the write.
    pub before: Option<ViewTemplates>,
    /// The slot after the write.
    pub after: Option<ViewTemplates>,
}

impl ViewTemplatesPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> ViewTemplatesPatch {
        ViewTemplatesPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("viewtemplates.invalid: {}", detail.into()))
}

fn invalid_code(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn validate_stored_name(name: &str) -> CadResult<()> {
    if name != name.trim()
        || name.is_empty()
        || name.chars().count() > VIEW_TEMPLATES_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "viewtemplates.name",
            format!(
                "a view template name must be 1..={VIEW_TEMPLATES_NAME_MAX_CHARS} characters \
                 without control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

fn validate_stored_filters(filters: &[String]) -> CadResult<()> {
    if filters.len() > VIEW_TEMPLATE_FILTERS_MAX {
        return Err(invalid_code(
            "viewtemplates.filters",
            format!(
                "a view template stores {} filter names, more than the \
                 {VIEW_TEMPLATE_FILTERS_MAX} allowed",
                filters.len()
            ),
        ));
    }
    for name in filters {
        if name != name.trim()
            || name.is_empty()
            || name.chars().count() > VIEW_TEMPLATE_FILTER_NAME_MAX_CHARS
            || name.chars().any(char::is_control)
        {
            return Err(invalid_code(
                "viewtemplates.filters",
                format!(
                    "a captured view-filter name must be 1..={VIEW_TEMPLATE_FILTER_NAME_MAX_CHARS} \
                     characters without control characters or surrounding whitespace"
                ),
            ));
        }
    }
    for pair in filters.windows(2) {
        if pair[0].cmp(&pair[1]).is_ge() {
            return Err(invalid_code(
                "viewtemplates.filters",
                format!(
                    "the captured view-filter names are not strictly sorted: {:?} precedes {:?}",
                    pair[0], pair[1]
                ),
            ));
        }
    }
    Ok(())
}

fn view_range_to_json(range: &ViewRange) -> Value {
    let mut row = Map::new();
    row.insert("top".into(), Value::from(range.top));
    row.insert("cut".into(), Value::from(range.cut));
    row.insert("bottom".into(), Value::from(range.bottom));
    row.insert("depth".into(), Value::from(range.depth));
    let crop = match range.crop {
        Some(crop) => {
            let mut map = Map::new();
            map.insert("min_x".into(), Value::from(crop.min_x));
            map.insert("min_y".into(), Value::from(crop.min_y));
            map.insert("max_x".into(), Value::from(crop.max_x));
            map.insert("max_y".into(), Value::from(crop.max_y));
            Value::Object(map)
        }
        None => Value::Null,
    };
    row.insert("crop".into(), crop);
    Value::Object(row)
}

fn view_range_from_json(value: &Value) -> CadResult<ViewRange> {
    let Value::Object(map) = value else {
        return Err(invalid("view_range: expected a JSON object"));
    };
    let mut map = map.clone();
    let top = take_number(&mut map, "view_range.top", "top")?;
    let cut = take_number(&mut map, "view_range.cut", "cut")?;
    let bottom = take_number(&mut map, "view_range.bottom", "bottom")?;
    let depth = take_number(&mut map, "view_range.depth", "depth")?;
    let crop = match map.remove("crop") {
        None => return Err(invalid("view_range: missing field \"crop\"")),
        Some(Value::Null) => None,
        Some(value) => Some(crop_from_json(&value)?),
    };
    if let Some(key) = map.keys().min() {
        return Err(invalid(format!("view_range: unknown field {key:?}")));
    }
    let range = ViewRange {
        top,
        cut,
        bottom,
        depth,
        crop,
    };
    range
        .validate()
        .map_err(|error| invalid_code("viewtemplates.view_range", error.to_string()))?;
    Ok(range)
}

fn crop_from_json(value: &Value) -> CadResult<ViewCrop> {
    let Value::Object(map) = value else {
        return Err(invalid("view_range.crop: expected a JSON object"));
    };
    let mut map = map.clone();
    let min_x = take_number(&mut map, "view_range.crop.min_x", "min_x")?;
    let min_y = take_number(&mut map, "view_range.crop.min_y", "min_y")?;
    let max_x = take_number(&mut map, "view_range.crop.max_x", "max_x")?;
    let max_y = take_number(&mut map, "view_range.crop.max_y", "max_y")?;
    if let Some(key) = map.keys().min() {
        return Err(invalid(format!("view_range.crop: unknown field {key:?}")));
    }
    let crop = ViewCrop {
        min_x,
        min_y,
        max_x,
        max_y,
    };
    crop.validate()
        .map_err(|error| invalid_code("viewtemplates.view_range", error.to_string()))?;
    Ok(crop)
}

fn take_number(map: &mut Map<String, Value>, label: &str, key: &str) -> CadResult<f64> {
    let value = map
        .remove(key)
        .ok_or_else(|| invalid(format!("{label}: missing field")))?;
    value
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| invalid(format!("{label}: expected a finite number")))
}

impl DrawingDatabase {
    /// The document's view templates, or `None` when no table is stored.
    pub fn view_templates(&self) -> Option<ViewTemplates> {
        self.view_templates.clone()
    }

    /// Validate and apply a whole view-template table as one revision.
    pub fn apply_view_templates(
        &mut self,
        next: ViewTemplates,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_view_templates_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot view-template patch (a replay path).
    pub fn apply_view_templates_patches(
        &mut self,
        patches: &[ViewTemplatesPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "viewtemplates.invalid_patch: a view template step carries exactly one \
                 whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.view_templates {
            return Err(CadError::InvalidInput(
                "viewtemplates.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_view_templates_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_view_templates_slot(
        &mut self,
        next: Option<ViewTemplates>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(table) = &next {
            table.validate()?;
        }
        if next == self.view_templates {
            return Err(CadError::InvalidInput(
                "viewtemplates.no_change: the write would not change the view templates".into(),
            ));
        }
        let before = self.revision;
        self.view_templates = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::ViewTemplates);
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: Vec::new(),
            scope,
        })
    }
}

impl crate::DrawingDatabaseBuilder {
    /// Install the decoded view-template table (a load path).
    pub fn set_view_templates(&mut self, templates: Option<ViewTemplates>) -> CadResult<()> {
        if let Some(table) = &templates {
            table.validate()?;
        }
        self.database.view_templates = templates;
        Ok(())
    }
}
