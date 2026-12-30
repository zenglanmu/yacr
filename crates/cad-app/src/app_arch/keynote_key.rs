//! `KEYNOTEKEY ADD|DELETE|LIST`: document-level keynote library
//! (`tables/keynote-library.json`, `.ymodel` minor 111).
//!
//! A keynote library row is one annotation `{ key, text }` pair stored in the
//! document's `tables/keynote-library.json` row array sorted by key (the
//! `cad-db` codec owns that shape and its validation). `KEYNOTE` and
//! `KEYNOTELEADER` render the library text when their key matches a stored
//! row exactly; a miss keeps the supplied key as the text.
//!
//! # Actions
//!
//! * `ADD <key> <text...>`: `key` must be one token of `1..=64` characters
//!   without control characters or internal whitespace (`keynotekey.key`);
//!   the remaining tokens joined by one space form the text, trimmed to
//!   `1..=128` characters without control characters (`keynotekey.text`).
//!   Adding a key creates or updates its row (upsert). Replacing a row with
//!   different text, or creating the first row (which creates the table), is
//!   one revision with one `TableKind::KeynoteLibrary` dirty mark and no undo
//!   step. Adding the identical text is a no-op: no revision is raised.
//!   Answers `keynotekey.added` (`added`/`updated`, or "nothing was written").
//! * `DELETE <key>`: remove the row; an empty table drops the slot (`None`),
//!   one revision, no undo step. An absent key (or absent table) refuses
//!   `keynotekey.not_found` with zero changes. Answers `keynotekey.deleted`.
//! * `LIST` (also the bare `KEYNOTEKEY`): read-only report of the stored rows
//!   as `key = text`, in table order (sorted by key). Answers
//!   `keynotekey.listed`; an absent table lists nothing. No table change and no
//!   revision.
//!
//! The action word is matched case-insensitively. A payload that is not this
//! command or whose action/key/text shape does not match the action refuses
//! `keynotekey.payload`; an unknown action refuses `keynotekey.action`.
//!
//! # Undo
//!
//! The keynote-library table is document settings in the same `cad-db`
//! side-table family as the view-filter and global-parameter tables; ADD/DELETE
//! raise one revision and record no undo step (`cad_history` owns the future
//! per-table patch lane; `KeynoteLibraryPatch` /
//! `apply_keynote_library_patches` exist for it). LIST touches nothing.

use std::sync::Arc;

use cad_db::{
    KeynoteLibrary, KeynoteLibraryEntry, KeynoteLibraryPatch, KEYNOTE_LIBRARY_KEY_MAX_CHARS,
    KEYNOTE_LIBRARY_MAX_ENTRIES, KEYNOTE_LIBRARY_TEXT_MAX_CHARS,
};

use super::*;

impl Application {
    /// Apply one `KEYNOTEKEY ...` command.
    pub(crate) fn keynote_key(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::KeynoteKey(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "keynotekey.payload",
                    "KEYNOTEKEY takes ADD <key> <text>, DELETE <key> or LIST",
                ))
            }
        };
        let action = input.action.trim().to_ascii_uppercase();
        match action.as_str() {
            "ADD" => {
                let raw_key = input.key.as_deref().ok_or_else(|| {
                    invalid(
                        "keynotekey.payload",
                        "KEYNOTEKEY ADD takes a key and a text",
                    )
                })?;
                let raw_text = input.text.as_deref().ok_or_else(|| {
                    invalid(
                        "keynotekey.payload",
                        "KEYNOTEKEY ADD takes a key and a text",
                    )
                })?;
                let key = validate_key(raw_key)?;
                let text = validate_text(raw_text)?;
                self.add_keynote_key(command, &key, &text)
            }
            "DELETE" => {
                if input.text.is_some() {
                    return Err(invalid(
                        "keynotekey.payload",
                        "KEYNOTEKEY DELETE takes only a key",
                    ));
                }
                let raw_key = input.key.as_deref().ok_or_else(|| {
                    invalid("keynotekey.payload", "KEYNOTEKEY DELETE needs a key")
                })?;
                let key = validate_key(raw_key)?;
                self.delete_keynote_key(command, &key)
            }
            "LIST" | "" => {
                if input.key.is_some() || input.text.is_some() {
                    return Err(invalid(
                        "keynotekey.payload",
                        "KEYNOTEKEY LIST takes no arguments",
                    ));
                }
                self.list_keynote_keys(command)
            }
            _ => Err(invalid(
                "keynotekey.action",
                format!(
                    "unknown KEYNOTEKEY action {:?}; expected ADD, DELETE or LIST",
                    input.action
                ),
            )),
        }
    }

    /// `KEYNOTEKEY ADD <key> <text...>`: upsert one library row.
    fn add_keynote_key(
        &mut self,
        command: &Command,
        key: &str,
        text: &str,
    ) -> CadResult<CommandOutcome> {
        let entry = KeynoteLibraryEntry::new(key, text)
            .map_err(|error| invalid("keynotekey.payload", error.to_string()))?;
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .keynote_library();
        let mut entries = current
            .as_ref()
            .map(|table| table.entries.clone())
            .unwrap_or_default();
        let existed = match entries.iter_mut().find(|existing| existing.key == entry.key) {
            Some(existing) => {
                if existing.text == entry.text {
                    return Ok(keynote_key_outcome(
                        "keynotekey.added",
                        format!(
                            "KEYNOTEKEY: `{}` is already `{}`; nothing was written",
                            entry.key, entry.text
                        ),
                    ));
                }
                *existing = entry.clone();
                true
            }
            None => {
                if entries.len() >= KEYNOTE_LIBRARY_MAX_ENTRIES {
                    return Err(invalid(
                        "keynotekey.payload",
                        format!(
                            "the keynote library already holds the maximum of \
                             {KEYNOTE_LIBRARY_MAX_ENTRIES} entries"
                        ),
                    ));
                }
                entries.push(entry.clone());
                false
            }
        };
        let next = KeynoteLibrary::new(entries)
            .map_err(|error| invalid("keynotekey.payload", error.to_string()))?;
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_keynote_library(
            next,
            transaction,
            "KEYNOTEKEY ADD",
        )?;
        let verb = if existed { "updated" } else { "added" };
        Ok(keynote_key_outcome(
            "keynotekey.added",
            format!("KEYNOTEKEY: {verb} `{}` = `{}`", entry.key, entry.text),
        ))
    }

    /// `KEYNOTEKEY DELETE <key>`: remove one stored library row.
    fn delete_keynote_key(&mut self, command: &Command, key: &str) -> CadResult<CommandOutcome> {
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .keynote_library()
            .ok_or_else(|| not_found(key))?;
        let mut entries = current.entries.clone();
        let before = entries.len();
        entries.retain(|entry| entry.key != key);
        if entries.len() == before {
            return Err(not_found(key));
        }
        let next = if entries.is_empty() {
            None
        } else {
            Some(
                KeynoteLibrary::new(entries)
                    .map_err(|error| invalid("keynotekey.payload", error.to_string()))?,
            )
        };
        let remaining = next.as_ref().map(|table| table.entries.len()).unwrap_or(0);
        let patch = KeynoteLibraryPatch {
            before: Some(current),
            after: next,
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_keynote_library_patches(
            std::slice::from_ref(&patch),
            transaction,
            "KEYNOTEKEY DELETE",
        )?;
        Ok(keynote_key_outcome(
            "keynotekey.deleted",
            format!("KEYNOTEKEY: deleted `{key}`; {remaining} entry(s) remain"),
        ))
    }

    /// `KEYNOTEKEY LIST`: read-only report of the stored library rows.
    fn list_keynote_keys(&self, command: &Command) -> CadResult<CommandOutcome> {
        let rows = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .keynote_library()
            .map(|table| table.listed_rows())
            .unwrap_or_default();
        let message = if rows.is_empty() {
            "KEYNOTEKEY: no keynote library entries are stored in this document".to_string()
        } else {
            format!(
                "KEYNOTEKEY: {} entry(s): {}",
                rows.len(),
                rows.join(", ")
            )
        };
        Ok(keynote_key_outcome("keynotekey.listed", message))
    }
}

fn validate_key(raw: &str) -> CadResult<String> {
    let key = raw.trim();
    if key.is_empty()
        || key.chars().count() > KEYNOTE_LIBRARY_KEY_MAX_CHARS
        || has_control_character(key)
        || key.chars().any(char::is_whitespace)
    {
        return Err(invalid(
            "keynotekey.key",
            format!(
                "a keynote key must be one token of 1..={KEYNOTE_LIBRARY_KEY_MAX_CHARS} \
                 characters without control characters, got {:?}",
                raw
            ),
        ));
    }
    Ok(key.to_string())
}

fn validate_text(raw: &str) -> CadResult<String> {
    let text = raw.trim();
    if text.is_empty()
        || text.chars().count() > KEYNOTE_LIBRARY_TEXT_MAX_CHARS
        || has_control_character(text)
    {
        return Err(invalid(
            "keynotekey.text",
            format!(
                "a keynote text must be 1..={KEYNOTE_LIBRARY_TEXT_MAX_CHARS} characters without \
                 control characters, got {:?}",
                raw
            ),
        ));
    }
    Ok(text.to_string())
}

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

fn not_found(key: &str) -> CadError {
    invalid(
        "keynotekey.not_found",
        format!("keynote key {key:?} is not stored in this document"),
    )
}

fn invalid(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn keynote_key_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
