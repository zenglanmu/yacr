//! Document-level project phase settings (`tables/phases.json`, `.ymodel`
//! minor 103).
//!
//! The record is one singleton row:
//!
//! ```json
//! { "active": "New Construction", "phases": ["Existing", "New Construction"] }
//! ```
//!
//! * `active` is the currently active phase name and must appear in `phases`.
//! * `phases` is the ordered, duplicate-free phase list. Each name is
//!   `1..=64` characters, stored trimmed, with no control characters; the list
//!   holds `1..=256` entries.
//!
//! An absent table is the "no phases configured" state (`None`); the writer
//! emits the table only when a record exists, so a document without phase
//! settings keeps its lower minor. The codec is strict: a present table must
//! hold exactly one row object with exactly the two keys, and an empty table,
//! duplicate row, unknown key, wrong type or invalid name is a refused document
//! rather than a silently dropped setting.
//!
//! A write replaces the whole slot as **one** revision and one
//! `tables/phases.json` dirty mark; an identical write is refused as
//! `phasing.no_change`. The `PHASING` command treats identical values as a
//! no-op before reaching this path, so no revision is recorded for it.
//!
//! # Undo
//!
//! The settings table is not recorded in the drawing undo history by the
//! `PHASING` command (the table is document settings, like the cover record
//! and the configuration table, and no history lane exists for it in this
//! slice). The patch/inverse helpers below replay a whole-slot change for
//! future history wiring and for database-level contract tests; they are not an
//! undo step by themselves.

use serde_json::{Map, Value};

use cad_domain::{CadError, CadResult, Revision, TransactionId};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Longest accepted phase name, in characters (mirrors the architecture
/// command's `validate_name`).
pub const PHASING_NAME_MAX_CHARS: usize = 64;
/// Largest accepted number of phases in one document.
pub const PHASING_MAX_PHASES: usize = 256;

/// One persisted project phase setting (`tables/phases.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct Phasing {
    /// Name of the active phase (always a member of `phases`).
    pub active: String,
    /// Ordered, duplicate-free phase names.
    pub phases: Vec<String>,
}

impl Phasing {
    /// Build a validated record, trimming the active and phase names.
    pub fn new<S>(
        active: impl Into<String>,
        phases: impl IntoIterator<Item = S>,
    ) -> CadResult<Self>
    where
        S: Into<String>,
    {
        let active = active.into().trim().to_string();
        let phases = phases
            .into_iter()
            .map(|phase| phase.into().trim().to_string())
            .collect();
        let phasing = Phasing { active, phases };
        phasing.validate()?;
        Ok(phasing)
    }

    /// Validate the stored record.
    pub fn validate(&self) -> CadResult<()> {
        validate_stored_name(&self.active)?;
        if self.phases.is_empty() {
            return Err(invalid("the phase list must contain at least one phase"));
        }
        if self.phases.len() > PHASING_MAX_PHASES {
            return Err(invalid(format!(
                "the phase list holds {} entries, more than the {PHASING_MAX_PHASES} allowed",
                self.phases.len()
            )));
        }
        for phase in &self.phases {
            validate_stored_name(phase)?;
        }
        for (index, phase) in self.phases.iter().enumerate() {
            if self.phases[..index].contains(phase) {
                return Err(invalid(format!(
                    "the phase {phase:?} appears more than once in the phase list"
                )));
            }
        }
        if !self.phases.contains(&self.active) {
            return Err(invalid(format!(
                "the active phase {:?} is not a member of the phase list",
                self.active
            )));
        }
        Ok(())
    }

    /// Encode the one table row: exactly `active` and `phases`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("active".into(), Value::from(self.active.clone()));
        row.insert("phases".into(), Value::from(self.phases.clone()));
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("phases row: expected a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "active" | "phases"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let active = row
            .get("active")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("active: expected a string"))?;
        let rows = row
            .get("phases")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("phases: expected an array of strings"))?;
        let mut phases = Vec::with_capacity(rows.len());
        for (index, phase) in rows.iter().enumerate() {
            let phase = phase
                .as_str()
                .ok_or_else(|| invalid(format!("phases[{index}]: expected a string")))?;
            phases.push(phase.to_string());
        }
        let phasing = Phasing {
            active: active.to_string(),
            phases,
        };
        phasing.validate()?;
        Ok(phasing)
    }
}

/// A reversible project-phases write (whole slot before/after).
#[derive(Debug, Clone, PartialEq)]
pub struct PhasingPatch {
    /// The slot before the write.
    pub before: Option<Phasing>,
    /// The slot after the write.
    pub after: Option<Phasing>,
}

impl PhasingPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> PhasingPatch {
        PhasingPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("phasing.invalid: {}", detail.into()))
}

fn validate_stored_name(name: &str) -> CadResult<()> {
    if name != name.trim()
        || name.is_empty()
        || name.chars().count() > PHASING_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(CadError::InvalidInput(format!(
            "phasing.name: a phase name must be 1..={PHASING_NAME_MAX_CHARS} characters \
             without control characters or surrounding whitespace"
        )));
    }
    Ok(())
}

impl DrawingDatabase {
    /// The document's project phase setting, or `None` when no record is
    /// stored.
    pub fn phasing(&self) -> Option<Phasing> {
        self.phasing.clone()
    }

    /// Validate and apply a whole project-phases record as one revision.
    pub fn apply_phasing(
        &mut self,
        next: Phasing,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_phasing_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot project-phases patch (a replay path).
    pub fn apply_phasing_patches(
        &mut self,
        patches: &[PhasingPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "phasing.invalid_patch: a phasing step carries exactly one whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.phasing {
            return Err(CadError::InvalidInput(
                "phasing.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_phasing_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_phasing_slot(
        &mut self,
        next: Option<Phasing>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(phasing) = &next {
            phasing.validate()?;
        }
        if next == self.phasing {
            return Err(CadError::InvalidInput(
                "phasing.no_change: the write would not change the project phases".into(),
            ));
        }
        let before = self.revision;
        self.phasing = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Phasing);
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
    /// Install the decoded project phases (a load path).
    pub fn set_phasing(&mut self, phasing: Option<Phasing>) -> CadResult<()> {
        if let Some(phasing) = &phasing {
            phasing.validate()?;
        }
        self.database.phasing = phasing;
        Ok(())
    }
}
