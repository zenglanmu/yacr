//! Document-level design options (`tables/design-options.json`, `.ymodel`
//! minor 107).
//!
//! The record is one singleton row inside the table's row array:
//!
//! ```json
//! [
//!   {
//!     "active": "Main Model",
//!     "options": ["Main Model", "Option A"],
//!     "assignments": { "42": "Option A" }
//!   }
//! ]
//! ```
//!
//! * `active` is the currently active design option name and must appear in
//!   `options`.
//! * `options` is the ordered, duplicate-free option list. Each name is
//!   `1..=64` characters, stored trimmed, with no control characters; the list
//!   holds `1..=256` entries.
//! * `assignments` maps a decimal `EntityId` (the canonical `u128` decimal
//!   spelling, no sign and no leading zeros) to an option name that must appear
//!   in `options`. Keys are unique by construction of the JSON object and are
//!   emitted in canonical sorted order; the decoded map is a `BTreeMap` keyed by
//!   entity id, so the stored form is deterministic.
//!
//! An absent table is the "no design options configured" state (`None`); the
//! writer emits the table only when a record exists, so a document without
//! design options keeps its lower minor. The codec is strict: a present table
//! must hold exactly one row object with exactly the three keys, and an empty
//! table, duplicate row, unknown/missing key, wrong type, invalid name,
//! non-canonical assignment key, assignment to an unknown option or `active`
//! outside the list is a refused document rather than a silently dropped
//! setting.
//!
//! A write replaces the whole slot as **one** revision and one
//! `tables/design-options.json` dirty mark; an identical write is refused as
//! `designoptions.no_change`. The `DESIGNOPTIONS` command treats identical
//! content as a no-op before reaching this path, so no revision is recorded for
//! it.
//!
//! # Undo
//!
//! The design-options table is not recorded in the drawing undo history by the
//! `DESIGNOPTIONS` command (the table is document settings, like the worksets,
//! phasing, color-scheme and view-template tables, and no history lane exists
//! for it in this slice). The patch/inverse helpers below replay a whole-slot
//! change for future history wiring and for database-level contract tests; they
//! are not an undo step by themselves.

use std::collections::BTreeMap;

use cad_domain::{CadError, CadResult, EntityId, Revision, TransactionId};
use serde_json::{Map, Value};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Longest accepted design option name, in characters.
pub const DESIGN_OPTIONS_NAME_MAX_CHARS: usize = 64;
/// Largest accepted number of design options in one document.
pub const DESIGN_OPTIONS_MAX_OPTIONS: usize = 256;

/// One persisted design-options record (`tables/design-options.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignOptions {
    /// Name of the active design option (always a member of `options`).
    pub active: String,
    /// Ordered, duplicate-free option names.
    pub options: Vec<String>,
    /// Entity-to-option assignments, keyed by entity id.
    pub assignments: BTreeMap<EntityId, String>,
}

impl DesignOptions {
    /// Build a validated record from already-stored spellings.
    pub fn new(
        active: impl Into<String>,
        options: Vec<String>,
        assignments: BTreeMap<EntityId, String>,
    ) -> CadResult<Self> {
        let record = DesignOptions {
            active: active.into(),
            options,
            assignments,
        };
        record.validate()?;
        Ok(record)
    }

    /// Validate the stored record.
    pub fn validate(&self) -> CadResult<()> {
        validate_stored_name(&self.active)?;
        if self.options.is_empty() {
            return Err(invalid(
                "the design option list must contain at least one option",
            ));
        }
        if self.options.len() > DESIGN_OPTIONS_MAX_OPTIONS {
            return Err(invalid(format!(
                "the design option list holds {} entries, more than the \
                 {DESIGN_OPTIONS_MAX_OPTIONS} allowed",
                self.options.len()
            )));
        }
        for option in &self.options {
            validate_stored_name(option)?;
        }
        for (index, option) in self.options.iter().enumerate() {
            if self.options[..index].contains(option) {
                return Err(invalid_code(
                    "designoptions.duplicate",
                    format!(
                        "the design option {option:?} appears more than once in the option list"
                    ),
                ));
            }
        }
        if !self.options.contains(&self.active) {
            return Err(invalid_code(
                "designoptions.active",
                format!(
                    "the active design option {:?} is not a member of the option list",
                    self.active
                ),
            ));
        }
        for (entity, option) in &self.assignments {
            validate_stored_name(option)?;
            if !self.options.contains(option) {
                return Err(invalid_code(
                    "designoptions.assignment",
                    format!(
                        "entity {} is assigned to {:?}, which is not a member of the option list",
                        entity.0, option
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Encode the one table row: exactly `active`, `options` and `assignments`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("active".into(), Value::from(self.active.clone()));
        row.insert("options".into(), Value::from(self.options.clone()));
        let mut assignments = Map::new();
        for (entity, option) in &self.assignments {
            assignments.insert(entity.0.to_string(), Value::from(option.clone()));
        }
        row.insert("assignments".into(), Value::Object(assignments));
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("design options row: expected a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "active" | "options" | "assignments"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let active = row
            .get("active")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("active: expected a string"))?;
        let rows = row
            .get("options")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("options: expected an array of strings"))?;
        let mut options = Vec::with_capacity(rows.len());
        for (index, option) in rows.iter().enumerate() {
            let option = option
                .as_str()
                .ok_or_else(|| invalid(format!("options[{index}]: expected a string")))?;
            options.push(option.to_string());
        }
        let assignment_rows = row
            .get("assignments")
            .and_then(Value::as_object)
            .ok_or_else(|| invalid("assignments: expected an object keyed by entity id"))?;
        let mut assignments = BTreeMap::new();
        for (key, value) in assignment_rows {
            let entity = parse_entity_key(key)?;
            let option = value
                .as_str()
                .ok_or_else(|| invalid(format!("assignments[{key:?}]: expected a string")))?;
            if assignments
                .insert(entity, option.to_string())
                .is_some()
            {
                return Err(invalid(format!(
                    "assignments: entity {} appears more than once",
                    entity.0
                )));
            }
        }
        let record = DesignOptions {
            active: active.to_string(),
            options,
            assignments,
        };
        record.validate()?;
        Ok(record)
    }
}

/// A reversible design-options write (whole slot before/after).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignOptionsPatch {
    /// The slot before the write.
    pub before: Option<DesignOptions>,
    /// The slot after the write.
    pub after: Option<DesignOptions>,
}

impl DesignOptionsPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> DesignOptionsPatch {
        DesignOptionsPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("designoptions.invalid: {}", detail.into()))
}

fn invalid_code(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn validate_stored_name(name: &str) -> CadResult<()> {
    if name != name.trim()
        || name.is_empty()
        || name.chars().count() > DESIGN_OPTIONS_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "designoptions.name",
            format!(
                "a design option name must be 1..={DESIGN_OPTIONS_NAME_MAX_CHARS} characters \
                 without control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

/// Parse one assignment key: the canonical decimal spelling of an `EntityId`.
fn parse_entity_key(key: &str) -> CadResult<EntityId> {
    let Ok(raw) = key.parse::<u128>() else {
        return Err(invalid_code(
            "designoptions.assignment",
            format!("assignment key {key:?} is not a decimal entity id"),
        ));
    };
    if raw.to_string() != key {
        return Err(invalid_code(
            "designoptions.assignment",
            format!(
                "assignment key {key:?} is not the canonical decimal spelling of entity id {raw}"
            ),
        ));
    }
    Ok(EntityId(raw))
}

impl DrawingDatabase {
    /// The document's design options, or `None` when no record is stored.
    pub fn design_options(&self) -> Option<DesignOptions> {
        self.design_options.clone()
    }

    /// Validate and apply a whole design-options record as one revision.
    pub fn apply_design_options(
        &mut self,
        next: DesignOptions,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_design_options_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot design-options patch (a replay path).
    pub fn apply_design_options_patches(
        &mut self,
        patches: &[DesignOptionsPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "designoptions.invalid_patch: a design options step carries exactly one \
                 whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.design_options {
            return Err(CadError::InvalidInput(
                "designoptions.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_design_options_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_design_options_slot(
        &mut self,
        next: Option<DesignOptions>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(record) = &next {
            record.validate()?;
        }
        if next == self.design_options {
            return Err(CadError::InvalidInput(
                "designoptions.no_change: the write would not change the design options".into(),
            ));
        }
        let before = self.revision;
        self.design_options = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::DesignOptions);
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
    /// Install the decoded design options (a load path).
    pub fn set_design_options(&mut self, options: Option<DesignOptions>) -> CadResult<()> {
        if let Some(record) = &options {
            record.validate()?;
        }
        self.database.design_options = options;
        Ok(())
    }
}
