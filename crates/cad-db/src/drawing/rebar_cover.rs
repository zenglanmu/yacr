//! Document-level rebar cover settings (`tables/rebar-cover.json`, `.ymodel`
//! minor 102).
//!
//! The record is one singleton row:
//!
//! ```json
//! { "distance": 30.0, "name": "Concrete" }
//! ```
//!
//! * `distance` is the default concrete cover thickness in drawing units: a
//!   finite number in `(0, 1_000_000]`.
//! * `name` is the display name of the cover setting: 1..=64 characters, no
//!   control characters, and stored trimmed.
//!
//! An absent table is the "no cover configured" state (`None`); the writer
//! emits the table only when a record exists, so a document without cover
//! settings keeps its lower minor. The codec is strict: a present table must
//! hold exactly one row object with exactly the two keys, and a malformed row
//! is a refused document rather than a silently dropped setting.
//!
//! A write replaces the whole slot as **one** revision and one
//! `tables/rebar-cover.json` dirty mark; an identical write is refused as
//! `cover.no_change`. The `COVER` command treats identical values as a no-op
//! before reaching this path, so no revision is recorded for it.
//!
//! # Undo
//!
//! The settings table is not recorded in the drawing undo history by the
//! `COVER` command (the table is document settings, like the configuration
//! table, and no history lane exists for it in this slice). The patch/inverse
//! helpers below replay a whole-slot change for future history wiring and for
//! the database-level contract tests; they are not an undo step by themselves.

use serde_json::{Map, Value};

use cad_domain::{CadError, CadResult, Revision, TransactionId};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Largest accepted cover thickness (drawing units).
pub const REBAR_COVER_MAX_DISTANCE: f64 = 1_000_000.0;
/// Longest accepted cover name, in characters (mirrors the architecture
/// command's `validate_name`).
pub const REBAR_COVER_NAME_MAX_CHARS: usize = 64;
/// The name the command stores when `COVER <distance>` omits one.
pub const REBAR_COVER_DEFAULT_NAME: &str = "Default";

/// One persisted rebar cover setting (`tables/rebar-cover.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct RebarCover {
    /// Default concrete cover thickness in drawing units.
    pub distance: f64,
    /// Display name of the setting.
    pub name: String,
}

impl RebarCover {
    /// Build a validated record, trimming the name.
    pub fn new(distance: f64, name: impl Into<String>) -> CadResult<Self> {
        let name = name.into().trim().to_string();
        let cover = RebarCover { distance, name };
        cover.validate()?;
        Ok(cover)
    }

    /// Validate the stored record.
    pub fn validate(&self) -> CadResult<()> {
        if !self.distance.is_finite()
            || self.distance <= 0.0
            || self.distance > REBAR_COVER_MAX_DISTANCE
        {
            return Err(CadError::InvalidInput(format!(
                "cover.distance: the cover thickness must be finite and in (0, \
                 {REBAR_COVER_MAX_DISTANCE}], got {}",
                self.distance
            )));
        }
        if self.name != self.name.trim()
            || self.name.is_empty()
            || self.name.chars().count() > REBAR_COVER_NAME_MAX_CHARS
            || self.name.chars().any(char::is_control)
        {
            return Err(CadError::InvalidInput(format!(
                "cover.name: the cover name must be 1..={REBAR_COVER_NAME_MAX_CHARS} characters \
                 without control characters or surrounding whitespace"
            )));
        }
        Ok(())
    }

    /// Encode the one table row: exactly `distance` and `name`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("distance".into(), Value::from(self.distance));
        row.insert("name".into(), Value::from(self.name.clone()));
        Value::Object(row)
    }

    /// Decode one row strictly; unknown or missing fields are malformed.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("rebar-cover row: expected a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "distance" | "name"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let distance = row
            .get("distance")
            .and_then(Value::as_f64)
            .ok_or_else(|| invalid("distance: expected a finite number"))?;
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("name: expected a string"))?;
        if name.trim() != name {
            return Err(CadError::InvalidInput(
                "cover.name: the cover name must not carry surrounding whitespace".into(),
            ));
        }
        RebarCover::new(distance, name)
    }
}

/// A reversible rebar-cover write (whole slot before/after).
#[derive(Debug, Clone, PartialEq)]
pub struct RebarCoverPatch {
    /// The slot before the write.
    pub before: Option<RebarCover>,
    /// The slot after the write.
    pub after: Option<RebarCover>,
}

impl RebarCoverPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> RebarCoverPatch {
        RebarCoverPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("cover.invalid: {}", detail.into()))
}

impl DrawingDatabase {
    /// The document's rebar cover setting, or `None` when no row is stored.
    pub fn rebar_cover(&self) -> Option<RebarCover> {
        self.rebar_cover.clone()
    }

    /// Validate and apply a whole rebar-cover record as one revision.
    pub fn apply_rebar_cover(
        &mut self,
        next: RebarCover,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_rebar_cover_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot rebar-cover patch (a replay path).
    pub fn apply_rebar_cover_patches(
        &mut self,
        patches: &[RebarCoverPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "cover.invalid_patch: a cover step carries exactly one whole-slot patch".into(),
            ));
        };
        if patch.before != self.rebar_cover {
            return Err(CadError::InvalidInput(
                "cover.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_rebar_cover_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_rebar_cover_slot(
        &mut self,
        next: Option<RebarCover>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(cover) = &next {
            cover.validate()?;
        }
        if next == self.rebar_cover {
            return Err(CadError::InvalidInput(
                "cover.no_change: the write would not change the rebar cover settings".into(),
            ));
        }
        let before = self.revision;
        self.rebar_cover = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::RebarCover);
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
    /// Install the decoded cover setting (a load path).
    pub fn set_rebar_cover(&mut self, cover: Option<RebarCover>) -> CadResult<()> {
        if let Some(cover) = &cover {
            cover.validate()?;
        }
        self.database.rebar_cover = cover;
        Ok(())
    }
}
