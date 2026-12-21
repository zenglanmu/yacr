//! Wave 5 **attribute and external-reference** handlers for the extended batch.
//!
//! `ATTDISP` reads/sets the session attribute-display mode
//! ([`SessionState::drafting_extras`]). It is a **display setting** (ADR-0055
//! D6): the representation lane reads it when it expands a block reference's
//! values, and the command never writes the drawing, bumps a revision or records
//! an undo step. The bare line toggles `Normal`/`Off`; the typed line sets
//! `NORMAL`, `ON` or `OFF`. `BATTMAN`/`BATTORDER` moved to
//! [`crate::app_drawing::attribute_commands`] when the block-attribute model
//! landed (ADR-0055 M3).
//!
//! `XREF`/`-XREF`/`EXTERNALREFERENCES`/`CLASSICXREF`
//! report the import-time external-reference provenance through
//! `drawing.external_references()` — the database **does** expose that
//! enumeration, so no `xref.not_modeled` fallback is reachable; a drawing with no
//! xrefs reports zero rows rather than inventing any. `XREF`,
//! `EXTERNALREFERENCES` and `CLASSICXREF` are also chrome-local panel selectors
//! in the React UI: they open the one References panel (or the classic panel),
//! which reads the same `cad_status.references` rows. `CLASSICXREF` additionally
//! names the real attach/detach/reload/unload/bind/change-path write commands. The host
//! owns no palette state, so `EXTERNALREFERENCESCLOSE` keeps a named host-side
//! no-op answer (the chrome-local selector closes the panel itself).
//!
//! `-XREF DETACH <name...>`, `-XREF UNLOAD <name...>`, `-XREF RELOAD <name...>`,
//! `-XREF PATH <name> <newpath>` and `-XREF ATTACH <name> <path> [ATTACH|OVERLAY]
//! [SCALE s | SCALE sx sy sz] [ROTATE deg] [INSERT x y [z]]` are the write forms:
//! detach removes a directly attached reference with its cascade, while unload
//! keeps the row, blocks, layers, members and instances and changes the stored
//! status to `unloaded` (the instances stop being displayed) — both in one
//! transaction / one undo step through [`crate::app_xref`] /
//! [`crate::app_xref_reload`]; attach creates a new directly attached (or
//! overlay) reference, its block/layers/members, the xref row and a placement
//! INSERT in one transaction through [`crate::app_xref_attach`]; binding a
//! loaded directly attached reference through `-XREF BIND <name...>` keeps its
//! namespace names (`<prefix>$<n>$...`, incrementing n on a conflict) and
//! removes its row through [`crate::app_xref_bind`]; `-XREF INSERT <name...>`
//! strips the xref name to local names (reusing same-name local objects without
//! incrementing) and removes its row through [`crate::app_xref_insert`]. The
//! reports above stay read-only.

use super::*;
use crate::app_reports_ext::{diagnostic, report_outcome};
use crate::app_utility::{document_drawing, require_none_payload};
use crate::command_payload::AttributeCommand;

impl Application {
    /// Dispatch one Wave 5 attribute/xref token or report.
    pub(crate) fn extended_attrs5(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        match ext {
            ExtendedCommandId::AttDisp => self.attdisp(session, command),
            ExtendedCommandId::XRef => self.xref_report(command, XrefReport::XRef),
            ExtendedCommandId::DashXRef => match &command.payload {
                CommandPayload::None => self.xref_report(command, XrefReport::DashXRef),
                CommandPayload::XrefDetach(names) => self.xref_detach(session, command, names),
                CommandPayload::XrefUnload(names) => self.xref_unload(session, command, names),
                CommandPayload::XrefBind(names) => self.xref_bind(session, command, names),
                CommandPayload::XrefInsert(names) => self.xref_insert(session, command, names),
                CommandPayload::XrefRuntime(payload) => {
                    self.xref_runtime(session, command, payload)
                }
                _ => Err(CadError::InvalidInput(
                    "-XREF takes no payload, or one DETACH/UNLOAD/BIND/INSERT/RELOAD names \
                     payload or PATH pair payload or ATTACH spec payload (-XREF DETACH <name...> \
                     / -XREF UNLOAD <name...> / -XREF BIND <name...> / -XREF INSERT <name...> / \
                     -XREF RELOAD <name...> / -XREF PATH <name> <newpath> / -XREF ATTACH <name> \
                     <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz] [ROTATE deg] [INSERT x y \
                     [z]])"
                        .into(),
                )),
            },
            ExtendedCommandId::ExternalReferences => {
                self.xref_report(command, XrefReport::ExternalReferences)
            }
            ExtendedCommandId::ExternalReferencesClose => self.externalreferences_close(command),
            ExtendedCommandId::ClassicXRef => self.xref_report(command, XrefReport::ClassicXRef),
            other => Err(CadError::Invariant(format!(
                "not a Wave 5 attribute/xref command: {other:?}"
            ))),
        }
    }

    /// `ATTDISP`: set or toggle the session attribute-display mode.
    ///
    /// Session state only. The model exists, so the message no longer claims the
    /// feature is missing; it states that the command is a display setting with
    /// no drawing write, revision or undo step. A typed `AttributeDisplay`
    /// payload sets one of the three modes; the payload-free form toggles
    /// `Normal`/`Off` (there is no in-command prompt).
    fn attdisp(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let mode = match &command.payload {
            CommandPayload::None => session.drafting_extras.toggle_attdisp(),
            CommandPayload::Attribute(AttributeCommand::Display(mode)) => {
                session.drafting_extras.set_attribute_display(*mode)
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "ATTDISP takes no payload, or one AttributeDisplay { mode }".into(),
                ))
            }
        };
        Ok(report_outcome(vec![diagnostic(
            "attdisp.mode",
            format!(
                "ATTDISP: block-attribute display is now {} (session display setting; the model \
                 exists, the representation lane reads this mode, and no drawing row, revision or \
                 history entry was written)",
                mode.as_str()
            ),
        )]))
    }

    /// `XREF` / `-XREF` / `EXTERNALREFERENCES`: read-only xref provenance report.
    ///
    /// `cad-db` stores import-time external-reference metadata and exposes it via
    /// `drawing.external_references()`. This report lists exactly those rows; it
    /// never claims attachment, unload, reload, bind or edit capability, and an
    /// empty map is reported as zero rows.
    fn xref_report(&self, command: &Command, report: XrefReport) -> CadResult<CommandOutcome> {
        require_none_payload(command, report.selector())?;
        let drawing = document_drawing(self, command)?;
        let mut diagnostics = Vec::new();
        let mut count = 0usize;
        for reference in drawing.external_references() {
            count += 1;
            let block = match reference.block {
                Some(block) => format!("block#{}", block.0),
                None => "no-block".to_string(),
            };
            let resolved = reference.resolved_path.as_deref().unwrap_or("<unresolved>");
            let reason = reference
                .reason
                .as_deref()
                .map(|reason| format!(" reason '{reason}'"))
                .unwrap_or_default();
            diagnostics.push(diagnostic(
                report.entry_code(),
                format!(
                    "{}: xref '{}' status {} raw_path '{}' resolved '{}' depth {} overlay {} \
                     {}{}",
                    report.selector(),
                    reference.name,
                    reference.status.as_str(),
                    reference.raw_path,
                    resolved,
                    reference.depth,
                    reference.overlay,
                    block,
                    reason
                ),
            ));
        }
        diagnostics.push(diagnostic(
            report.summary_code(),
            format!(
                "{}: {count} external reference(s) from the drawing's external-reference \
                 table; detaching a directly attached reference is available through \
                 `-XREF DETACH <name...>`, unloading it through `-XREF UNLOAD <name...>`, \
                 reloading it through `-XREF RELOAD <name...>`, changing its path through \
                 `-XREF PATH <name> <newpath>`, attaching a new one through `-XREF ATTACH \
                 <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz] [ROTATE deg] \
                 [INSERT x y [z]]`, and \
                 binding a loaded directly attached one through `-XREF BIND <name...>` into the \
                 xref `<prefix>$n$<name>` namespace (n increments on a name conflict), or \
                 inserting it through `-XREF INSERT <name...>` by stripping the xref name to \
                 local names (same-name local objects are reused, with no incrementing) and \
                 removing the reference row (each one transaction / one undo step); BIND and \
                 INSERT are bounded subsets: nested, unloaded, opaque, dynamic-block, locked, \
                 unresolved-style/linetype and shared-block cases refuse with zero writes",
                report.selector()
            ),
        ));
        if matches!(report, XrefReport::ClassicXRef) {
            diagnostics.push(diagnostic(
                "classicxref.detach_command",
                "CLASSICXREF: detaching a directly attached external reference is available \
                 through `-XREF DETACH <name...>` and unloading it through `-XREF UNLOAD \
                 <name...>`; nested references are refused by name"
                    .into(),
            ));
            diagnostics.push(diagnostic(
                "classicxref.unload_command",
                "CLASSICXREF: `-XREF UNLOAD <name...>` keeps the external-reference row, block \
                 definitions, xref-dependent layers and member entities and hides the \
                 instances; undo restores the previous status and display"
                    .into(),
            ));
            diagnostics.push(diagnostic(
                "classicxref.reload_command",
                "CLASSICXREF: `-XREF RELOAD <name...>` re-reads and re-splices each directly \
                 attached reference (one transaction / one undo step); any failure leaves the \
                 rows and members untouched"
                    .into(),
            ));
            diagnostics.push(diagnostic(
                "classicxref.change_path_command",
                "CLASSICXREF: `-XREF PATH <name> <newpath>` validates, reads and merges the new \
                 path first and only then updates the saved path; a failing path keeps the old \
                 path and content"
                    .into(),
            ));
            diagnostics.push(diagnostic(
                "classicxref.attach_command",
                "CLASSICXREF: `-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE \
                 sx sy sz] [ROTATE deg] [INSERT x y [z]]` reads, parses and merges a new external \
                 reference and writes \
                 its xref row, block, namespaced layers/members and placement INSERT in one \
                 transaction / one undo step; any load or merge failure leaves the drawing \
                 untouched"
                    .into(),
            ));
            diagnostics.push(diagnostic(
                "classicxref.bind_command",
                "CLASSICXREF: `-XREF BIND <name...>` binds a loaded directly attached external \
                 reference into the xref `<prefix>$n$<name>` namespace (n increments on a name \
                 conflict) and `-XREF INSERT <name...>` strips the xref name to local names, \
                 reusing same-name local objects without incrementing and removing the reference \
                 row; each one transaction / one undo step; nested, unloaded, opaque, \
                 dynamic-block, locked and unresolved-style/linetype references refuse with zero \
                 writes"
                    .into(),
            ));
        }
        Ok(report_outcome(diagnostics))
    }

    /// `EXTERNALREFERENCESCLOSE`: host-side named no-op.
    ///
    /// The References panel is a chrome-local surface (`EXTERNALREFERENCES`,
    /// `XREF` and `RESOURCES` open it); the host keeps no palette state, so the
    /// router answer records the no-op and changes nothing. The UI selector
    /// closes the panel before any router line is sent.
    fn externalreferences_close(&self, command: &Command) -> CadResult<CommandOutcome> {
        require_none_payload(command, "EXTERNALREFERENCESCLOSE")?;
        let _drawing = document_drawing(self, command)?;
        Ok(report_outcome(vec![diagnostic(
            "externalreferences.close",
            "EXTERNALREFERENCESCLOSE: the References panel is a chrome-local surface and the host \
             holds no palette state; the drawing is unchanged"
                .into(),
        )]))
    }
}

/// Which external-reference report is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum XrefReport {
    /// `XREF`: `xref.entry` / `xref.summary`.
    XRef,
    /// `-XREF`: `-xref.entry` / `-xref.summary`.
    DashXRef,
    /// `EXTERNALREFERENCES`: `externalreferences.entry` / `.summary` (the UI
    /// word is a chrome-local selector that opens the References panel).
    ExternalReferences,
    /// `CLASSICXREF`: `classicxref.entry` / `.summary` plus explicit
    /// attach/detach/reload refusals; the UI panel is a chrome surface.
    ClassicXRef,
}

impl XrefReport {
    fn selector(self) -> &'static str {
        match self {
            Self::XRef => "XREF",
            Self::DashXRef => "-XREF",
            Self::ExternalReferences => "EXTERNALREFERENCES",
            Self::ClassicXRef => "CLASSICXREF",
        }
    }

    fn entry_code(self) -> &'static str {
        match self {
            Self::XRef => "xref.entry",
            Self::DashXRef => "-xref.entry",
            Self::ExternalReferences => "externalreferences.entry",
            Self::ClassicXRef => "classicxref.entry",
        }
    }

    fn summary_code(self) -> &'static str {
        match self {
            Self::XRef => "xref.summary",
            Self::DashXRef => "-xref.summary",
            Self::ExternalReferences => "externalreferences.summary",
            Self::ClassicXRef => "classicxref.summary",
        }
    }
}
