//! Document-level project worksets (`tables/worksets.json`, `.ymodel` minor
//! 105).
//!
//! The record is one singleton row:
//!
//! ```json
//! {
//!   "active": "Main Model",
//!   "worksets": ["Main Model", "Architecture"],
//!   "assignments": { "42": "Architecture" },
//!   "synced_revision": 7
//! }
//! ```
//!
//! * `active` is the currently active workset name and must appear in
//!   `worksets`.
//! * `worksets` is the ordered, duplicate-free workset list. Each name is
//!   `1..=64` characters, stored trimmed, with no control characters; the list
//!   holds `1..=256` entries.
//! * `assignments` maps a decimal `EntityId` (the canonical `u128` decimal
//!   spelling, no sign and no leading zeros) to a workset name that must appear
//!   in `worksets`. Keys are unique by construction of the JSON object and are
//!   emitted in canonical sorted order; the decoded map is a `BTreeMap` keyed by
//!   entity id, so the stored form is deterministic.
//! * `synced_revision` is the document revision captured by the last `SYNC`
//!   (`0` when the document has never been synchronised). It is an arbitrary
//!   `u64`; the stable revision a `SYNC` produces is `synced_revision + 1`
//!   because the table write itself is one revision.
//!
//! An absent table is the "no worksets configured" state (`None`); the writer
//! emits the table only when a record exists, so a document without worksets
//! keeps its lower minor. The codec is strict: a present table must hold exactly
//! one row object with exactly the four keys, and an empty table, duplicate
//! row, unknown/missing key, wrong type, invalid name, non-canonical assignment
//! key, assignment to an unknown workset or `active` outside the list is a
//! refused document rather than a silently dropped setting.
//!
//! A write replaces the whole slot as **one** revision and one
//! `tables/worksets.json` dirty mark; an identical write is refused as
//! `worksets.no_change`. The `WORKSETS`/`SYNC` commands treat identical content
//! as a no-op before reaching this path, so no revision is recorded for them.
//!
//! # Undo
//!
//! The worksets table is not recorded in the drawing undo history by the
//! `WORKSETS`/`SYNC` commands (the table is document settings, like the cover,
//! phasing and color-scheme tables, and no history lane exists for it in this
//! slice). The patch/inverse helpers below replay a whole-slot change for
//! future history wiring and for database-level contract tests; they are not an
//! undo step by themselves.
//!
//! # Reload latest
//!
//! `RELOADLATEST` rolls the drawing back to the revision recorded by the last
//! `SYNC` (`synced_revision + 1`) by undoing the recorded drawing steps. Undo is
//! itself a database write that normally advances the revision by one, so the
//! reload path ends by calling [`DrawingDatabase::rewind_revision_for_reload`]
//! to put the drawing revision back on that stable target; later redo/undo
//! writes advance the revision normally again. The worksets table (including
//! `synced_revision`) is not touched by the reload.

use std::collections::BTreeMap;

use cad_domain::{CadError, CadResult, EntityId, Revision, TransactionId};
use serde_json::{Map, Value};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Longest accepted workset name, in characters (mirrors the architecture
/// command's `validate_name`).
pub const WORKSETS_NAME_MAX_CHARS: usize = 64;
/// Largest accepted number of worksets in one document.
pub const WORKSETS_MAX_WORKSETS: usize = 256;

/// One persisted project workset record (`tables/worksets.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worksets {
    /// Name of the active workset (always a member of `worksets`).
    pub active: String,
    /// Ordered, duplicate-free workset names.
    pub worksets: Vec<String>,
    /// Entity-to-workset assignments, keyed by entity id.
    pub assignments: BTreeMap<EntityId, String>,
    /// Document revision captured by the last `SYNC` (`0` = never synced).
    pub synced_revision: u64,
}

impl Worksets {
    /// Build a validated record from already-stored spellings.
    pub fn new(
        active: impl Into<String>,
        worksets: Vec<String>,
        assignments: BTreeMap<EntityId, String>,
        synced_revision: u64,
    ) -> CadResult<Self> {
        let worksets = Worksets {
            active: active.into(),
            worksets,
            assignments,
            synced_revision,
        };
        worksets.validate()?;
        Ok(worksets)
    }

    /// Validate the stored record.
    pub fn validate(&self) -> CadResult<()> {
        validate_stored_name(&self.active)?;
        if self.worksets.is_empty() {
            return Err(invalid(
                "the workset list must contain at least one workset",
            ));
        }
        if self.worksets.len() > WORKSETS_MAX_WORKSETS {
            return Err(invalid(format!(
                "the workset list holds {} entries, more than the {WORKSETS_MAX_WORKSETS} allowed",
                self.worksets.len()
            )));
        }
        for workset in &self.worksets {
            validate_stored_name(workset)?;
        }
        for (index, workset) in self.worksets.iter().enumerate() {
            if self.worksets[..index].contains(workset) {
                return Err(invalid_code(
                    "worksets.duplicate",
                    format!("the workset {workset:?} appears more than once in the workset list"),
                ));
            }
        }
        if !self.worksets.contains(&self.active) {
            return Err(invalid_code(
                "worksets.active",
                format!(
                    "the active workset {:?} is not a member of the workset list",
                    self.active
                ),
            ));
        }
        for (entity, workset) in &self.assignments {
            validate_stored_name(workset)?;
            if !self.worksets.contains(workset) {
                return Err(invalid_code(
                    "worksets.assignment",
                    format!(
                        "entity {} is assigned to {:?}, which is not a member of the workset list",
                        entity.0, workset
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Encode the one table row: exactly `active`, `worksets`, `assignments`
    /// and `synced_revision`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("active".into(), Value::from(self.active.clone()));
        row.insert("worksets".into(), Value::from(self.worksets.clone()));
        let mut assignments = Map::new();
        for (entity, workset) in &self.assignments {
            assignments.insert(entity.0.to_string(), Value::from(workset.clone()));
        }
        row.insert("assignments".into(), Value::Object(assignments));
        row.insert("synced_revision".into(), Value::from(self.synced_revision));
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("worksets row: expected a JSON object"));
        };
        if let Some(key) = row.keys().find(|key| {
            !matches!(
                key.as_str(),
                "active" | "worksets" | "assignments" | "synced_revision"
            )
        }) {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let active = row
            .get("active")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("active: expected a string"))?;
        let rows = row
            .get("worksets")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("worksets: expected an array of strings"))?;
        let mut worksets = Vec::with_capacity(rows.len());
        for (index, workset) in rows.iter().enumerate() {
            let workset = workset
                .as_str()
                .ok_or_else(|| invalid(format!("worksets[{index}]: expected a string")))?;
            worksets.push(workset.to_string());
        }
        let assignment_rows = row
            .get("assignments")
            .and_then(Value::as_object)
            .ok_or_else(|| invalid("assignments: expected an object keyed by entity id"))?;
        let mut assignments = BTreeMap::new();
        for (key, value) in assignment_rows {
            let entity = parse_entity_key(key)?;
            let workset = value
                .as_str()
                .ok_or_else(|| invalid(format!("assignments[{key:?}]: expected a string")))?;
            if assignments.insert(entity, workset.to_string()).is_some() {
                return Err(invalid(format!(
                    "assignments: entity {} appears more than once",
                    entity.0
                )));
            }
        }
        let synced_revision = row
            .get("synced_revision")
            .and_then(Value::as_u64)
            .ok_or_else(|| invalid("synced_revision: expected an unsigned 64-bit integer"))?;
        let worksets = Worksets {
            active: active.to_string(),
            worksets,
            assignments,
            synced_revision,
        };
        worksets.validate()?;
        Ok(worksets)
    }
}

/// A reversible worksets write (whole slot before/after).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorksetsPatch {
    /// The slot before the write.
    pub before: Option<Worksets>,
    /// The slot after the write.
    pub after: Option<Worksets>,
}

impl WorksetsPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> WorksetsPatch {
        WorksetsPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("worksets.invalid: {}", detail.into()))
}

fn invalid_code(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn validate_stored_name(name: &str) -> CadResult<()> {
    if name != name.trim()
        || name.is_empty()
        || name.chars().count() > WORKSETS_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "worksets.name",
            format!(
                "a workset name must be 1..={WORKSETS_NAME_MAX_CHARS} characters without control \
                 characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

/// Parse one assignment key: the canonical decimal spelling of an `EntityId`.
fn parse_entity_key(key: &str) -> CadResult<EntityId> {
    let Ok(raw) = key.parse::<u128>() else {
        return Err(invalid_code(
            "worksets.assignment",
            format!("assignment key {key:?} is not a decimal entity id"),
        ));
    };
    if raw.to_string() != key {
        return Err(invalid_code(
            "worksets.assignment",
            format!(
                "assignment key {key:?} is not the canonical decimal spelling of entity id {raw}"
            ),
        ));
    }
    Ok(EntityId(raw))
}

impl DrawingDatabase {
    /// The document's project worksets, or `None` when no record is stored.
    pub fn worksets(&self) -> Option<Worksets> {
        self.worksets.clone()
    }

    /// Validate and apply a whole worksets record as one revision.
    pub fn apply_worksets(
        &mut self,
        next: Worksets,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_worksets_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot worksets patch (a replay path).
    pub fn apply_worksets_patches(
        &mut self,
        patches: &[WorksetsPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "worksets.invalid_patch: a worksets step carries exactly one whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.worksets {
            return Err(CadError::InvalidInput(
                "worksets.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_worksets_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_worksets_slot(
        &mut self,
        next: Option<Worksets>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(worksets) = &next {
            worksets.validate()?;
        }
        if next == self.worksets {
            return Err(CadError::InvalidInput(
                "worksets.no_change: the write would not change the worksets".into(),
            ));
        }
        let before = self.revision;
        self.worksets = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Worksets);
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

    /// Rewind the drawing revision to `target` after `RELOADLATEST` undid the
    /// drawing steps recorded since the last `SYNC`.
    ///
    /// Undo replays are ordinary database writes and normally advance the
    /// revision by one; a reload instead restores the stable revision the
    /// `SYNC` table write produced (`synced_revision + 1`), so the document's
    /// revision, bounds cache and dirty check see the synchronised state. Only a
    /// target that is not newer than the current revision is accepted; a newer
    /// target is refused with `worksets.reload_revision` and changes nothing.
    pub fn rewind_revision_for_reload(&mut self, target: Revision) -> CadResult<()> {
        if target.0 > self.revision.0 {
            return Err(CadError::InvalidInput(format!(
                "worksets.reload_revision: target revision {} is newer than the current \
                 revision {}",
                target.0, self.revision.0
            )));
        }
        self.revision = target;
        self.invalidate_bounds_cache();
        Ok(())
    }
}

impl crate::DrawingDatabaseBuilder {
    /// Install the decoded worksets (a load path).
    pub fn set_worksets(&mut self, worksets: Option<Worksets>) -> CadResult<()> {
        if let Some(worksets) = &worksets {
            worksets.validate()?;
        }
        self.database.worksets = worksets;
        Ok(())
    }
}
