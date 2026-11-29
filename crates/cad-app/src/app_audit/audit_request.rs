#![allow(unused_imports, unused_macros)]
use super::*;

/// The answers of the AUDIT prompt(s).
///
/// `fix` is `Fix any errors detected? [Yes/No]`; the default is **No**.
/// `auditctl_log` asks for the AutoCAD `AUDITCTL` `.adt` log, which is host file
/// I/O and therefore a named refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AuditRequest {
    /// `Yes` = attempt the provable repairs; `No` (default) = detect only.
    pub fix: bool,
    /// `AUDITCTL=1`: request the `.adt` log (refused by name).
    pub auditctl_log: bool,
}
impl Application {
    pub(crate) fn audit_drawing(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = audit_request(command)?;
        if request.auditctl_log {
            return Err(CadError::Unsupported(
                "audit.auditctl_log: the AUDITCTL .adt audit log is host file I/O; this command \
                 layer has no file handle for it"
                    .into(),
            ));
        }
        if request.fix {
            if session.app_mode() == AppMode::Viewer {
                return Err(CadError::PermissionDenied);
            }
            return self.audit_and_repair(session, command);
        }
        self.audit_report_only(session, command)
    }

    /// `Fix = No`: the byte-compatible detect-only report.
    fn audit_report_only(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let document = self.audit_document(command)?;
        let database = document.drawing.as_ref();
        let mut checked = 0usize;
        let mut invalid = 0usize;
        let mut diagnostics = Vec::new();
        let mut error_entities: Vec<EntityId> = Vec::new();
        for entity in database.entities() {
            checked += 1;
            if let Err(error) = validate_entity(database, entity.id, entity) {
                invalid += 1;
                error_entities.push(entity.id);
                // The report is ASCII-only on purpose: `CadError`'s Debug form can
                // carry arbitrary stored strings (layer names etc.), so every
                // non-ASCII character is replaced instead of passed through.
                diagnostics.push(Diagnostic {
                    object: Some(entity.object.id),
                    code: "audit.invalid_entity".into(),
                    message: format!(
                        "entity {}: {}",
                        entity.id.0,
                        ascii_safe(&format!("{error:?}"))
                    ),
                });
            }
        }
        if invalid == 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "audit.clean".into(),
                message: format!(
                    "AUDIT: {checked} entities checked; no invalid entity found; no repair performed"
                ),
            });
        } else {
            // The summary leads; the per-entity findings follow in draw order.
            diagnostics.insert(
                0,
                Diagnostic {
                    object: None,
                    code: "audit.summary".into(),
                    message: format!(
                        "AUDIT: {checked} entities checked; {invalid} invalid; no repair performed"
                    ),
                },
            );
        }
        self.publish_error_selection(session, command.document, &error_entities);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `Fix = Yes`: the sectioned report plus the provable repairs.
    fn audit_and_repair(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let document = self.audit_document(command)?;
        let database = document.drawing.as_ref();
        let mut diagnostics = Vec::new();
        let mut errors = 0usize;

        // --- header variables -------------------------------------------------
        let header_findings = header_findings(database);
        diagnostics.push(Diagnostic {
            object: None,
            code: "audit.header".into(),
            message: if header_findings.is_empty() {
                "AUDIT: header variables: 3 checked; no invalid value".to_string()
            } else {
                format!(
                    "AUDIT: header variables: 3 checked; {} invalid",
                    header_findings.len()
                )
            },
        });
        for finding in &header_findings {
            errors += 1;
            diagnostics.push(Diagnostic {
                object: None,
                code: "audit.invalid_header".into(),
                message: finding.clone(),
            });
        }

        // --- block definitions ------------------------------------------------
        let block_findings = block_findings(database);
        let block_count = database.blocks().count();
        diagnostics.push(Diagnostic {
            object: None,
            code: "audit.blocks".into(),
            message: if block_findings.is_empty() {
                format!("AUDIT: {block_count} block definition(s) checked; no invalid definition")
            } else {
                format!(
                    "AUDIT: {block_count} block definition(s) checked; {} invalid",
                    block_findings.len()
                )
            },
        });
        for finding in &block_findings {
            errors += 1;
            diagnostics.push(Diagnostic {
                object: None,
                code: "audit.invalid_block".into(),
                message: finding.clone(),
            });
        }

        // --- object passes ----------------------------------------------------
        let mut checked = 0usize;
        let mut pass1: Vec<(EntityId, String)> = Vec::new();
        let mut pass2: Vec<(EntityId, String)> = Vec::new();
        let mut planned: Vec<(EntityId, DbEntity, Vec<String>)> = Vec::new();
        for entity in database.entities() {
            checked += 1;
            if let Some(error) = reference_error(database, entity.id, entity) {
                pass1.push((entity.id, format!("{error:?}")));
            }
            if let Err(error) = validate_geometry(&entity.geometry) {
                pass2.push((entity.id, format!("{error:?}")));
            }
            if let Some(repair) = planned_repair(database, entity) {
                planned.push(repair);
            }
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "audit.pass1".into(),
            message: format!(
                "AUDIT: object pass 1 (references): {checked} entities checked; {} invalid",
                pass1.len()
            ),
        });
        for (id, text) in &pass1 {
            errors += 1;
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "audit.invalid_entity".into(),
                message: format!("entity {}: {}", id.0, ascii_safe(text)),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "audit.pass2".into(),
            message: format!(
                "AUDIT: object pass 2 (geometry): {checked} entities checked; {} invalid",
                pass2.len()
            ),
        });
        for (id, text) in &pass2 {
            errors += 1;
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "audit.invalid_entity".into(),
                message: format!("entity {}: {}", id.0, ascii_safe(text)),
            });
        }

        // --- repairs ----------------------------------------------------------
        //
        // Only a normalization that the *validator then accepts* is written, so
        // "provably repairable" is checked by the authority itself rather than
        // by a second, drifting rule set. The write is one transaction. It is
        // deliberately **not** placed on the undo stack: undo restores the
        // previous row through the same validated write path, and that row is by
        // definition still invalid, so the undo step could never apply. See the
        // module docs.
        let repaired = planned.len();
        let mut changes = None;
        if !planned.is_empty() {
            let mut candidate = (*database).clone();
            let transaction = next_transaction_id();
            let change_set = {
                let mut staged =
                    candidate.begin_drawing_transaction("audit repair", transaction)?;
                for (_, fixed, _) in &planned {
                    staged.update_entity(fixed.clone())?;
                }
                staged.commit()?
            };
            let document = self
                .workspace
                .documents
                .get_mut(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            document.drawing = std::sync::Arc::new(candidate);
            changes = Some(std::sync::Arc::new(change_set));
        }
        for (id, _, actions) in &planned {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "audit.repaired".into(),
                message: format!("entity {}: {}", id.0, actions.join("; ")),
            });
        }
        if repaired > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "audit.repairs_not_undoable".into(),
                message: "AUDIT: repairs are applied atomically but are not placed on the undo \
                          stack; undo would have to restore a row the write validator rejects"
                    .into(),
            });
        }

        // --- Previous-selection mapping --------------------------------------
        let mut error_entities: Vec<EntityId> = pass1.iter().map(|(id, _)| *id).collect();
        error_entities.extend(pass2.iter().map(|(id, _)| *id));
        error_entities.sort_by_key(|id| id.0);
        error_entities.dedup();
        self.publish_error_selection(session, command.document, &error_entities);

        diagnostics.push(Diagnostic {
            object: None,
            code: "audit.total".into(),
            message: format!("Total errors found {errors} fixed {repaired}"),
        });
        Ok(CommandOutcome {
            objects: planned.iter().map(|(id, _, _)| ObjectId(id.0)).collect(),
            changes,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    fn audit_document(&self, command: &Command) -> CadResult<&crate::Document> {
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        if document.id != command.document {
            return Err(CadError::StaleResult);
        }
        Ok(document)
    }

    /// The mapped `Previous` selection set: the still-existing error objects of
    /// the active space. An empty set leaves the session selection untouched.
    fn publish_error_selection(
        &self,
        session: &mut SessionState,
        document: cad_domain::DocumentId,
        error_entities: &[EntityId],
    ) {
        let Some(document_ref) = self.workspace.documents.get(&document) else {
            return;
        };
        let mut set = SelectionSet::new();
        for id in error_entities {
            let Some(entity) = document_ref.drawing.entity(*id) else {
                continue;
            };
            if entity.space != session.active_space {
                continue;
            }
            set.insert(SelectionRef {
                document,
                entity: *id,
                instance: InstancePath::default(),
                sub_element: None,
            });
        }
        if !set.is_empty() {
            session.selection = set;
            session.begin_selecting();
        }
    }
}
/// Read the typed answers; `None` is the documented default **No**.
pub(crate) fn audit_request(command: &Command) -> CadResult<AuditRequest> {
    match &command.payload {
        CommandPayload::None => Ok(AuditRequest::default()),
        CommandPayload::SelectionTool(payload) => match payload.as_ref() {
            SelectionToolPayload::Audit(request) => Ok(*request),
            _ => Err(CadError::InvalidInput("AUDIT needs no payload".into())),
        },
        _ => Err(CadError::InvalidInput("AUDIT needs no payload".into())),
    }
}
/// The normalizations this build can prove: the repaired row is accepted by
/// `cad_db::validate_entity`, which is the authority (no second catalogue).
///
/// Two classes are written:
///
/// * an `ObjectId`/`EntityId` disagreement is normalized to the documented
///   shared value (the importer allocates both from one counter);
/// * a `TEXT`/`MTEXT` run whose stored wrap width is non-finite or `<= 0` gets
///   `wrap_width: None` (the documented "no wrap" form).
///
/// Everything else the validator rejects — degenerate geometry, a missing
/// layer/layout/block — has no canonical fixed value here and is reported only.
pub(crate) fn planned_repair(
    database: &DrawingDatabase,
    entity: &DbEntity,
) -> Option<(EntityId, DbEntity, Vec<String>)> {
    let mut fixed = entity.clone();
    let mut actions: Vec<String> = Vec::new();
    if fixed.object.id.0 != fixed.id.0 {
        fixed.object.id = ObjectId(fixed.id.0);
        actions.push(format!("normalized object id to {}", fixed.id.0));
    }
    if let cad_domain::SemanticGeometry::Text { wrap_width, .. } = &mut fixed.geometry {
        if let Some(width) = *wrap_width {
            if !width.is_finite() || width <= 0.0 {
                *wrap_width = None;
                actions.push("cleared the invalid text wrap width".to_string());
            }
        }
    }
    if actions.is_empty() {
        return None;
    }
    // The validator is the proof of repairability.
    validate_entity(database, fixed.id, &fixed).ok()?;
    Some((entity.id, fixed, actions))
}
