//! Document-level project information (`tables/project-info.json`, `.ymodel`
//! minor 114).
//!
//! The table is one JSON object (one row in the table file) holding seven
//! optional string fields:
//!
//! ```json
//! {
//!   "name": "Tower",
//!   "number": "A-100",
//!   "client": "Acme",
//!   "address": "1 Main St",
//!   "status": "Construction",
//!   "issue_date": "2026-12-30",
//!   "author": "Jane Doe"
//! }
//! ```
//!
//! * Every field is optional; an absent key (or omitted field) means unset
//!   (`None`). An all-`None` record is the "no project information" state and
//!   is stored as no table (`None`), never as an empty object.
//! * A present field is `1..=256` characters after trimming, carries no
//!   control characters (`U+0000..=U+001F` or `U+007F..=U+009F`), and is stored
//!   trimmed. Internal spaces are allowed. An empty string is never stored.
//! * The codec is strict: a present table must hold exactly one object row,
//!   unknown keys and non-string values are refused rather than defaulted, and
//!   the object's keys are emitted in a fixed (dictionary) order.
//!
//! A write replaces the whole slot as **one** revision and one
//! `TableKind::ProjectInfo` dirty mark; an identical write is refused as
//! `projectinfo.no_change`. The `PROJECTINFO SET`/`CLEAR` commands treat
//! identical content as a no-op before reaching this path, so no revision is
//! recorded for them.
//!
//! # Undo
//!
//! The project-information table is document settings held in the same `cad-db`
//! side-table family as the keynote-library and view-filter tables, and this
//! slice adds no undo-history lane for it (`cad-history` owns the per-table
//! patch lanes). The `PROJECTINFO SET`/`CLEAR` commands change one revision and
//! record no undo step; `UNDO` leaves the project information as written. The
//! database exposes [`ProjectInfoPatch`] /
//! [`DrawingDatabase::apply_project_info_patches`] for the future history
//! wiring. Save/reopen and
//! new/close still carry the table through the ordinary snapshot path.

use cad_domain::{CadError, CadResult, Revision, TransactionId};
use serde_json::{Map, Value};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Longest accepted project-information field value, in characters (after
/// trimming).
pub const PROJECT_INFO_VALUE_MAX_CHARS: usize = 256;

/// One of the seven project-information fields.
///
/// The token is matched ASCII case-insensitively by [`ProjectInfoField::
/// parse`], while the stored JSON key is always the canonical lowercase
/// snake_case spelling from [`ProjectInfoField::key`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProjectInfoField {
    /// Project name (`name`).
    Name,
    /// Project number (`number`).
    Number,
    /// Client name (`client`).
    Client,
    /// Project address (`address`).
    Address,
    /// Project status (`status`).
    Status,
    /// Issue date (`issue_date`).
    IssueDate,
    /// Author (`author`).
    Author,
}

impl ProjectInfoField {
    /// Every field, in reading/storage order.
    pub const ALL: [ProjectInfoField; 7] = [
        ProjectInfoField::Name,
        ProjectInfoField::Number,
        ProjectInfoField::Client,
        ProjectInfoField::Address,
        ProjectInfoField::Status,
        ProjectInfoField::IssueDate,
        ProjectInfoField::Author,
    ];

    /// The canonical JSON key / command token of the field.
    pub const fn key(self) -> &'static str {
        match self {
            ProjectInfoField::Name => "name",
            ProjectInfoField::Number => "number",
            ProjectInfoField::Client => "client",
            ProjectInfoField::Address => "address",
            ProjectInfoField::Status => "status",
            ProjectInfoField::IssueDate => "issue_date",
            ProjectInfoField::Author => "author",
        }
    }

    /// Parse one field token ASCII case-insensitively.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "name" => Some(ProjectInfoField::Name),
            "number" => Some(ProjectInfoField::Number),
            "client" => Some(ProjectInfoField::Client),
            "address" => Some(ProjectInfoField::Address),
            "status" => Some(ProjectInfoField::Status),
            "issue_date" => Some(ProjectInfoField::IssueDate),
            "author" => Some(ProjectInfoField::Author),
            _ => None,
        }
    }
}

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// One persisted project-information record (`tables/project-info.json`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectInfo {
    /// Project name.
    pub name: Option<String>,
    /// Project number.
    pub number: Option<String>,
    /// Client name.
    pub client: Option<String>,
    /// Project address.
    pub address: Option<String>,
    /// Project status.
    pub status: Option<String>,
    /// Issue date (`issue_date` on the wire/table).
    pub issue_date: Option<String>,
    /// Author.
    pub author: Option<String>,
}

impl ProjectInfo {
    /// An empty record (every field unset). Stored as no table.
    pub fn new() -> Self {
        ProjectInfo::default()
    }

    /// Whether every field is unset.
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.number.is_none()
            && self.client.is_none()
            && self.address.is_none()
            && self.status.is_none()
            && self.issue_date.is_none()
            && self.author.is_none()
    }

    /// The stored value of one field, if set.
    pub fn field(&self, field: ProjectInfoField) -> Option<&str> {
        match field {
            ProjectInfoField::Name => self.name.as_deref(),
            ProjectInfoField::Number => self.number.as_deref(),
            ProjectInfoField::Client => self.client.as_deref(),
            ProjectInfoField::Address => self.address.as_deref(),
            ProjectInfoField::Status => self.status.as_deref(),
            ProjectInfoField::IssueDate => self.issue_date.as_deref(),
            ProjectInfoField::Author => self.author.as_deref(),
        }
    }

    /// Set one field, trimming the supplied value first.
    pub fn set_field(
        &mut self,
        field: ProjectInfoField,
        value: impl Into<String>,
    ) -> CadResult<()> {
        let value = value.into();
        let trimmed = value.trim();
        validate_stored_value(field, trimmed)?;
        match field {
            ProjectInfoField::Name => self.name = Some(trimmed.to_string()),
            ProjectInfoField::Number => self.number = Some(trimmed.to_string()),
            ProjectInfoField::Client => self.client = Some(trimmed.to_string()),
            ProjectInfoField::Address => self.address = Some(trimmed.to_string()),
            ProjectInfoField::Status => self.status = Some(trimmed.to_string()),
            ProjectInfoField::IssueDate => self.issue_date = Some(trimmed.to_string()),
            ProjectInfoField::Author => self.author = Some(trimmed.to_string()),
        }
        Ok(())
    }

    /// Clear one field, returning the removed value.
    pub fn clear_field(&mut self, field: ProjectInfoField) -> Option<String> {
        match field {
            ProjectInfoField::Name => self.name.take(),
            ProjectInfoField::Number => self.number.take(),
            ProjectInfoField::Client => self.client.take(),
            ProjectInfoField::Address => self.address.take(),
            ProjectInfoField::Status => self.status.take(),
            ProjectInfoField::IssueDate => self.issue_date.take(),
            ProjectInfoField::Author => self.author.take(),
        }
    }

    /// Validate every set field: trimmed, `1..=256` characters and free of
    /// control characters. An all-unset record is valid (it is normalized to
    /// no table by the snapshot/write paths).
    pub fn validate(&self) -> CadResult<()> {
        for field in ProjectInfoField::ALL {
            if let Some(value) = self.field(field) {
                validate_stored_value(field, value)?;
            }
        }
        Ok(())
    }

    /// The read-only listing rows (`field = value`) in fixed field order.
    pub fn listed_rows(&self) -> Vec<String> {
        ProjectInfoField::ALL
            .iter()
            .filter_map(|field| {
                self.field(*field)
                    .map(|value| format!("{} = {}", field.key(), value))
            })
            .collect()
    }

    /// The number of set fields.
    pub fn field_count(&self) -> usize {
        ProjectInfoField::ALL
            .iter()
            .filter(|field| self.field(**field).is_some())
            .count()
    }

    /// Encode the one table row: each set field under its canonical key in
    /// fixed order.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        for field in ProjectInfoField::ALL {
            if let Some(value) = self.field(field) {
                row.insert(field.key().into(), Value::from(value.to_string()));
            }
        }
        Value::Object(row)
    }

    /// Decode one row strictly; unknown keys, non-string values and untrimmed
    /// or malformed values are refused rather than defaulted. An empty object
    /// (`{}`) decodes to an all-unset record, which snapshot callers normalize
    /// to `None`.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("a project information row must be a JSON object"));
        };
        if let Some(key) = row.keys().find(|key| {
            !ProjectInfoField::ALL
                .iter()
                .any(|field| field.key() == key.as_str())
        }) {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let mut info = ProjectInfo::default();
        for field in ProjectInfoField::ALL {
            let Some(value) = row.get(field.key()) else {
                continue;
            };
            let Some(text) = value.as_str() else {
                return Err(invalid_field(
                    field,
                    format!("expected a string, got {value}"),
                ));
            };
            validate_stored_value(field, text)?;
            match field {
                ProjectInfoField::Name => info.name = Some(text.to_string()),
                ProjectInfoField::Number => info.number = Some(text.to_string()),
                ProjectInfoField::Client => info.client = Some(text.to_string()),
                ProjectInfoField::Address => info.address = Some(text.to_string()),
                ProjectInfoField::Status => info.status = Some(text.to_string()),
                ProjectInfoField::IssueDate => info.issue_date = Some(text.to_string()),
                ProjectInfoField::Author => info.author = Some(text.to_string()),
            }
        }
        Ok(info)
    }
}

/// A reversible project-information write (whole slot before/after).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInfoPatch {
    /// The slot before the write.
    pub before: Option<ProjectInfo>,
    /// The slot after the write.
    pub after: Option<ProjectInfo>,
}

impl ProjectInfoPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> ProjectInfoPatch {
        ProjectInfoPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("projectinfo.invalid: {}", detail.into()))
}

fn invalid_field(field: ProjectInfoField, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("projectinfo.{}: {}", field.key(), detail.into()))
}

fn validate_stored_value(field: ProjectInfoField, value: &str) -> CadResult<()> {
    if value != value.trim()
        || value.is_empty()
        || value.chars().count() > PROJECT_INFO_VALUE_MAX_CHARS
        || has_control_character(value)
    {
        return Err(invalid_field(
            field,
            format!(
                "a project information field must be 1..={PROJECT_INFO_VALUE_MAX_CHARS} \
                 characters without control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

impl DrawingDatabase {
    /// The document's project information, or `None` when no table is stored.
    pub fn project_info(&self) -> Option<ProjectInfo> {
        self.project_info.clone()
    }

    /// Validate and apply a whole project-information record as one revision.
    ///
    /// An all-unset record normalizes to "no table" (`None`).
    pub fn apply_project_info(
        &mut self,
        next: ProjectInfo,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_project_info_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot project-information patch (a replay path).
    pub fn apply_project_info_patches(
        &mut self,
        patches: &[ProjectInfoPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "projectinfo.invalid_patch: a project information step carries exactly one \
                 whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.project_info {
            return Err(CadError::InvalidInput(
                "projectinfo.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_project_info_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_project_info_slot(
        &mut self,
        mut next: Option<ProjectInfo>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(info) = &next {
            info.validate()?;
            if info.is_empty() {
                next = None;
            }
        }
        if next == self.project_info {
            return Err(CadError::InvalidInput(
                "projectinfo.no_change: the write would not change the project information".into(),
            ));
        }
        let before = self.revision;
        self.project_info = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::ProjectInfo);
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
    /// Install the decoded project-information record (a load path). An
    /// all-unset record is stored as `None`.
    pub fn set_project_info(&mut self, info: Option<ProjectInfo>) -> CadResult<()> {
        let info = info.filter(|info| !info.is_empty());
        if let Some(info) = &info {
            info.validate()?;
        }
        self.database.project_info = info;
        Ok(())
    }
}
