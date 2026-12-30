//! Document-level view filters (`tables/view-filters.json`, `.ymodel` minor
//! 108 for category-only rows, minor 110 when any row carries a parameter
//! condition).
//!
//! The table holds one row array of named view filters, sorted by `name`:
//!
//! ```json
//! [
//!   {
//!     "name": "Walls only",
//!     "category": "IfcWall"
//!   },
//!   {
//!     "name": "Everything",
//!     "category": "*"
//!   },
//!   {
//!     "name": "Fire walls",
//!     "category": "IfcWall",
//!     "parameter": "FireRating",
//!     "value": "2h"
//!   }
//! ]
//! ```
//!
//! * `name` is the filter key: `1..=64` characters, stored trimmed, without
//!   control characters, strictly sorted in code-point order (so duplicate
//!   names are refused). The table holds `1..=256` rows; an absent table is the
//!   "no view filters" state (`None`).
//! * `category` is the BIM category the filter selects: `1..=64` characters,
//!   stored trimmed, without control characters, or the single wildcard `*`
//!   that matches every BIM element. Category matching is ASCII
//!   case-insensitive (`eq_ignore_ascii_case`); `*` matches every BIM element
//!   regardless of its category (including elements that store no category).
//! * `parameter` and `value` are an optional condition pair: either both keys
//!   are present as strings or both are absent (category-only rows keep the
//!   pre-110 shape). `parameter` is `1..=64` characters, `value` is `1..=128`
//!   characters, both stored trimmed without control characters. When present,
//!   the filter additionally requires the element to have at least one pset
//!   property whose key (`property.name`) equals `parameter` exactly
//!   (case-sensitive) and whose value text equals `value` after trimming the
//!   value text. Value text is `Text` as stored, `Integer` via `Display`, `Real`
//!   via the shortest `Display` form (not including any unit token), `Bool` as
//!   `true`/`false`; `Null` never matches. An element with no psets, or no
//!   property with that key, does not match. A parameter condition combined
//!   with the wildcard category `*` therefore matches every BIM element that
//!   carries the property/value, regardless of category.
//!
//! The codec is strict: a present table must hold at least one row, every row
//! object must carry exactly `name` and `category` (both strings) plus either
//! neither or both of `parameter` and `value` (strings), unknown/missing keys,
//! half-pairs and malformed values are refused rather than defaulted, and the
//! rows must be strictly sorted by name.
//!
//! A write replaces the whole slot as **one** revision and one
//! `tables/view-filters.json` dirty mark; an identical write is refused as
//! `viewfilters.no_change`. The `VIEWFILTER ADD`/`DELETE` commands treat
//! identical content as a no-op before reaching this path, so no revision is
//! recorded for them.
//!
//! # Undo
//!
//! The view-filter table is document settings held in the same `cad-db`
//! side-table family as the phasing, color-scheme, worksets and view-template
//! tables, and this slice adds no undo-history lane for it (`cad-history` owns
//! the per-table patch lanes). The `VIEWFILTER ADD`/`DELETE` commands change one
//! revision and record no undo step; `UNDO` leaves the view-filter table as
//! written. The database exposes [`ViewFiltersPatch`] /
//! [`DrawingDatabase::apply_view_filters_patches`] for the future history
//! wiring. Save/reopen and new/close still carry the table through the ordinary
//! snapshot path.

use cad_domain::{CadError, CadResult, Revision, TransactionId};
use serde_json::{Map, Value};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{BimElement, BimValue, ChangeScope, ChangeSet};

/// Longest accepted view-filter name, in characters.
pub const VIEW_FILTERS_NAME_MAX_CHARS: usize = 64;
/// Longest accepted view-filter category, in characters.
pub const VIEW_FILTERS_CATEGORY_MAX_CHARS: usize = 64;
/// Longest accepted view-filter parameter key, in characters.
pub const VIEW_FILTERS_PARAMETER_MAX_CHARS: usize = 64;
/// Longest accepted view-filter value, in characters.
pub const VIEW_FILTERS_VALUE_MAX_CHARS: usize = 128;
/// Largest accepted number of view filters in one document.
pub const VIEW_FILTERS_MAX_FILTERS: usize = 256;
/// The wildcard category that matches every BIM element.
pub const VIEW_FILTERS_WILDCARD: &str = "*";

/// One persisted view filter (`tables/view-filters.json` row).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewFilter {
    /// Filter name (trimmed, unique in the table).
    pub name: String,
    /// BIM category matched by the filter, or [`VIEW_FILTERS_WILDCARD`].
    pub category: String,
    /// Optional pset property key the element must carry (paired with `value`).
    pub parameter: Option<String>,
    /// Optional pset property value text (paired with `parameter`).
    pub value: Option<String>,
}

impl ViewFilter {
    /// Build and validate one filter from already-trimmed spellings.
    pub fn new(name: impl Into<String>, category: impl Into<String>) -> CadResult<Self> {
        let filter = ViewFilter {
            name: name.into(),
            category: category.into(),
            parameter: None,
            value: None,
        };
        filter.validate()?;
        Ok(filter)
    }

    /// Build and validate one filter with a pset parameter/value condition from
    /// already-trimmed spellings.
    pub fn with_parameter(
        name: impl Into<String>,
        category: impl Into<String>,
        parameter: impl Into<String>,
        value: impl Into<String>,
    ) -> CadResult<Self> {
        let filter = ViewFilter {
            name: name.into(),
            category: category.into(),
            parameter: Some(parameter.into()),
            value: Some(value.into()),
        };
        filter.validate()?;
        Ok(filter)
    }

    /// Validate the stored filter.
    pub fn validate(&self) -> CadResult<()> {
        validate_stored_name(&self.name)?;
        validate_stored_category(&self.category)?;
        match (&self.parameter, &self.value) {
            (None, None) => {}
            (Some(parameter), Some(value)) => {
                validate_stored_parameter(parameter)?;
                validate_stored_value(value)?;
            }
            _ => {
                return Err(invalid(
                    "parameter and value must both be present or both be absent",
                ));
            }
        }
        Ok(())
    }

    /// Whether this filter selects a BIM element with `category`.
    ///
    /// The wildcard `*` matches every BIM element, including one that stores no
    /// category; otherwise the comparison is ASCII case-insensitive.
    pub fn matches_category(&self, category: Option<&str>) -> bool {
        if self.category == VIEW_FILTERS_WILDCARD {
            return true;
        }
        category.is_some_and(|category| self.category.eq_ignore_ascii_case(category))
    }

    /// Whether this filter selects `element`: the category matches and, when
    /// the filter carries a parameter condition, at least one pset property has
    /// the exact key (`property.name == parameter`) and its value text equals
    /// `value` after trimming the value text.
    pub fn matches(&self, element: &BimElement) -> bool {
        if !self.matches_category(element.category.as_deref()) {
            return false;
        }
        match (&self.parameter, &self.value) {
            (None, None) => true,
            (Some(parameter), Some(value)) => element.psets.iter().any(|set| {
                set.properties.iter().any(|property| {
                    property.name == *parameter
                        && property_value_text(&property.value)
                            .is_some_and(|text| text.trim() == value)
                })
            }),
            _ => false,
        }
    }

    /// Encode one row: `name` and `category`, plus `parameter` and `value` when
    /// the filter carries a condition.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("name".into(), Value::from(self.name.clone()));
        row.insert("category".into(), Value::from(self.category.clone()));
        if let (Some(parameter), Some(value)) = (&self.parameter, &self.value) {
            row.insert("parameter".into(), Value::from(parameter.clone()));
            row.insert("value".into(), Value::from(value.clone()));
        }
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("a view filter row must be a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "name" | "category" | "parameter" | "value"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("name: expected a string"))?;
        let category = row
            .get("category")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("category: expected a string"))?;
        let parameter = match row.get("parameter") {
            None => None,
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or_else(|| invalid("parameter: expected a string"))?
                    .to_string(),
            ),
        };
        let value = match row.get("value") {
            None => None,
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or_else(|| invalid("value: expected a string"))?
                    .to_string(),
            ),
        };
        if parameter.is_some() != value.is_some() {
            return Err(invalid(
                "parameter and value must both be present or both be absent",
            ));
        }
        let filter = ViewFilter {
            name: name.to_string(),
            category: category.to_string(),
            parameter,
            value,
        };
        filter.validate()?;
        Ok(filter)
    }
}

/// The persisted view-filter table (row array in `tables/view-filters.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewFilters {
    /// Filters strictly sorted by name.
    pub filters: Vec<ViewFilter>,
}

impl ViewFilters {
    /// Build a validated table, sorting the filters by name.
    pub fn new(mut filters: Vec<ViewFilter>) -> CadResult<Self> {
        filters.sort_by(|a, b| a.name.cmp(&b.name));
        let table = ViewFilters { filters };
        table.validate()?;
        Ok(table)
    }

    /// Validate the stored table (non-empty, bounded, valid rows, strictly
    /// sorted by name).
    pub fn validate(&self) -> CadResult<()> {
        if self.filters.is_empty() {
            return Err(invalid(
                "the view filter table must contain at least one filter",
            ));
        }
        if self.filters.len() > VIEW_FILTERS_MAX_FILTERS {
            return Err(invalid(format!(
                "the view filter table holds {} entries, more than the \
                 {VIEW_FILTERS_MAX_FILTERS} allowed",
                self.filters.len()
            )));
        }
        for filter in &self.filters {
            filter.validate()?;
        }
        for pair in self.filters.windows(2) {
            if pair[0].name.cmp(&pair[1].name).is_ge() {
                return Err(invalid_code(
                    "viewfilters.order",
                    format!(
                        "the view filters are not strictly sorted by name: {:?} precedes {:?}",
                        pair[0].name, pair[1].name
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Find one filter by its exact stored name.
    pub fn get(&self, name: &str) -> Option<&ViewFilter> {
        self.filters.iter().find(|filter| filter.name == name)
    }

    /// The stored filter names in table order (sorted by name).
    pub fn names(&self) -> Vec<String> {
        self.filters
            .iter()
            .map(|filter| filter.name.clone())
            .collect()
    }

    /// Encode the row array.
    pub fn to_json(&self) -> Vec<Value> {
        self.filters.iter().map(ViewFilter::to_json).collect()
    }

    /// Decode the row array strictly; rows must already be strictly sorted by
    /// name and an empty array is refused.
    pub fn from_json(rows: &[Value]) -> CadResult<Self> {
        if rows.is_empty() {
            return Err(invalid(
                "the view filter table must contain at least one filter",
            ));
        }
        let mut filters = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let filter = ViewFilter::from_json(row)
                .map_err(|error| invalid(format!("rows[{index}]: {error}")))?;
            filters.push(filter);
        }
        let table = ViewFilters { filters };
        table.validate()?;
        Ok(table)
    }
}

/// A reversible view-filter write (whole slot before/after).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewFiltersPatch {
    /// The slot before the write.
    pub before: Option<ViewFilters>,
    /// The slot after the write.
    pub after: Option<ViewFilters>,
}

impl ViewFiltersPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> ViewFiltersPatch {
        ViewFiltersPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("viewfilters.invalid: {}", detail.into()))
}

fn invalid_code(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn validate_stored_name(name: &str) -> CadResult<()> {
    if name != name.trim()
        || name.is_empty()
        || name.chars().count() > VIEW_FILTERS_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "viewfilters.name",
            format!(
                "a view filter name must be 1..={VIEW_FILTERS_NAME_MAX_CHARS} characters \
                 without control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

fn validate_stored_category(category: &str) -> CadResult<()> {
    if category != category.trim()
        || category.is_empty()
        || category.chars().count() > VIEW_FILTERS_CATEGORY_MAX_CHARS
        || category.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "viewfilters.category",
            format!(
                "a view filter category must be 1..={VIEW_FILTERS_CATEGORY_MAX_CHARS} \
                 characters without control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

fn validate_stored_parameter(parameter: &str) -> CadResult<()> {
    if parameter != parameter.trim()
        || parameter.is_empty()
        || parameter.chars().count() > VIEW_FILTERS_PARAMETER_MAX_CHARS
        || parameter.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "viewfilters.parameter",
            format!(
                "a view filter parameter must be 1..={VIEW_FILTERS_PARAMETER_MAX_CHARS} \
                 characters without control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

fn validate_stored_value(value: &str) -> CadResult<()> {
    if value != value.trim()
        || value.is_empty()
        || value.chars().count() > VIEW_FILTERS_VALUE_MAX_CHARS
        || value.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "viewfilters.value",
            format!(
                "a view filter value must be 1..={VIEW_FILTERS_VALUE_MAX_CHARS} characters \
                 without control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

/// The display text of one stored property value, or `None` for an explicit
/// null (which never matches a parameter condition).
fn property_value_text(value: &BimValue) -> Option<String> {
    match value {
        BimValue::Text(text) => Some(text.clone()),
        BimValue::Integer(integer) => Some(integer.to_string()),
        BimValue::Real { value, .. } => Some(format!("{value}")),
        BimValue::Bool(boolean) => Some(boolean.to_string()),
        BimValue::Null => None,
    }
}

impl DrawingDatabase {
    /// The document's view filters, or `None` when no table is stored.
    pub fn view_filters(&self) -> Option<ViewFilters> {
        self.view_filters.clone()
    }

    /// Validate and apply a whole view-filter table as one revision.
    pub fn apply_view_filters(
        &mut self,
        next: ViewFilters,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_view_filters_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot view-filter patch (a replay path).
    pub fn apply_view_filters_patches(
        &mut self,
        patches: &[ViewFiltersPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "viewfilters.invalid_patch: a view filter step carries exactly one \
                 whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.view_filters {
            return Err(CadError::InvalidInput(
                "viewfilters.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_view_filters_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_view_filters_slot(
        &mut self,
        next: Option<ViewFilters>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(table) = &next {
            table.validate()?;
        }
        if next == self.view_filters {
            return Err(CadError::InvalidInput(
                "viewfilters.no_change: the write would not change the view filters".into(),
            ));
        }
        let before = self.revision;
        self.view_filters = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::ViewFilters);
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
    /// Install the decoded view-filter table (a load path).
    pub fn set_view_filters(&mut self, filters: Option<ViewFilters>) -> CadResult<()> {
        if let Some(table) = &filters {
            table.validate()?;
        }
        self.database.view_filters = filters;
        Ok(())
    }
}
