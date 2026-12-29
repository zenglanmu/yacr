//! `DUPLICATEVIEW <source> <new>`: copy one saved named view under a new name.
//!
//! The copy is the source row with only its stored name changed: camera,
//! 3D/2D mode, saved 2D camera, work plane, space, plan view range and the
//! session-hidden snapshot are carried over unchanged. The write is one
//! named-view table patch through the same `write_named_view` path `VIEW SAVE`
//! uses: one revision and one undo step. No entity is written, so the reported
//! outcome has no objects; the named-view table is the document content it
//! changes.
//!
//! Every refusal (payload, missing source, unusable new name, a name already
//! taken — including the source itself — and the named-view table cap) happens
//! before the table write, so a refused command leaves the drawing, revision
//! and undo stack untouched. The source is matched by its exact stored name
//! after trimming the input.

use super::*;

use crate::{ArchCommand, CommandPayload};

impl Application {
    /// `DUPLICATEVIEW <source> <new>`.
    pub(crate) fn build_duplicate_view(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::DuplicateView(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "duplicateview.payload",
                    "DUPLICATEVIEW takes <source> <new>",
                ))
            }
        };
        let source = input.source.trim().to_string();
        let (name, planned) = {
            let drawing = self.drawing(command.document)?;
            let Some(original) = drawing
                .named_views()
                .views()
                .find(|view| view.name == source)
                .cloned()
            else {
                return Err(invalid(
                    "duplicateview.source",
                    format!("there is no saved view named `{source}` in this drawing"),
                ));
            };
            let name = duplicate_view_name(&input.name)?;
            // The table compares names case-insensitively, so this also refuses
            // a new name equal to the source's own name.
            if drawing.named_views().resolve(&name).is_some() {
                return Err(invalid(
                    "duplicateview.exists",
                    format!("a named view `{name}` already exists in this drawing"),
                ));
            }
            let mut copy = original;
            copy.name = name.clone();
            let Some(planned) = drawing.plan_save_named_view(copy)? else {
                return Ok(view_outcome(
                    "duplicateview.unchanged",
                    format!("`{name}` already stores this exact view; nothing was written"),
                ));
            };
            (name, planned)
        };
        self.write_named_view(
            command.document,
            planned.patch,
            &format!("DUPLICATEVIEW {name}"),
        )?;
        let count = self.drawing(command.document)?.named_views().len();
        Ok(view_outcome(
            "duplicateview.created",
            format!(
                "DUPLICATEVIEW: created named view `{name}` as a copy of `{source}` ({count} \
                 saved view(s) in the drawing)"
            ),
        ))
    }
}

/// A trimmed, non-empty, bounded, control-character-free new view name.
fn duplicate_view_name(name: &str) -> CadResult<String> {
    let name = checked_view_name(name).map_err(|_| {
        invalid(
            "duplicateview.name",
            "the new view name must be a non-empty view name",
        )
    })?;
    if name.chars().count() > cad_domain::MAX_NAMED_VIEW_NAME_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            "duplicateview.name",
            format!(
                "`{name}` must be at most {} characters without control characters",
                cad_domain::MAX_NAMED_VIEW_NAME_CHARS
            ),
        ));
    }
    Ok(name)
}
