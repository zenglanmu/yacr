//! `WORKSETS <name> [ASSIGN]`, `SYNC` and `RELOADLATEST`: project worksets and
//! the local-sync checkpoint (`tables/worksets.json`, `.ymodel` minor 105).
//!
//! The record is one singleton document table row
//! `{ "active": <String>, "worksets": [<String>, ...],
//! "assignments": { "<entity id decimal>": <String>, ... },
//! "synced_revision": <u64> }` (see [`cad_db::Worksets`]).
//!
//! # `WORKSETS <name> [ASSIGN]`
//!
//! `name` is the whole argument segment minus an optional trailing `ASSIGN`
//! (case-insensitive; the argument parser owns that split). The name is trimmed
//! and must be `1..=64` characters without control characters
//! (`worksets.name`); a payload that is not this command is refused
//! (`worksets.payload`).
//!
//! * With no record yet, the command creates
//!   `{ active: name, worksets: [name], assignments: {}, synced_revision: 0 }`.
//! * With a record, a name not in `worksets` is appended and `active` is set to
//!   the name in every case.
//! * With `ASSIGN`, the current selection must be `1..=64` whole top-level
//!   entities of this document (no block-member instances and no sub-elements;
//!   every entity must exist). BIM identity is not required. Each selected
//!   entity (ascending entity id) is assigned to the named workset, replacing
//!   its previous assignment; no entity geometry or BIM data is touched. An
//!   empty (or oversized) selection is refused as `worksets.selection` with
//!   zero writes. Without `ASSIGN`, assignments are left untouched.
//!
//! A write replaces the record as one database revision with one
//! `TableKind::Worksets` dirty mark. Content identical to the stored record is
//! a no-op: the revision is unchanged and the command still answers
//! `worksets.applied` with a "nothing was written" message. Every successful
//! command answers `worksets.applied` naming the active workset, the workset
//! count (and how many were added by this command), and the assignment count.
//! Every refusal happens before the document is touched.
//!
//! # `SYNC`
//!
//! `SYNC` takes no payload (`sync.payload` otherwise) and requires an existing
//! worksets record (`worksets.not_configured` otherwise). It stores
//! `synced_revision = current drawing revision` (the revision **before** the
//! table write) in the record. Because the table write itself advances the
//! revision by one, the **stable revision after a sync is
//! `synced_revision + 1`**; that is the revision `RELOADLATEST` targets. When
//! the stored `synced_revision` already equals the pre-write revision, `SYNC`
//! is a no-op and does not advance the revision. Every success answers
//! `worksets.synced` with the synced revision, the current revision and the
//! active workset name.
//!
//! # `RELOADLATEST`
//!
//! `RELOADLATEST` takes no payload (`reloadlatest.payload` otherwise) and
//! requires the worksets record (`worksets.not_configured`). Its target stable
//! revision is `synced_revision + 1` (the revision produced by the last `SYNC`
//! table write). If the current drawing revision is at or below the target it
//! answers `worksets.up_to_date` with no write and no undo. Otherwise it needs
//! `current_revision - target` undo steps; when the undo history holds fewer
//! recorded steps (there were writes that record no undo, or the step count
//! cannot match), it refuses `worksets.cannot_reload` naming the needed and
//! available steps **before undoing anything**, leaving the document, revision,
//! undo and redo stacks untouched. When enough steps exist, the command calls
//! the ordinary `UNDO` path that many times (keeping the undone steps on the
//! redo stack, so `REDO` still restores them), then stores the target revision
//! on the drawing (undo replays advance the revision, so the reload explicitly
//! rewinds it to the stable target) and answers `worksets.reloaded` with the
//! reverted step count and target revision. The worksets table, including its
//! `synced_revision`, is not rewritten; a second `RELOADLATEST` is therefore
//! `up_to_date`.
//!
//! # Undo
//!
//! `WORKSETS` and `SYNC` do not record a drawing undo step in this slice (the
//! worksets table is document settings held in the same `cad-db` side-table
//! family as the cover, phasing and color-scheme tables, and `cad-history` owns
//! the future per-table patch lane). They change one revision only, and `UNDO`
//! leaves the worksets record as written. `cad_db` exposes `WorksetsPatch` /
//! `apply_worksets_patches` for that future history wiring. `RELOADLATEST`
//! changes the drawing through the existing undo path, so those drawing steps
//! move to the redo stack as usual.

use std::collections::BTreeMap;

use cad_db::Worksets;
use cad_domain::EntityId;

use super::*;

/// Largest selection `WORKSETS ... ASSIGN` accepts, in whole entities.
const MAX_ASSIGN_SELECTION: usize = 64;

impl Application {
    /// Apply one `WORKSETS <name> [ASSIGN]` command.
    pub(crate) fn set_worksets(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Worksets(input)) => input,
            _ => {
                return Err(invalid(
                    "worksets.payload",
                    "WORKSETS takes <name> [ASSIGN]",
                ))
            }
        };
        let name = validate_name("worksets.name", &input.name)?;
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
            (document.drawing.worksets(), selected)
        };
        let existing_worksets = current
            .as_ref()
            .map(|worksets| worksets.worksets.len())
            .unwrap_or(0);
        let next = match &current {
            Some(worksets) => {
                let mut list = worksets.worksets.clone();
                if !list.iter().any(|existing| existing == &name) {
                    list.push(name.clone());
                }
                let mut assignments = worksets.assignments.clone();
                if let Some(ids) = &selected {
                    for id in ids {
                        assignments.insert(*id, name.clone());
                    }
                }
                Worksets::new(name.clone(), list, assignments, worksets.synced_revision)?
            }
            None => {
                let mut assignments = BTreeMap::new();
                if let Some(ids) = &selected {
                    for id in ids {
                        assignments.insert(*id, name.clone());
                    }
                }
                Worksets::new(name.clone(), vec![name.clone()], assignments, 0)?
            }
        };
        let added = next.worksets.len().saturating_sub(existing_worksets);
        let assigned_here = selected.as_ref().map(Vec::len).unwrap_or(0);
        let message = format!(
            "WORKSETS: active workset is `{}`; {} workset(s) ({} added); {} assignment(s) \
             ({} assigned here)",
            next.active,
            next.worksets.len(),
            added,
            next.assignments.len(),
            assigned_here
        );
        if current.as_ref() == Some(&next) {
            return Ok(worksets_outcome(
                "worksets.applied",
                format!("{message}; nothing was written"),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        std::sync::Arc::make_mut(&mut document.drawing).apply_worksets(
            next,
            transaction,
            "WORKSETS",
        )?;
        Ok(worksets_outcome("worksets.applied", message))
    }

    /// Apply one `SYNC` command: record the current revision as the sync point.
    pub(crate) fn sync_worksets(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(
            command.payload,
            CommandPayload::Architecture(ArchCommand::Sync)
        ) {
            return Err(invalid("sync.payload", "SYNC takes no arguments"));
        }
        let (current, revision) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let current = document.drawing.worksets().ok_or_else(|| {
                invalid(
                    "worksets.not_configured",
                    "SYNC needs project worksets; run WORKSETS <name> first",
                )
            })?;
            (current, document.drawing.revision())
        };
        let synced_revision = current.synced_revision;
        if synced_revision == revision.0 {
            return Ok(worksets_outcome(
                "worksets.synced",
                format!(
                    "SYNC: workset `{}` synced_revision={} current_revision={} \
                     (nothing was written)",
                    current.active, synced_revision, revision.0
                ),
            ));
        }
        let mut next = current.clone();
        next.synced_revision = revision.0;
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        std::sync::Arc::make_mut(&mut document.drawing).apply_worksets(
            next.clone(),
            transaction,
            "SYNC",
        )?;
        // The table write is one revision, so the stable post-sync revision is
        // synced_revision + 1 (what RELOADLATEST targets).
        let current_revision = Revision(revision.0.saturating_add(1));
        Ok(worksets_outcome(
            "worksets.synced",
            format!(
                "SYNC: workset `{}` synced_revision={} current_revision={}",
                next.active, next.synced_revision, current_revision.0
            ),
        ))
    }

    /// Apply one `RELOADLATEST` command: undo back to the last `SYNC` point.
    pub(crate) fn reload_latest_worksets(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(
            command.payload,
            CommandPayload::Architecture(ArchCommand::ReloadLatest)
        ) {
            return Err(invalid(
                "reloadlatest.payload",
                "RELOADLATEST takes no arguments",
            ));
        }
        let (synced_revision, active, current_revision) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let worksets = document.drawing.worksets().ok_or_else(|| {
                invalid(
                    "worksets.not_configured",
                    "RELOADLATEST needs project worksets; run WORKSETS <name> first",
                )
            })?;
            (
                worksets.synced_revision,
                worksets.active,
                document.drawing.revision(),
            )
        };
        let Some(target_raw) = synced_revision.checked_add(1) else {
            // `synced_revision` is u64::MAX, so its checkpoint is newer than
            // every possible drawing revision: there is nothing to roll back.
            return Ok(worksets_outcome(
                "worksets.up_to_date",
                format!(
                    "RELOADLATEST: workset `{active}` is already up to date at revision {} \
                     (synced_revision={synced_revision})",
                    current_revision.0
                ),
            ));
        };
        if current_revision.0 <= target_raw {
            return Ok(worksets_outcome(
                "worksets.up_to_date",
                format!(
                    "RELOADLATEST: workset `{active}` is already up to date; \
                     current_revision={} target_revision={target_raw}",
                    current_revision.0
                ),
            ));
        }
        let required = current_revision.0 - target_raw;
        let available = self
            .history
            .get(&command.document)
            .map(|history| history.undo_depth())
            .unwrap_or(0);
        let required_steps = match usize::try_from(required) {
            Ok(steps) if steps <= available => steps,
            _ => {
                return Err(invalid(
                    "worksets.cannot_reload",
                    format!(
                        "RELOADLATEST needs {required} undo step(s) to reach target revision \
                         {target_raw}, but only {available} step(s) are available"
                    ),
                ))
            }
        };
        let mut changes = None;
        for _ in 0..required_steps {
            let outcome = self.undo_drawing(command.document)?;
            changes = outcome.changes;
        }
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        std::sync::Arc::make_mut(&mut document.drawing)
            .rewind_revision_for_reload(Revision(target_raw))?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "worksets.reloaded".into(),
                message: format!(
                    "RELOADLATEST: workset `{active}` reloaded {required_steps} step(s) to \
                     target_revision={target_raw}"
                ),
            }],
            measurement: None,
            point_report: None,
        })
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
            "worksets.selection",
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
                "worksets.selection",
                format!(
                    "selected entity {} belongs to document {} rather than the command document {}",
                    reference.entity.0, reference.document.0, document.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "worksets.selection",
                format!(
                    "selected entity {} is a block-member instance or a sub-element; WORKSETS \
                     ... ASSIGN takes whole top-level entities",
                    reference.entity.0
                ),
            ));
        }
        if drawing.entity(reference.entity).is_none() {
            return Err(invalid(
                "worksets.selection",
                format!("selected entity {} does not exist", reference.entity.0),
            ));
        }
        ids.insert(reference.entity);
    }
    Ok(ids.into_iter().collect())
}

fn worksets_outcome(code: &str, message: String) -> CommandOutcome {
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
