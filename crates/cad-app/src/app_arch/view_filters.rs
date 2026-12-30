//! `VIEWFILTER ADD|DELETE|APPLY <...>` / `VIEWFILTER CLEAR|LIST`: document-level
//! BIM view filters (`tables/view-filters.json`, `.ymodel` minor 108 for
//! category-only rows and minor 110 when any row carries a parameter condition).
//!
//! A view filter is one named BIM selector: `{ name, category }` with an
//! optional `{ parameter, value }` pset property condition, stored in the
//! document's `tables/view-filters.json` row array sorted by name (the
//! `cad-db` codec owns that shape). The wildcard category `*` selects every BIM
//! element; any other category is matched ASCII case-insensitively against the
//! element's `BimElement.category` (`eq_ignore_ascii_case`). A parameter
//! condition additionally requires the element to have at least one pset
//! property whose key equals `parameter` exactly (case-sensitive) and whose
//! value text equals `value` after trimming the value text (see
//! [`cad_db::ViewFilter::matches`]).
//!
//! # Actions
//!
//! * `ADD <name> <category> [PARAM <parameter> <value...>]`: validate the name
//!   and category (`1..=64` characters, trimmed, no control characters;
//!   `viewfilter.name` / `viewfilter.category`), then the optional condition
//!   (`parameter` `1..=64` and `value` `1..=128` characters, trimmed, no
//!   control characters; `viewfilter.parameter` / `viewfilter.value`), and
//!   upsert the row by name. `parameter` and `value` must be supplied together
//!   or not at all (`viewfilter.payload`). Replacing a row with different
//!   content, or creating the first row (which creates the table), is one
//!   revision with one `TableKind::ViewFilters` dirty mark and no undo step.
//!   Adding the identical row (including an identical condition) is a no-op: no
//!   revision is raised. Answers `viewfilter.added`.
//! * `DELETE <name>`: remove the row; an empty table drops the slot (`None`),
//!   one revision, no undo step. An absent name (or absent table) refuses
//!   `viewfilter.not_found` with zero changes. Answers `viewfilter.deleted`.
//! * `APPLY <name>`: require the filter (`viewfilter.not_found`), then hide the
//!   current session's matching BIM elements by inserting their model-space
//!   `SelectionRef`s into `session.hidden_entities` — the same session set
//!   `HIDEOBJECTS`/`ISOLATEOBJECTS` write. Session state only: no document
//!   write and no revision. The filter name is also recorded in the session's
//!   sorted active view-filter list (`session.active_view_filters`, projected as
//!   `cad_status.activeViewFilters`), even when no element matches. Elements
//!   already in the hidden set are counted in `matched`; elements newly
//!   inserted are counted in `newly_hidden`, and `hidden` is the session
//!   hidden-set size after the apply. A filter with no matching element
//!   succeeds and reports `matched 0` / `newly_hidden 0` and still becomes
//!   active. Answers `viewfilter.applied` with `name`, `category`, `matched`,
//!   `hidden`, `newly_hidden` and `active`, plus `parameter`/`value` when the
//!   filter carries a condition; `outcome.objects` lists the matched entity ids
//!   in ascending entity-id order (the BIM table is a `BTreeMap` keyed by
//!   entity id). `CommandOutcome.objects` has no cap in this crate, so every
//!   match is reported, never truncated.
//! * `CLEAR`: clear the current session hidden set (`session.hidden_entities`)
//!   **and** the active view-filter list (`session.active_view_filters`), the
//!   same session set `UNISOLATEOBJECTS` clears. View-filter hiding is not
//!   attributed per filter, so CLEAR clears the whole session hidden set and
//!   the `viewfilter.cleared` diagnostic says so. No document write and no
//!   revision; with nothing hidden and no active filter it is a successful
//!   no-op. Answers `viewfilter.cleared`.
//! * `LIST` (also the bare `VIEWFILTER`): read-only report of the stored
//!   `name (category)` rows in table order (sorted by name); a row with a
//!   condition is reported as `name (category, parameter=<key>,
//!   value=<text>)`. Answers
//!   `viewfilter.listed`; an absent table lists nothing. No table change and no
//!   revision.
//!
//! Every refusal happens before the document or session is touched. A payload
//! that is not this command (or whose action/name/category shape does not match
//! the action) refuses `viewfilter.payload`; an unknown action refuses
//! `viewfilter.action`.
//!
//! # Undo
//!
//! The view-filter table is document settings in the same `cad-db` side-table
//! family as the phasing, color-scheme, worksets and view-template tables;
//! ADD/DELETE raise one revision and record no undo step (`cad_history` owns
//! the future per-table patch lane; `ViewFiltersPatch` /
//! `apply_view_filters_patches` exist for it). APPLY and CLEAR only touch
//! session state and raise no revision. DELETE removes the deleted filter name
//! from the session active list after the table write succeeds; ADD and LIST
//! leave the active list untouched.

use std::sync::Arc;

use cad_db::{ViewFilter, ViewFilters, ViewFiltersPatch};
use cad_domain::{EntityId, ObjectId};

use super::*;

impl Application {
    /// Apply one `VIEWFILTER ...` command.
    pub(crate) fn view_filter(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input =
            match &command.payload {
                CommandPayload::Architecture(ArchCommand::ViewFilter(input)) => input.clone(),
                _ => return Err(invalid(
                    "viewfilter.payload",
                    "VIEWFILTER takes ADD <name> <category>, DELETE|APPLY <name>, CLEAR or LIST",
                )),
            };
        let action = input.action.trim().to_ascii_uppercase();
        match action.as_str() {
            "ADD" => {
                let raw_name = input.name.as_deref().ok_or_else(|| {
                    invalid(
                        "viewfilter.payload",
                        "VIEWFILTER ADD takes a filter name and a category",
                    )
                })?;
                let raw_category = input.category.as_deref().ok_or_else(|| {
                    invalid(
                        "viewfilter.payload",
                        "VIEWFILTER ADD takes a filter name and a category",
                    )
                })?;
                let name = validate_name(raw_name)?;
                let category = validate_category(raw_category)?;
                let condition = match (input.parameter.as_deref(), input.value.as_deref()) {
                    (None, None) => None,
                    (Some(parameter), Some(value)) => {
                        Some((validate_parameter(parameter)?, validate_value(value)?))
                    }
                    _ => {
                        return Err(invalid(
                            "viewfilter.payload",
                            "VIEWFILTER ADD parameter and value must be given together",
                        ));
                    }
                };
                self.add_view_filter(
                    command,
                    &name,
                    &category,
                    condition
                        .as_ref()
                        .map(|(parameter, value)| (parameter.as_str(), value.as_str())),
                )
            }
            "DELETE" | "APPLY" => {
                if input.category.is_some() || input.parameter.is_some() || input.value.is_some() {
                    return Err(invalid(
                        "viewfilter.payload",
                        format!(
                            "VIEWFILTER {action} takes only a filter name, not a category or \
                             parameter condition"
                        ),
                    ));
                }
                let raw_name = input.name.as_deref().ok_or_else(|| {
                    invalid(
                        "viewfilter.payload",
                        format!("VIEWFILTER {action} needs a filter name"),
                    )
                })?;
                let name = validate_name(raw_name)?;
                match action.as_str() {
                    "DELETE" => self.delete_view_filter(session, command, &name),
                    "APPLY" => self.apply_view_filter(session, command, &name),
                    _ => unreachable!("the action word was matched above"),
                }
            }
            "CLEAR" | "LIST" => {
                if input.name.is_some()
                    || input.category.is_some()
                    || input.parameter.is_some()
                    || input.value.is_some()
                {
                    return Err(invalid(
                        "viewfilter.payload",
                        format!(
                            "VIEWFILTER {action} takes no name, category or parameter condition"
                        ),
                    ));
                }
                match action.as_str() {
                    "CLEAR" => self.clear_view_filters(session, command),
                    "LIST" => self.list_view_filters(command),
                    _ => unreachable!("the action word was matched above"),
                }
            }
            _ => Err(invalid(
                "viewfilter.action",
                format!(
                    "unknown VIEWFILTER action {:?}; expected ADD, DELETE, APPLY, CLEAR or LIST",
                    input.action
                ),
            )),
        }
    }

    /// `VIEWFILTER ADD <name> <category> [PARAM <parameter> <value...>]`:
    /// upsert one filter row.
    fn add_view_filter(
        &mut self,
        command: &Command,
        name: &str,
        category: &str,
        condition: Option<(&str, &str)>,
    ) -> CadResult<CommandOutcome> {
        let filter = match condition {
            Some((parameter, value)) => {
                ViewFilter::with_parameter(name, category, parameter, value)
            }
            None => ViewFilter::new(name, category),
        }
        .map_err(|error| invalid("viewfilter.filter", error.to_string()))?;
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .view_filters();
        let mut filters = current
            .as_ref()
            .map(|table| table.filters.clone())
            .unwrap_or_default();
        let existed = match filters
            .iter_mut()
            .find(|existing| existing.name == filter.name)
        {
            Some(existing) => {
                *existing = filter.clone();
                true
            }
            None => {
                filters.push(filter.clone());
                false
            }
        };
        let next = ViewFilters::new(filters)
            .map_err(|error| invalid("viewfilter.filter", error.to_string()))?;
        if current.as_ref() == Some(&next) {
            return Ok(view_filter_outcome(
                "viewfilter.added",
                format!(
                    "VIEWFILTER: `{}` already filters category {}{}; nothing was written",
                    filter.name,
                    filter.category,
                    condition_suffix(&filter)
                ),
                Vec::new(),
                Vec::new(),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_view_filters(
            next,
            transaction,
            "VIEWFILTER ADD",
        )?;
        let verb = if existed { "updated" } else { "added" };
        Ok(view_filter_outcome(
            "viewfilter.added",
            format!(
                "VIEWFILTER: {verb} `{}` (category {}{})",
                filter.name,
                filter.category,
                condition_suffix(&filter)
            ),
            Vec::new(),
            Vec::new(),
        ))
    }

    /// `VIEWFILTER DELETE <name>`: remove one stored filter row.
    fn delete_view_filter(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        name: &str,
    ) -> CadResult<CommandOutcome> {
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .view_filters()
            .ok_or_else(|| not_found(name))?;
        let mut filters = current.filters.clone();
        let before = filters.len();
        filters.retain(|filter| filter.name != name);
        if filters.len() == before {
            return Err(not_found(name));
        }
        let next = if filters.is_empty() {
            None
        } else {
            Some(
                ViewFilters::new(filters)
                    .map_err(|error| invalid("viewfilter.filter", error.to_string()))?,
            )
        };
        let remaining = next.as_ref().map(|table| table.filters.len()).unwrap_or(0);
        let patch = ViewFiltersPatch {
            before: Some(current),
            after: next,
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_view_filters_patches(
            std::slice::from_ref(&patch),
            transaction,
            "VIEWFILTER DELETE",
        )?;
        // A deleted filter can no longer be "active"; drop the dangling name.
        session.remove_active_view_filter(name);
        Ok(view_filter_outcome(
            "viewfilter.deleted",
            format!("VIEWFILTER: deleted `{name}`; {remaining} filter(s) remain"),
            Vec::new(),
            Vec::new(),
        ))
    }

    /// `VIEWFILTER APPLY <name>`: hide the matching BIM elements for this
    /// session only (no document write, no revision).
    fn apply_view_filter(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        name: &str,
    ) -> CadResult<CommandOutcome> {
        // --- Read and compute everything before touching the session --------
        let (filter, matched_ids) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let table = document
                .drawing
                .view_filters()
                .ok_or_else(|| not_found(name))?;
            let filter = table.get(name).cloned().ok_or_else(|| not_found(name))?;
            let matched_ids: Vec<EntityId> = document
                .drawing
                .bim_elements()
                .iter()
                .filter(|(_, element)| filter.matches(element))
                .map(|(id, _)| *id)
                .collect();
            (filter, matched_ids)
        };
        let matched = matched_ids.len();
        let mut newly_hidden = 0_usize;
        for entity in &matched_ids {
            let reference = crate::selection::model_ref(command.document, *entity);
            if session.hidden_entities.insert(reference) {
                newly_hidden += 1;
            }
        }
        if newly_hidden > 0 {
            session.begin_selecting();
        }
        // APPLY succeeds even with zero matches: the filter is active.
        session.add_active_view_filter(&filter.name);
        let hidden = session.hidden_entities.len();
        let active = session.active_view_filters.len();
        let objects: Vec<ObjectId> = matched_ids
            .iter()
            .map(|entity| ObjectId(entity.0))
            .collect();
        Ok(view_filter_outcome(
            "viewfilter.applied",
            format!(
                "VIEWFILTER: applied `{}` (category {}{}, matched {matched}, hidden {hidden}, \
                 newly hidden {newly_hidden}, active {active})",
                filter.name,
                filter.category,
                condition_suffix(&filter)
            ),
            objects,
            Vec::new(),
        ))
    }

    /// `VIEWFILTER CLEAR`: clear the session hidden set.
    fn clear_view_filters(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !self.workspace.documents.contains_key(&command.document) {
            return Err(CadError::InvalidInput("document not open".into()));
        }
        let cleared = session.hidden_entities.len();
        let cleared_filters = session.clear_active_view_filters();
        session.hidden_entities.clear();
        if cleared > 0 {
            session.begin_selecting();
        }
        let message = if cleared == 0 && cleared_filters == 0 {
            "VIEWFILTER: nothing was hidden in this session; nothing changed".to_string()
        } else {
            format!(
                "VIEWFILTER: cleared {cleared} session-hidden object(s) and {cleared_filters} \
                 active filter(s); the whole session hidden set was cleared because \
                 view-filter hiding is not attributed per filter"
            )
        };
        Ok(view_filter_outcome(
            "viewfilter.cleared",
            message,
            Vec::new(),
            Vec::new(),
        ))
    }

    /// `VIEWFILTER LIST`: read-only report of the stored filters.
    fn list_view_filters(&self, command: &Command) -> CadResult<CommandOutcome> {
        let rows = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .view_filters()
            .map(|table| table.filters)
            .unwrap_or_default();
        let message = if rows.is_empty() {
            "VIEWFILTER: no view filters are stored in this document".to_string()
        } else {
            let listed: Vec<String> = rows
                .iter()
                .map(|filter| match (&filter.parameter, &filter.value) {
                    (Some(parameter), Some(value)) => format!(
                        "{} ({}, parameter={}, value={})",
                        filter.name, filter.category, parameter, value
                    ),
                    _ => format!("{} ({})", filter.name, filter.category),
                })
                .collect();
            format!(
                "VIEWFILTER: {} filter(s): {}",
                rows.len(),
                listed.join(", ")
            )
        };
        Ok(view_filter_outcome(
            "viewfilter.listed",
            message,
            Vec::new(),
            Vec::new(),
        ))
    }
}

fn validate_name(raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty()
        || name.chars().count() > cad_db::VIEW_FILTERS_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            "viewfilter.name",
            format!(
                "a view filter name must be 1..={} characters without control characters, got {:?}",
                cad_db::VIEW_FILTERS_NAME_MAX_CHARS,
                raw
            ),
        ));
    }
    Ok(name.to_string())
}

fn validate_category(raw: &str) -> CadResult<String> {
    let category = raw.trim();
    if category.is_empty()
        || category.chars().count() > cad_db::VIEW_FILTERS_CATEGORY_MAX_CHARS
        || category.chars().any(char::is_control)
    {
        return Err(invalid(
            "viewfilter.category",
            format!(
                "a view filter category must be 1..={} characters without control characters, \
                 got {:?}",
                cad_db::VIEW_FILTERS_CATEGORY_MAX_CHARS,
                raw
            ),
        ));
    }
    Ok(category.to_string())
}

fn validate_parameter(raw: &str) -> CadResult<String> {
    let parameter = raw.trim();
    if parameter.is_empty()
        || parameter.chars().count() > cad_db::VIEW_FILTERS_PARAMETER_MAX_CHARS
        || parameter.chars().any(char::is_control)
    {
        return Err(invalid(
            "viewfilter.parameter",
            format!(
                "a view filter parameter must be 1..={} characters without control characters, \
                 got {:?}",
                cad_db::VIEW_FILTERS_PARAMETER_MAX_CHARS,
                raw
            ),
        ));
    }
    Ok(parameter.to_string())
}

fn validate_value(raw: &str) -> CadResult<String> {
    let value = raw.trim();
    if value.is_empty()
        || value.chars().count() > cad_db::VIEW_FILTERS_VALUE_MAX_CHARS
        || value.chars().any(char::is_control)
    {
        return Err(invalid(
            "viewfilter.value",
            format!(
                "a view filter value must be 1..={} characters without control characters, got \
                 {:?}",
                cad_db::VIEW_FILTERS_VALUE_MAX_CHARS,
                raw
            ),
        ));
    }
    Ok(value.to_string())
}

/// `, parameter=<key>, value=<text>` for a filter carrying a condition, or an
/// empty suffix for a category-only filter.
fn condition_suffix(filter: &ViewFilter) -> String {
    match (&filter.parameter, &filter.value) {
        (Some(parameter), Some(value)) => {
            format!(", parameter={parameter}, value={value}")
        }
        _ => String::new(),
    }
}

fn not_found(name: &str) -> CadError {
    invalid(
        "viewfilter.not_found",
        format!("view filter {name:?} is not stored in this document"),
    )
}

fn invalid(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn view_filter_outcome(
    code: &str,
    message: String,
    objects: Vec<ObjectId>,
    mut extra: Vec<Diagnostic>,
) -> CommandOutcome {
    let mut diagnostics = vec![Diagnostic {
        object: None,
        code: code.into(),
        message,
    }];
    diagnostics.append(&mut extra);
    CommandOutcome {
        objects,
        changes: None,
        diagnostics,
        measurement: None,
        point_report: None,
    }
}
