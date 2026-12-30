//! `DESIGNOPTIONS <name> [ASSIGN]`: document design options
//! (`tables/design-options.json`, `.ymodel` minor 107).
//!
//! The record is one singleton document table row
//! `{ "active": <String>, "options": [<String>, ...],
//! "assignments": { "<entity id decimal>": <String>, ... } }` (see
//! [`cad_db::DesignOptions`]).
//!
//! # `DESIGNOPTIONS <name> [ASSIGN]`
//!
//! `name` is the whole argument segment minus an optional trailing `ASSIGN`
//! (case-insensitive; the argument parser owns that split). The name is trimmed
//! and must be `1..=64` characters without control characters
//! (`designoptions.name`); a payload that is not this command is refused
//! (`designoptions.payload`).
//!
//! * With no record yet, the command creates
//!   `{ active: name, options: [name], assignments: {} }`.
//! * With a record, a name not in `options` is appended and `active` is set to
//!   the name in every case.
//! * With `ASSIGN`, the current selection must be `1..=64` whole top-level
//!   entities of this document (no block-member instances and no sub-elements;
//!   every entity must exist). BIM identity is not required. Each selected
//!   entity (ascending entity id) is assigned to the named design option,
//!   replacing its previous assignment; no entity geometry or BIM data is
//!   touched. An empty (or oversized) selection is refused as
//!   `designoptions.selection` with zero writes. Without `ASSIGN`, assignments
//!   are left untouched.
//!
//! A write replaces the record as one database revision with one
//! `TableKind::DesignOptions` dirty mark. Content identical to the stored
//! record is a no-op: the revision is unchanged and the command still answers
//! `designoptions.applied` with a "nothing was written" message. Every
//! successful command answers `designoptions.applied` naming the active option,
//! the option count (and how many were added by this command), and the
//! assignment count. Every refusal happens before the document is touched.
//!
//! # Undo
//!
//! `DESIGNOPTIONS` does not record a drawing undo step in this slice (the
//! design-options table is document settings held in the same `cad-db`
//! side-table family as the phasing, color-scheme, worksets and view-template
//! tables, and `cad-history` owns the future per-table patch lane). It changes
//! one revision only, and `UNDO` leaves the design-options record as written.
//! `cad_db` exposes `DesignOptionsPatch` / `apply_design_options_patches` for
//! that future history wiring.

use std::collections::BTreeMap;

use cad_db::DesignOptions;
use cad_domain::EntityId;

use super::*;

/// Largest selection `DESIGNOPTIONS ... ASSIGN` accepts, in whole entities.
const MAX_ASSIGN_SELECTION: usize = 64;

impl Application {
    /// Apply one `DESIGNOPTIONS <name> [ASSIGN]` command.
    pub(crate) fn set_design_options(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::DesignOptions(input)) => input,
            _ => {
                return Err(invalid(
                    "designoptions.payload",
                    "DESIGNOPTIONS takes <name> [ASSIGN]",
                ))
            }
        };
        let name = validate_name("designoptions.name", &input.name)?;
        let (current, selected) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let selected = if input.assign {
                Some(selected_entities(
                    &document.drawing,
                    session,
                    command.document,
                )?)
            } else {
                None
            };
            (document.drawing.design_options(), selected)
        };
        let existing_options = current
            .as_ref()
            .map(|options| options.options.len())
            .unwrap_or(0);
        let next = match &current {
            Some(options) => {
                let mut list = options.options.clone();
                if !list.iter().any(|existing| existing == &name) {
                    list.push(name.clone());
                }
                let mut assignments = options.assignments.clone();
                if let Some(ids) = &selected {
                    for id in ids {
                        assignments.insert(*id, name.clone());
                    }
                }
                DesignOptions::new(name.clone(), list, assignments)?
            }
            None => {
                let mut assignments = BTreeMap::new();
                if let Some(ids) = &selected {
                    for id in ids {
                        assignments.insert(*id, name.clone());
                    }
                }
                DesignOptions::new(name.clone(), vec![name.clone()], assignments)?
            }
        };
        let added = next.options.len().saturating_sub(existing_options);
        let assigned_here = selected.as_ref().map(Vec::len).unwrap_or(0);
        let message = format!(
            "DESIGNOPTIONS: active design option is `{}`; {} option(s) ({} added); \
             {} assignment(s) ({} assigned here)",
            next.active,
            next.options.len(),
            added,
            next.assignments.len(),
            assigned_here
        );
        if current.as_ref() == Some(&next) {
            return Ok(design_options_outcome(
                "designoptions.applied",
                format!("{message}; nothing was written"),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        std::sync::Arc::make_mut(&mut document.drawing).apply_design_options(
            next,
            transaction,
            "DESIGNOPTIONS",
        )?;
        Ok(design_options_outcome("designoptions.applied", message))
    }
}

/// Validate the `ASSIGN` selection and return the entity ids in ascending order.
fn selected_entities(
    drawing: &cad_db::DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
) -> CadResult<Vec<EntityId>> {
    let refs = session.selection.refs();
    if refs.is_empty() || refs.len() > MAX_ASSIGN_SELECTION {
        return Err(invalid(
            "designoptions.selection",
            format!(
                "select 1..={MAX_ASSIGN_SELECTION} whole top-level entities to assign; {} row(s) \
                 are selected",
                refs.len()
            ),
        ));
    }
    let mut ids = std::collections::BTreeSet::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "designoptions.selection",
                format!(
                    "selected entity {} belongs to document {} rather than the command document {}",
                    reference.entity.0, reference.document.0, document.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "designoptions.selection",
                format!(
                    "selected entity {} is a block-member instance or a sub-element; \
                     DESIGNOPTIONS ... ASSIGN takes whole top-level entities",
                    reference.entity.0
                ),
            ));
        }
        if drawing.entity(reference.entity).is_none() {
            return Err(invalid(
                "designoptions.selection",
                format!("selected entity {} does not exist", reference.entity.0),
            ));
        }
        ids.insert(reference.entity);
    }
    Ok(ids.into_iter().collect())
}

fn design_options_outcome(code: &str, message: String) -> CommandOutcome {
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
