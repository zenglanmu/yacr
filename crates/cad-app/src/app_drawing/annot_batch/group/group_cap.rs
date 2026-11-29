#![allow(unused_imports, unused_macros)]
use super::*;

/// Most user groups a document may carry through the commands.
///
/// This is a command-layer bound (the format itself has no such limit, so a
/// DXF-imported drawing is never truncated). Creating one more is a named
/// refusal, never a silent drop of an older group.
pub(crate) const GROUP_CAP: usize = crate::ENTITY_GROUP_CAP;
/// One group line as reported by `GROUP LIST`.
pub(crate) fn group_report(group: &GroupRow, code: &str) -> Diagnostic {
    Diagnostic {
        object: None,
        code: code.into(),
        message: format!(
            "GROUP {}: {} member(s) (persisted in tables/groups.json; exported as AcDbGroup)",
            group.name,
            group.members.len()
        ),
    }
}
/// A direct-call group name guard (the typed grammar already enforces it).
pub(crate) fn valid_group_name(name: &str) -> bool {
    !name.trim().is_empty()
}
impl Application {
    /// Apply one group batch as one revision and record it as one undo step.
    ///
    /// The candidate is published only after [`cad_db::DrawingDatabase::apply_group_changes`]
    /// accepted the whole batch, so a refused edit leaves the open document, its
    /// revision and history untouched.
    pub(crate) fn commit_group_change(
        &mut self,
        document_id: DocumentId,
        drawing: &DrawingDatabase,
        label: &str,
        patches: Vec<GroupPatch>,
    ) -> CadResult<cad_db::ChangeSet> {
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let changes = candidate.apply_group_changes(label, transaction, &patches)?;
        if changes.after == changes.before {
            return Err(CadError::Invariant(format!(
                "{label}: the group batch produced no revision"
            )));
        }
        let record = DrawingUndoRecord {
            transaction: changes.transaction,
            label: label.to_string(),
            patches: Vec::new(),
            block_patches: Vec::new(),
            layer_patches: Vec::new(),
            layout_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            merge_key: None,
        };
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        self.history
            .entry(document_id)
            .or_default()
            .record_drawing_with_groups(record, patches)?;
        document.drawing = std::sync::Arc::new(candidate);
        Ok(changes)
    }

    /// `GROUP` / `GROUP CREATE|LIST|DELETE <name>`.
    pub(crate) fn group_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match &command.payload {
            CommandPayload::Annotation(payload) => match payload.as_ref() {
                AnnotationBatchPayload::Group(request) => Some(request.clone()),
                _ => {
                    return Err(invalid(
                        "group.payload",
                        "GROUP takes CREATE <name>, LIST or DELETE <name>",
                    ))
                }
            },
            // A bare `GROUP` reports the stored names (AutoCAD's default
            // `GROUP` prompt is a dialog; this build's default is the report).
            CommandPayload::None => None,
            _ => {
                return Err(invalid(
                    "group.payload",
                    "GROUP takes CREATE <name>, LIST or DELETE <name>",
                ))
            }
        };
        let drawing = drawing_of(self, command)?;
        match request {
            // Bare `GROUP` and `GROUP LIST` are the same read-only report.
            None | Some(GroupCommand::List) => {
                let mut diagnostics: Vec<Diagnostic> = drawing
                    .groups()
                    .map(|group| group_report(group, "group.entry"))
                    .collect();
                if diagnostics.is_empty() {
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "group.empty".into(),
                        message: "GROUP: the drawing stores no group".into(),
                    });
                }
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "group.list".into(),
                    message: format!(
                        "GROUP: {} of {} group(s) (persisted in tables/groups.json)",
                        drawing.groups().count(),
                        GROUP_CAP
                    ),
                });
                Ok(report_outcome(diagnostics))
            }
            Some(GroupCommand::Create(name)) => {
                if !valid_group_name(&name) {
                    return Err(invalid(
                        "group.invalid_name",
                        format!("'{name}' is not a valid group name"),
                    ));
                }
                if drawing.group_name_taken(&name) {
                    return Err(invalid(
                        "group.duplicate",
                        format!(
                            "a group named '{name}' already exists (names are unique \
                             case-insensitively)"
                        ),
                    ));
                }
                if drawing.groups().count() >= GROUP_CAP {
                    return Err(invalid(
                        "group.cap",
                        format!(
                            "the drawing holds {GROUP_CAP} groups; delete a group before \
                             creating another"
                        ),
                    ));
                }
                if session.selection.is_empty() {
                    return Err(invalid(
                        "group.selection_required",
                        "GROUP CREATE captures the current selection; nothing is selected",
                    ));
                }
                let members = validate_refs(&drawing, command, session.selection.refs(), "group")?;
                let entity_ids: Vec<cad_domain::EntityId> =
                    members.iter().map(|member| member.entity).collect();
                let count = entity_ids.len();
                let seq = drawing.next_group_seq();
                let row = GroupRow::new(seq, name.as_str(), entity_ids);
                let label = format!("group create {name}");
                let changes = self.commit_group_change(
                    command.document,
                    &drawing,
                    &label,
                    vec![GroupPatch {
                        seq,
                        before: None,
                        after: Some(row),
                    }],
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(std::sync::Arc::new(changes)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "group.created".into(),
                        message: format!(
                            "GROUP CREATE: captured {count} member(s) under '{name}' \
                             (persisted; one transaction, one undo step)"
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            Some(GroupCommand::Delete(name)) => {
                let group = drawing.group_by_name(&name).ok_or_else(|| {
                    invalid(
                        "group.unknown",
                        format!("no group named '{name}' exists in this drawing"),
                    )
                })?;
                let seq = group.seq;
                let row = group.clone();
                let label = format!("group delete {}", row.name);
                let changes = self.commit_group_change(
                    command.document,
                    &drawing,
                    &label,
                    vec![GroupPatch {
                        seq,
                        before: Some(row),
                        after: None,
                    }],
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(std::sync::Arc::new(changes)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "group.deleted".into(),
                        message: format!(
                            "GROUP DELETE: removed the group '{name}'; every entity is retained \
                             (one transaction, one undo step)"
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
        }
    }

    /// `UNGROUP <name>`: drop one group, keep every entity.
    pub(crate) fn ungroup_command(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let name = match &command.payload {
            CommandPayload::Annotation(payload) => match payload.as_ref() {
                AnnotationBatchPayload::Ungroup(name) => name.clone(),
                _ => return Err(invalid("ungroup.payload", "UNGROUP takes one group name")),
            },
            CommandPayload::None => {
                return Err(invalid(
                    "ungroup.needs_name",
                    "UNGROUP needs a group name (`UNGROUP <name>`)",
                ))
            }
            _ => return Err(invalid("ungroup.payload", "UNGROUP takes one group name")),
        };
        let drawing = drawing_of(self, command)?;
        let group = drawing.group_by_name(&name).ok_or_else(|| {
            invalid(
                "ungroup.unknown",
                format!("no group named '{name}' exists in this drawing"),
            )
        })?;
        let seq = group.seq;
        let row = group.clone();
        let label = format!("ungroup {}", row.name);
        let changes = self.commit_group_change(
            command.document,
            &drawing,
            &label,
            vec![GroupPatch {
                seq,
                before: Some(row),
                after: None,
            }],
        )?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(std::sync::Arc::new(changes)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "ungroup.removed".into(),
                message: format!(
                    "UNGROUP: removed the group '{name}'; every entity is retained \
                     (one transaction, one undo step)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
