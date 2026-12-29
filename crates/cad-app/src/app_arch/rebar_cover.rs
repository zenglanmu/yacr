//! `COVER <distance> [name]`: the document's default concrete cover setting.
//!
//! The setting is one singleton document table row
//! `tables/rebar-cover.json` (`{ "distance": <f64>, "name": <String> }`,
//! `.ymodel` minor 102). An explicit `name` is trimmed and stored; omitting it
//! stores `"Default"`. The distance must be finite, greater than 0 and at most
//! `1_000_000` (`cover.distance`); an explicit blank or control-character name
//! is refused (`cover.name`); a payload that is not this command is refused
//! (`cover.payload`). Every refusal happens before the document is touched.
//!
//! A write replaces the record as one database revision with one
//! `TableKind::RebarCover` dirty mark. Writing values identical to the stored
//! ones is a no-op: it leaves the revision unchanged and answers
//! `cover.updated` with a "nothing was written" message. A real write answers
//! `cover.updated` with the name and thickness in the message.
//!
//! # Undo
//!
//! The cover record is document settings held in the same `cad-db` side-table
//! family as the configuration table, and this slice adds no undo-history lane
//! for it (`cad-history` owns the per-table patch lanes). The command therefore
//! changes one revision and one undo step is not recorded; `UNDO` leaves the
//! cover record as written. The database exposes `RebarCoverPatch` /
//! `apply_rebar_cover_patches` for the future history wiring. Save/reopen and
//! new/close still carry the table through the ordinary snapshot path.

use super::*;

impl Application {
    /// Apply one `COVER <distance> [name]` command.
    pub(crate) fn set_rebar_cover(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::RebarCover(input)) => input,
            _ => return Err(invalid("cover.payload", "COVER takes <distance> [name]")),
        };
        let distance = validate_length("cover.distance", "the cover thickness", input.distance)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("cover.name", name)?,
            None => cad_db::REBAR_COVER_DEFAULT_NAME.to_string(),
        };
        let next = cad_db::RebarCover::new(distance, name)?;
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .rebar_cover();
        if current.as_ref() == Some(&next) {
            return Ok(cover_outcome(
                "cover.updated",
                format!(
                    "COVER: `{}` already holds cover thickness {distance}; nothing was written",
                    next.name
                ),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        std::sync::Arc::make_mut(&mut document.drawing).apply_rebar_cover(
            next.clone(),
            transaction,
            "COVER",
        )?;
        Ok(cover_outcome(
            "cover.updated",
            format!("COVER: `{}` cover thickness set to {distance}", next.name),
        ))
    }
}

fn cover_outcome(code: &str, message: String) -> CommandOutcome {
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
