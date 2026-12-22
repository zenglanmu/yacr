//! The persisted Support File Search Path list (root `supportFileSearchPaths`
//! leaf).
//!
//! The list is a user preference, never drawing data. Order is significant:
//! the paths are searched in the order the user keeps here. The default is the
//! empty list — no product default folders are invented. Each entry is trimmed
//! and must contain no control characters; an empty entry is refused. A write
//! replaces the whole list atomically and rolls back in memory when the
//! preference document cannot be persisted.

use super::*;

/// The root preference key of the Support File Search Path list.
pub const SUPPORT_FILE_SEARCH_PATHS_PREFERENCE_KEY: &str = "supportFileSearchPaths";

/// Trim and validate one list of folders.
///
/// A valid list preserves the caller's order and duplicates; each entry is
/// trimmed of surrounding whitespace, and a trimmed empty entry or one carrying
/// a control character (newline, tab, NUL, DEL, ...) refuses the whole list.
/// The returned vector is the exact value written to the preference document.
pub(crate) fn normalize_support_file_search_paths(
    paths: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::with_capacity(paths.len());
    for raw in paths {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
            return Err(SETTINGS_INVALID_VALUE);
        }
        normalized.push(trimmed.to_string());
    }
    Ok(normalized)
}

/// Extract one durable `supportFileSearchPaths` value.
///
/// A present leaf must be an array of strings whose entries all pass the same
/// validation as a runtime write. Anything else (absent, non-array, a non-string
/// entry, an empty entry, a control character) is ignored as absent, so the
/// documented empty default applies and an older/newer build never breaks
/// startup.
pub(crate) fn support_file_search_paths_from_value(
    value: &serde_json::Value,
) -> Option<Vec<String>> {
    let array = value.as_array()?;
    let mut paths = Vec::with_capacity(array.len());
    for item in array {
        paths.push(item.as_str()?.to_string());
    }
    normalize_support_file_search_paths(&paths).ok()
}

impl HostCore {
    /// The persisted Support File Search Path list (root
    /// `supportFileSearchPaths` leaf, default empty).
    pub fn support_file_search_paths(&self) -> Vec<String> {
        self.root_preferences.borrow().support_file_search_paths()
    }

    /// Apply a whole Support File Search Path list.
    ///
    /// The key table has already validated the value, so this method trims the
    /// entries once more and persists the whole list as one root leaf. A failed
    /// persistence restores the previous in-memory list and returns the real
    /// refusal; a successful write is immediately visible to
    /// [`HostCore::support_file_search_paths`] and the settings snapshot.
    pub(crate) fn apply_support_file_search_paths(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::TextList(paths) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let normalized = normalize_support_file_search_paths(paths)
            .map_err(|code| CadError::InvalidInput(code.into()))?;
        let previous = self
            .root_preferences
            .borrow_mut()
            .support_file_search_paths
            .replace(normalized);
        if let Err(error) = self.persist_preference() {
            self.root_preferences
                .borrow_mut()
                .support_file_search_paths = previous;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }
}
