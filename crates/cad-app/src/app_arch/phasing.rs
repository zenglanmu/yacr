//! `PHASING <name>`: the document's active project phase and phase list.
//!
//! The setting is one singleton document table row `tables/phases.json`
//! (`{ "active": <String>, "phases": [<String>, ...] }`, `.ymodel` minor 103).
//! Setting a name ensures the (trimmed) name exists in `phases` — appending it
//! to the end when it is new — and makes it the active phase. The name must be
//! 1..=64 characters without control characters (`phasing.name`); a payload
//! that is not this command is refused (`phasing.payload`). Every refusal
//! happens before the document is touched.
//!
//! A write replaces the record as one database revision with one
//! `TableKind::Phasing` dirty mark. Writing the same active phase with exactly
//! the same phase list is a no-op: it leaves the revision unchanged and answers
//! `phasing.applied` with a "nothing was written" message. Every successful
//! command (written or no-op) answers `phasing.applied` with the current active
//! phase and the full phase list.
//!
//! # Undo
//!
//! The phase record is document settings held in the same `cad-db` side-table
//! family as the configuration and cover tables, and this slice adds no
//! undo-history lane for it (`cad-history` owns the per-table patch lanes). The
//! command therefore changes one revision and one undo step is not recorded;
//! `UNDO` leaves the phase record as written. The database exposes
//! `PhasingPatch` / `apply_phasing_patches` for the future history wiring.
//! Save/reopen and new/close still carry the table through the ordinary
//! snapshot path.

use super::*;

impl Application {
    /// Apply one `PHASING <name>` command.
    pub(crate) fn set_phasing(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Phasing(input)) => input,
            _ => return Err(invalid("phasing.payload", "PHASING takes <name>")),
        };
        let name = validate_name("phasing.name", &input.name)?;
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .phasing();
        let next = match &current {
            Some(phasing) => {
                let mut phases = phasing.phases.clone();
                if !phases.iter().any(|phase| phase == &name) {
                    phases.push(name.clone());
                }
                cad_db::Phasing::new(name.clone(), phases)?
            }
            None => cad_db::Phasing::new(name.clone(), vec![name.clone()])?,
        };
        let list = phase_list(&next.phases);
        if current.as_ref() == Some(&next) {
            return Ok(phasing_outcome(format!(
                "PHASING: `{}` is already the active phase; phases: {list}; nothing was written",
                next.active
            )));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        std::sync::Arc::make_mut(&mut document.drawing).apply_phasing(
            next.clone(),
            transaction,
            "PHASING",
        )?;
        Ok(phasing_outcome(format!(
            "PHASING: active phase is `{}`; phases: {list}",
            next.active
        )))
    }
}

fn phase_list(phases: &[String]) -> String {
    phases
        .iter()
        .map(|phase| format!("`{phase}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn phasing_outcome(message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "phasing.applied".into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
