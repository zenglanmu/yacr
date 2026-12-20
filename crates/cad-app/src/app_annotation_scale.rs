//! `CANNOSCALE`: the drawing's active annotation scale (`$CANNOSCALE`).
//!
//! The drawing header stores one active annotation scale name, resolved
//! against the named scales in `ACAD_SCALELIST` (edited by `SCALELISTEDIT`).
//! This module is the **one** write path:
//!
//! * bare `CANNOSCALE` reports the stored header value (Viewer-legal);
//! * `CANNOSCALE <name>` and `SETVAR CANNOSCALE <name>` both dispatch
//!   [`CommandId::SetAnnotationScale`] with the validated name and reach this
//!   handler;
//! * only a name that already exists in the drawing's scale table is accepted —
//!   an empty or unknown name is refused by the database setter before any
//!   revision, and the table itself is never modified;
//! * one real change raises the revision once with a header-only
//!   [`cad_db::ChangeSet`]; the already stored scale is an authoritative no-op;
//! * there is **no** undo step (`cad-history` has no header annotation-scale
//!   patch kind), reported as `cannoscale.no_history` instead of fabricating a
//!   history entry.
//!
//! The annotative representation itself covers model-space TEXT/MTEXT only;
//! paper-space per-layout scales, `ANNOALLVISIBLE` and `ANNOAUTOSCALE` are not
//! modelled and are named in the diagnostics.

use super::*;
use crate::app_reports_ext::{diagnostic, report_outcome};
use crate::app_utility::document_drawing;

impl Application {
    /// Dispatch one `CANNOSCALE` invocation (report or write).
    pub(crate) fn annotation_scale_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match &command.payload {
            CommandPayload::None => self.annotation_scale_report(command),
            CommandPayload::AnnotationScale(name) => {
                self.set_annotation_scale(session, command, name)
            }
            _ => Err(CadError::InvalidInput(
                "CANNOSCALE takes no payload or one scale name".into(),
            )),
        }
    }

    /// The read-only report: the stored header value (or its absence).
    fn annotation_scale_report(&self, command: &Command) -> CadResult<CommandOutcome> {
        let drawing = document_drawing(self, command)?;
        let rows = match drawing.active_annotation_scale() {
            Some(active) => vec![diagnostic(
                "cannoscale.value",
                format!(
                    "CANNOSCALE = '{}' (paper/drawing factor {}{}); the named scale list is \
                     edited with SCALELISTEDIT",
                    active.name,
                    active.value,
                    if active.named {
                        ", resolved in the scale table"
                    } else {
                        ", NOT in the scale table — annotative rendering falls back to the stored \
                         header value"
                    }
                ),
            )],
            None => vec![diagnostic(
                "cannoscale.unset",
                "CANNOSCALE: this drawing stores no active annotation scale; set one with \
                 `CANNOSCALE <name>` using a scale in the drawing's scale list (SCALELISTEDIT \
                 lists and adds rows)"
                    .into(),
            )],
        };
        Ok(report_outcome(rows))
    }

    /// Write one stored scale name into the drawing header.
    fn set_annotation_scale(
        &mut self,
        session: &SessionState,
        command: &Command,
        name: &str,
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        let document_id = command.document;
        let drawing = document_drawing(self, command)?;
        let mut candidate = drawing.as_ref().clone();
        let changeset = candidate.set_active_annotation_scale(
            name,
            crate::app_drawing::next_transaction_id(),
            "set CANNOSCALE",
        )?;
        let changed = changeset.before != changeset.after;
        let (stored_name, factor) = candidate
            .active_annotation_scale()
            .map(|active| (active.name.clone(), active.value))
            .unwrap_or_else(|| (name.trim().to_string(), 1.0));
        self.workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::Invariant("document disappeared while publishing".into()))?
            .drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(changeset)),
            diagnostics: vec![
                diagnostic(
                    "cannoscale.set",
                    format!(
                        "CANNOSCALE: active annotation scale is now '{stored_name}' (paper/drawing \
                         factor {factor}){}",
                        if changed {
                            ""
                        } else {
                            " (already stored, no change)"
                        }
                    ),
                ),
                diagnostic(
                    "cannoscale.no_history",
                    "CANNOSCALE: the header write is not undoable (cad-history has no header \
                     annotation-scale patch kind). Only model-space annotative TEXT/MTEXT is \
                     scaled by the active scale; paper-space per-layout scales, ANNOALLVISIBLE \
                     and ANNOAUTOSCALE are not modelled"
                        .into(),
                ),
            ],
            measurement: None,
            point_report: None,
        })
    }
}
