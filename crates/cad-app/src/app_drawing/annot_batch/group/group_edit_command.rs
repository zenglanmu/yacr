#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GROUPEDIT <name> ADD|REMOVE|RENAME <arg>`.
    pub(crate) fn group_edit_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match &command.payload {
            CommandPayload::Annotation(payload) => match payload.as_ref() {
                AnnotationBatchPayload::GroupEdit(request) => request.clone(),
                _ => {
                    return Err(invalid(
                        "groupedit.payload",
                        "GROUPEDIT takes ADD, REMOVE or RENAME",
                    ))
                }
            },
            CommandPayload::None => {
                return Err(invalid(
                    "groupedit.needs_argument",
                    "GROUPEDIT needs `<name> ADD|REMOVE|RENAME <arg>`",
                ))
            }
            _ => {
                return Err(invalid(
                    "groupedit.payload",
                    "GROUPEDIT takes ADD, REMOVE or RENAME",
                ))
            }
        };
        let drawing = drawing_of(self, command)?;
        match request {
            GroupEditCommand::Add { name, entities } => {
                let group = drawing.group_by_name(&name).ok_or_else(|| {
                    invalid(
                        "groupedit.unknown",
                        format!("no group named '{name}' exists in this drawing"),
                    )
                })?;
                let before = group.clone();
                let members = self.group_edit_members(session, command, &drawing, &entities)?;
                let mut after = before.clone();
                let mut added = 0usize;
                for member in members {
                    if !after.members.contains(&member.entity) {
                        after.members.push(member.entity);
                        added += 1;
                    }
                }
                if added == 0 {
                    return Ok(unchanged(
                        "groupedit.unchanged",
                        format!(
                            "GROUPEDIT ADD: every requested entity is already a member of \
                             '{name}' (no document change)"
                        ),
                    ));
                }
                let label = format!("groupedit add {name}");
                let changes = self.commit_group_change(
                    command.document,
                    &drawing,
                    &label,
                    vec![GroupPatch {
                        seq: before.seq,
                        before: Some(before),
                        after: Some(after),
                    }],
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(std::sync::Arc::new(changes)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "groupedit.added".into(),
                        message: format!(
                            "GROUPEDIT ADD: added {added} member(s) to '{name}' (one \
                             transaction, one undo step)"
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            GroupEditCommand::Remove { name, entities } => {
                let group = drawing.group_by_name(&name).ok_or_else(|| {
                    invalid(
                        "groupedit.unknown",
                        format!("no group named '{name}' exists in this drawing"),
                    )
                })?;
                let before = group.clone();
                let members = self.group_edit_members(session, command, &drawing, &entities)?;
                let drop_ids: std::collections::BTreeSet<cad_domain::EntityId> =
                    members.iter().map(|member| member.entity).collect();
                let mut after = before.clone();
                let original = after.members.len();
                after.members.retain(|member| !drop_ids.contains(member));
                let removed = original - after.members.len();
                if removed == 0 {
                    return Ok(unchanged(
                        "groupedit.unchanged",
                        format!(
                            "GROUPEDIT REMOVE: none of the requested entities is a member of \
                             '{name}' (no document change)"
                        ),
                    ));
                }
                let label = format!("groupedit remove {name}");
                let changes = self.commit_group_change(
                    command.document,
                    &drawing,
                    &label,
                    vec![GroupPatch {
                        seq: before.seq,
                        before: Some(before),
                        after: Some(after),
                    }],
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(std::sync::Arc::new(changes)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "groupedit.removed".into(),
                        message: format!(
                            "GROUPEDIT REMOVE: removed {removed} member(s) from '{name}'; the \
                             entities are retained (one transaction, one undo step)"
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            GroupEditCommand::Rename { name, new_name } => {
                let group = drawing.group_by_name(&name).ok_or_else(|| {
                    invalid(
                        "groupedit.unknown",
                        format!("no group named '{name}' exists in this drawing"),
                    )
                })?;
                if !valid_group_name(&new_name) {
                    return Err(invalid(
                        "groupedit.invalid_name",
                        format!("'{new_name}' is not a valid group name"),
                    ));
                }
                if drawing.group_name_taken(&new_name)
                    && !new_name.trim().eq_ignore_ascii_case(group.name.trim())
                {
                    return Err(invalid(
                        "groupedit.rename_duplicate",
                        format!("a group named '{new_name}' already exists"),
                    ));
                }
                if group.name.trim() == new_name.trim() {
                    return Ok(unchanged(
                        "groupedit.unchanged",
                        format!("GROUPEDIT RENAME: '{name}' already has that name"),
                    ));
                }
                let before = group.clone();
                let mut after = before.clone();
                after.name = new_name.trim().to_string();
                let label = format!("groupedit rename {name}");
                let changes = self.commit_group_change(
                    command.document,
                    &drawing,
                    &label,
                    vec![GroupPatch {
                        seq: before.seq,
                        before: Some(before),
                        after: Some(after),
                    }],
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(std::sync::Arc::new(changes)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "groupedit.renamed".into(),
                        message: format!(
                            "GROUPEDIT RENAME: renamed '{name}' to '{new_name}'; membership is \
                             unchanged (one transaction, one undo step)"
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
        }
    }

    /// The member refs of an `ADD`/`REMOVE`: current selection, or typed ids.
    fn group_edit_members(
        &self,
        session: &SessionState,
        command: &Command,
        drawing: &DrawingDatabase,
        entities: &[u128],
    ) -> CadResult<Vec<SelectionRef>> {
        if !session.selection.is_empty() {
            return validate_refs(drawing, command, session.selection.refs(), "groupedit");
        }
        if entities.is_empty() {
            return Err(invalid(
                "groupedit.selection_required",
                "GROUPEDIT ADD/REMOVE needs a non-empty selection or a typed entity id list",
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut refs = Vec::with_capacity(entities.len());
        for id in entities {
            if *id == 0 {
                return Err(invalid(
                    "groupedit.invalid_entity",
                    "entity id 0 is not a valid entity",
                ));
            }
            if !seen.insert(*id) {
                return Err(invalid(
                    "groupedit.invalid_entity",
                    format!("entity id {id} is listed twice"),
                ));
            }
            let entity = drawing.entity(EntityId(*id)).ok_or_else(|| {
                invalid(
                    "groupedit.stale_ref",
                    format!("entity {id} does not exist in this drawing"),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "groupedit.stale_ref",
                    format!(
                        "entity {id} is not a model-space entity; groups store model-space refs \
                         only"
                    ),
                ));
            }
            refs.push(SelectionRef {
                document: command.document,
                entity: EntityId(*id),
                instance: InstancePath::default(),
                sub_element: None,
            });
        }
        Ok(refs)
    }
}
