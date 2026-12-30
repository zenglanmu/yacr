//! Document-level keynote library (`tables/keynote-library.json`, `.ymodel`
//! minor 111).
//!
//! The table holds one row array of annotation key/text pairs, sorted by
//! `key`:
//!
//! ```json
//! [
//!   { "key": "A1", "text": "Wall" },
//!   { "key": "A2", "text": "Load Bearing Wall" }
//! ]
//! ```
//!
//! * `key` is the single-token lookup key: after trimming it is `1..=64`
//!   characters, without control characters (`U+0000..=U+001F` and
//!   `U+007F..=U+009F`) and without any internal whitespace. Keys are unique
//!   and stored strictly sorted in code-point order.
//! * `text` is the label text shown for that key: after trimming it is
//!   `1..=128` characters, without control characters. Internal spaces are
//!   allowed; a newline (a control character) is refused, so one row is one
//!   line of text.
//! * The table holds `1..=256` rows. An absent table is the "no keynote
//!   library" state (`None`); deleting the last entry clears the slot rather
//!   than storing an empty array.
//!
//! The codec is strict: a present table must hold at least one row, every row
//! object must carry exactly `key` and `text` (both non-empty trimmed strings),
//! unknown or missing fields and malformed values are refused rather than
//! defaulted, and the rows must be strictly sorted by key (duplicates are
//! refused). The writer emits the table only when a table exists.
//!
//! A write replaces the whole slot as **one** revision and one
//! `TableKind::KeynoteLibrary` dirty mark; an identical write is refused as
//! `keynotelibrary.no_change`. The `KEYNOTEKEY ADD`/`DELETE` commands treat
//! identical content as a no-op before reaching this path, so no revision is
//! recorded for them.
//!
//! # Undo
//!
//! The keynote-library table is document settings held in the same `cad-db`
//! side-table family as the view-filter and global-parameter tables, and this
//! slice adds no undo-history lane for it (`cad-history` owns the per-table
//! patch lanes). The `KEYNOTEKEY ADD`/`DELETE` commands change one revision and
//! record no undo step; `UNDO` leaves the keynote library as written. The
//! database exposes [`KeynoteLibraryPatch`] /
//! [`DrawingDatabase::apply_keynote_library_patches`] for the future history
//! wiring. Save/reopen and new/close still carry the table through the ordinary
//! snapshot path.

use cad_domain::{CadError, CadResult, Revision, TransactionId};
use serde_json::{Map, Value};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Longest accepted keynote-library key, in characters (after trimming).
pub const KEYNOTE_LIBRARY_KEY_MAX_CHARS: usize = 64;
/// Longest accepted keynote-library text, in characters (after trimming).
pub const KEYNOTE_LIBRARY_TEXT_MAX_CHARS: usize = 128;
/// Largest accepted number of keynote-library rows in one document.
pub const KEYNOTE_LIBRARY_MAX_ENTRIES: usize = 256;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// One persisted keynote-library row (`tables/keynote-library.json` row).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeynoteLibraryEntry {
    /// Single-token lookup key (trimmed, unique in the table).
    pub key: String,
    /// Text shown for the key (trimmed, may contain spaces).
    pub text: String,
}

impl KeynoteLibraryEntry {
    /// Build and validate one entry from already-trimmed spellings.
    pub fn new(key: impl Into<String>, text: impl Into<String>) -> CadResult<Self> {
        let entry = KeynoteLibraryEntry {
            key: key.into(),
            text: text.into(),
        };
        entry.validate()?;
        Ok(entry)
    }

    /// Validate the stored entry: a single-token key and one line of text, both
    /// trimmed and within their character bounds.
    pub fn validate(&self) -> CadResult<()> {
        validate_stored_key(&self.key)?;
        validate_stored_text(&self.text)?;
        Ok(())
    }

    /// Encode one row: `key` and `text`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("key".into(), Value::from(self.key.clone()));
        row.insert("text".into(), Value::from(self.text.clone()));
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("a keynote library row must be a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "key" | "text"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let key = row
            .get("key")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("key: expected a string"))?;
        let text = row
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("text: expected a string"))?;
        let entry = KeynoteLibraryEntry {
            key: key.to_string(),
            text: text.to_string(),
        };
        entry.validate()?;
        Ok(entry)
    }
}

/// The persisted keynote-library table (row array in
/// `tables/keynote-library.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeynoteLibrary {
    /// Entries strictly sorted by key.
    pub entries: Vec<KeynoteLibraryEntry>,
}

impl KeynoteLibrary {
    /// Build a validated table, sorting the entries by key.
    pub fn new(mut entries: Vec<KeynoteLibraryEntry>) -> CadResult<Self> {
        entries.sort_by(|a, b| a.key.cmp(&b.key));
        let table = KeynoteLibrary { entries };
        table.validate()?;
        Ok(table)
    }

    /// Validate the stored table (non-empty, bounded, valid rows, strictly
    /// sorted by key).
    pub fn validate(&self) -> CadResult<()> {
        if self.entries.is_empty() {
            return Err(invalid(
                "the keynote library table must contain at least one entry",
            ));
        }
        if self.entries.len() > KEYNOTE_LIBRARY_MAX_ENTRIES {
            return Err(invalid(format!(
                "the keynote library table holds {} entries, more than the \
                 {KEYNOTE_LIBRARY_MAX_ENTRIES} allowed",
                self.entries.len()
            )));
        }
        for entry in &self.entries {
            entry.validate()?;
        }
        for pair in self.entries.windows(2) {
            if pair[0].key.cmp(&pair[1].key).is_ge() {
                return Err(invalid_code(
                    "keynotelibrary.order",
                    format!(
                        "the keynote library entries are not strictly sorted by key: {:?} \
                         precedes {:?}",
                        pair[0].key, pair[1].key
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Find one entry by its exact stored key.
    pub fn get(&self, key: &str) -> Option<&KeynoteLibraryEntry> {
        self.entries.iter().find(|entry| entry.key == key)
    }

    /// The stored keys in table order (sorted by key).
    pub fn names(&self) -> Vec<String> {
        self.entries.iter().map(|entry| entry.key.clone()).collect()
    }

    /// The read-only listing rows (`key = text`) in table order (sorted by
    /// key).
    pub fn listed_rows(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|entry| format!("{} = {}", entry.key, entry.text))
            .collect()
    }

    /// Encode the row array.
    pub fn to_json(&self) -> Vec<Value> {
        self.entries
            .iter()
            .map(KeynoteLibraryEntry::to_json)
            .collect()
    }

    /// Decode the row array strictly; rows must already be strictly sorted by
    /// key and an empty array is refused.
    pub fn from_json(rows: &[Value]) -> CadResult<Self> {
        if rows.is_empty() {
            return Err(invalid(
                "the keynote library table must contain at least one entry",
            ));
        }
        if rows.len() > KEYNOTE_LIBRARY_MAX_ENTRIES {
            return Err(invalid(format!(
                "the keynote library table holds {} entries, more than the \
                 {KEYNOTE_LIBRARY_MAX_ENTRIES} allowed",
                rows.len()
            )));
        }
        let mut entries = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let entry = KeynoteLibraryEntry::from_json(row)
                .map_err(|error| invalid(format!("rows[{index}]: {error}")))?;
            entries.push(entry);
        }
        let table = KeynoteLibrary { entries };
        table.validate()?;
        Ok(table)
    }
}

/// A reversible keynote-library write (whole slot before/after).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeynoteLibraryPatch {
    /// The slot before the write.
    pub before: Option<KeynoteLibrary>,
    /// The slot after the write.
    pub after: Option<KeynoteLibrary>,
}

impl KeynoteLibraryPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> KeynoteLibraryPatch {
        KeynoteLibraryPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("keynotelibrary.invalid: {}", detail.into()))
}

fn invalid_code(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn validate_stored_key(key: &str) -> CadResult<()> {
    if key != key.trim()
        || key.is_empty()
        || key.chars().count() > KEYNOTE_LIBRARY_KEY_MAX_CHARS
        || has_control_character(key)
        || key.chars().any(char::is_whitespace)
    {
        return Err(invalid_code(
            "keynotelibrary.key",
            format!(
                "a keynote library key must be one token of \
                 1..={KEYNOTE_LIBRARY_KEY_MAX_CHARS} characters without control characters or \
                 surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

fn validate_stored_text(text: &str) -> CadResult<()> {
    if text != text.trim()
        || text.is_empty()
        || text.chars().count() > KEYNOTE_LIBRARY_TEXT_MAX_CHARS
        || has_control_character(text)
    {
        return Err(invalid_code(
            "keynotelibrary.text",
            format!(
                "a keynote library text must be one line of \
                 1..={KEYNOTE_LIBRARY_TEXT_MAX_CHARS} characters without control characters or \
                 surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

impl DrawingDatabase {
    /// The document's keynote library, or `None` when no table is stored.
    pub fn keynote_library(&self) -> Option<KeynoteLibrary> {
        self.keynote_library.clone()
    }

    /// Validate and apply a whole keynote-library table as one revision.
    pub fn apply_keynote_library(
        &mut self,
        next: KeynoteLibrary,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_keynote_library_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot keynote-library patch (a replay path).
    pub fn apply_keynote_library_patches(
        &mut self,
        patches: &[KeynoteLibraryPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "keynotelibrary.invalid_patch: a keynote library step carries exactly one \
                 whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.keynote_library {
            return Err(CadError::InvalidInput(
                "keynotelibrary.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_keynote_library_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_keynote_library_slot(
        &mut self,
        next: Option<KeynoteLibrary>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(table) = &next {
            table.validate()?;
        }
        if next == self.keynote_library {
            return Err(CadError::InvalidInput(
                "keynotelibrary.no_change: the write would not change the keynote library".into(),
            ));
        }
        let before = self.revision;
        self.keynote_library = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::KeynoteLibrary);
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
    /// Install the decoded keynote-library table (a load path).
    pub fn set_keynote_library(&mut self, library: Option<KeynoteLibrary>) -> CadResult<()> {
        if let Some(table) = &library {
            table.validate()?;
        }
        self.database.keynote_library = library;
        Ok(())
    }
}
