#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn source_key(global_id: Option<&str>, step_id: u32) -> String {
    match global_id {
        Some(id) => id.to_string(),
        // A non-root definition still has a file-local identity; the step id is
        // written in the file, not guessed.
        None => format!("#{step_id}"),
    }
}
pub(crate) fn definition_source(document_id: &Option<String>, key: &str) -> BimSource {
    BimSource {
        connector: CONNECTOR.to_string(),
        document_id: document_id.clone(),
        id: Some(key.to_string()),
        native_id: None,
    }
}
/// Insert one row unless the count budget is exhausted.
///
/// A dropped row returns `false`, and the caller leaves every element reference
/// to it `None` — the document never points at a definition that is not there.
pub(crate) fn insert_definition(
    definitions: &mut BimDefinitions,
    stats: &mut Stats,
    row: BimDefinition,
) -> bool {
    let id = row.id().to_string();
    if definitions.get(&id).is_some() {
        return true;
    }
    if definitions.len() >= BIM_MAX_DEFINITIONS {
        stats.budget_exceeded += 1;
        return false;
    }
    match definitions.insert(row) {
        Ok(()) => true,
        Err(_) => {
            // A duplicate id is the only refusal `insert` documents; the check
            // above should have caught it. Count it rather than lose the row
            // silently.
            stats.budget_exceeded += 1;
            false
        }
    }
}
pub(crate) fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|text| !text.trim().is_empty())
}
/// A non-empty, per-string-budgeted text field (a name, an id, a tag).
pub(crate) fn bounded_text(value: Option<&str>, stats: &mut Stats) -> Option<String> {
    let value = non_empty(value)?;
    if value.len() > BIM_MAX_STRING_BYTES {
        stats.budget_exceeded += 1;
        return None;
    }
    Some(value.to_string())
}
/// A text value that may legitimately be empty; only its length is bounded.
pub(crate) fn bounded_string(value: &str, stats: &mut Stats) -> Option<String> {
    if value.len() > BIM_MAX_STRING_BYTES {
        stats.budget_exceeded += 1;
        return None;
    }
    Some(value.to_string())
}
