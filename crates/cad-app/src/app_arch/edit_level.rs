
impl Application {
    /// `LEVELEDIT <name> ELEVATION <value>` / `NAME <new-name>` / `DELETE`.
    pub(crate) fn edit_level(
        &mut self,
        _session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input =
            match &command.payload {
                CommandPayload::Architecture(ArchCommand::LevelEdit(input)) => input.clone(),
                _ => return Err(invalid(
                    "leveledit.payload",
                    "LEVELEDIT takes <name> ELEVATION <value>, <name> NAME <new-name> or <name> \
                     DELETE",
                )),
            };
        let document_id = command.document;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();

        let requested = match &input {
            LevelEditInput::Elevation { name, .. }
            | LevelEditInput::Rename { name, .. }
            | LevelEditInput::Delete { name } => name.trim(),
        };
        let mut matches: Vec<(EntityId, BimElement)> = candidate
            .bim_elements()
            .iter()
            .filter(|(_, element)| element.category.as_deref() == Some("level"))
            .filter(|(_, element)| {
                element
                    .pset_text(LEVEL_PSET, NAME)
                    .is_some_and(|stored| stored.eq_ignore_ascii_case(requested))
            })
            .map(|(id, element)| (*id, element.clone()))
            .collect();
        if matches.is_empty() {
            return Err(invalid(
                "leveledit.unknown",
                format!("there is no level named `{requested}`"),
            ));
        }
        if matches.len() > 1 {
            return Err(invalid(
                "leveledit.ambiguous",
                format!(
                    "{} levels match `{requested}`; rename or delete the duplicate first",
                    matches.len()
                ),
            ));
        }
        let (line_id, old_element) = matches.remove(0);
        let old_line = candidate
            .entity(line_id)
            .cloned()
            .ok_or_else(|| invalid("leveledit.line_missing", "the level datum entity is gone"))?;
        let old_z = old_element
            .pset_real(LEVEL_PSET, ELEVATION)
            .ok_or_else(|| {
                invalid(
                    "leveledit.data_missing",
                    "the level has no Level Data.Elevation property",
                )
            })?;
        let old_name = old_element
            .pset_text(LEVEL_PSET, NAME)
            .ok_or_else(|| {
                invalid(
                    "leveledit.data_missing",
                    "the level has no Level Data.Name property",
                )
            })?
            .to_string();
        let old_label_content = format!("{old_name} @ {old_z}");
        let labels: Vec<DbEntity> = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .filter(|entity| {
                matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == &old_label_content)
            })
            .cloned()
            .collect();
        let old_label = match labels.len() {
            0 => {
                return Err(invalid(
                    "leveledit.label_missing",
                    format!(
                        "the label `{old_label_content}` was not found (was it edited by hand?)"
                    ),
                ))
            }
            1 => labels.into_iter().next().expect("length checked"),
            count => {
                return Err(invalid(
                    "leveledit.label_ambiguous",
                    format!("{count} TEXT rows carry `{old_label_content}`"),
                ))
            }
        };

        let level_key = line_id.0.to_string();
        let associated = associated_elements(&candidate, line_id, &level_key);
        let associated_count = associated.len();

        match &input {
            LevelEditInput::Elevation { elevation, .. } => {
                let z = validate_elevation(*elevation)?;
                let delta = z - old_z;
                let mut new_line = old_line.clone();
                let SemanticGeometry::Line { start, end } = &mut new_line.geometry else {
                    return Err(invalid("leveledit.line", "the level datum is not a LINE"));
                };
                start.z = z;
                end.z = z;
                let mut new_label = old_label.clone();
                let SemanticGeometry::Text { text, position, .. } = &mut new_label.geometry else {
                    return Err(invalid("leveledit.label", "the level label is not a TEXT"));
                };
                position.z = z;
                *text = format!("{old_name} @ {z}");
                let mut new_element = old_element.clone();
                set_pset_real(&mut new_element, LEVEL_PSET, ELEVATION, z)?;

                let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> =
                    vec![(line_id, Some(new_line)), (old_label.id, Some(new_label))];
                let mut bim_changes: Vec<(EntityId, Option<BimElement>)> =
                    vec![(line_id, Some(new_element))];
                let mut old_entities: Vec<(EntityId, DbEntity)> =
                    vec![(line_id, old_line), (old_label.id, old_label)];
                let mut old_elements: Vec<(EntityId, BimElement)> = vec![(line_id, old_element)];
                let mut seen: HashSet<EntityId> = old_entities.iter().map(|(id, _)| *id).collect();
                let mut rooms = Vec::new();
                for (id, old_entity, old_element) in associated {
                    let mut entity = old_entity.clone();
                    super::translate::translate_z(&mut entity.geometry, delta)?;
                    let mut element = old_element.clone();
                    update_absolute_z(&mut element, delta)?;
                    if element.category.as_deref() == Some("room") {
                        rooms.push(element.clone());
                    }
                    entity_changes.push((id, Some(entity)));
                    bim_changes.push((id, Some(element)));
                    old_entities.push((id, old_entity));
                    old_elements.push((id, old_element));
                    seen.insert(id);
                }
                // The room label is a plain TEXT beside the boundary, not a BIM
                // row. Move the exact generated label when it is still there.
                for room in &rooms {
                    for mut label in room_labels(&candidate, room) {
                        if !seen.insert(label.id) {
                            continue;
                        }
                        super::translate::translate_z(&mut label.geometry, delta)?;
                        entity_changes.push((label.id, Some(label.clone())));
                        old_entities.push((label.id, label));
                    }
                }
                let transaction = crate::app_drawing::next_transaction_id();
                let change_set = candidate.apply_entity_changes_with_bim(
                    "LEVELEDIT",
                    transaction,
                    entity_changes,
                    &bim_changes,
                )?;
                let patches = old_entities
                    .into_iter()
                    .map(|(id, old)| {
                        let after = candidate.entity(id).cloned().unwrap_or_else(|| old.clone());
                        drawing_patch(id, Some(old), Some(after))
                    })
                    .collect();
                let bim_patches = old_elements
                    .into_iter()
                    .map(|(id, before)| BimPatch {
                        id,
                        before: Some(before),
                        after: candidate.bim_element(id).cloned(),
                    })
                    .collect();
                let objects = std::iter::once(line_id)
                    .chain(associated_ids(&candidate, &level_key))
                    .map(|id| ObjectId(id.0))
                    .collect();
                self.publish_candidate_with_bim(
                    document_id,
                    candidate,
                    DrawingUndoRecord {
                        transaction: change_set.transaction,
                        label: "LEVELEDIT".into(),
                        patches,
                        block_patches: Vec::new(),
                        layer_patches: Vec::new(),
                        style_patches: Vec::new(),
                        dim_style_patches: Vec::new(),
                        mleader_style_patches: Vec::new(),
                        layout_patches: Vec::new(),
                        merge_key: None,
                    },
                    bim_patches,
                )?;
                Ok(CommandOutcome {
                    objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: Some(ObjectId(line_id.0)),
                        code: "leveledit.moved".into(),
                        message: format!(
                            "LEVELEDIT: moved `{old_name}` to elevation {z} and {} associated \
                             row(s)",
                            associated_count
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LevelEditInput::Rename { new_name, .. } => {
                let new_name = validate_name("leveledit.name", new_name)?;
                if candidate.bim_elements().iter().any(|(id, element)| {
                    *id != line_id
                        && element.category.as_deref() == Some("level")
                        && element
                            .pset_text(LEVEL_PSET, NAME)
                            .is_some_and(|stored| stored.eq_ignore_ascii_case(&new_name))
                }) {
                    return Err(invalid(
                        "leveledit.name_taken",
                        format!("another level is already named `{new_name}`"),
                    ));
                }
                let mut new_label = old_label.clone();
                let SemanticGeometry::Text { text, .. } = &mut new_label.geometry else {
                    return Err(invalid("leveledit.label", "the level label is not a TEXT"));
                };
                *text = format!("{new_name} @ {old_z}");
                let mut new_element = old_element.clone();
                set_pset_text(&mut new_element, LEVEL_PSET, NAME, &new_name)?;
                new_element.name = Some(new_name.clone());
                let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = vec![
                    (line_id, Some(old_line.clone())),
                    (old_label.id, Some(new_label.clone())),
                ];
                let mut bim_changes: Vec<(EntityId, Option<BimElement>)> =
                    vec![(line_id, Some(new_element))];
                let mut old_entities: Vec<(EntityId, DbEntity)> =
                    vec![(line_id, old_line), (old_label.id, old_label)];
                let mut old_elements: Vec<(EntityId, BimElement)> = vec![(line_id, old_element)];
                let mut changed = vec![line_id];
                for (id, old_entity, old_element) in associated {
                    if old_element.pset_text("Level", "Name").is_none() {
                        continue;
                    }
                    let mut element = old_element.clone();
                    set_pset_text(&mut element, "Level", "Name", &new_name)?;
                    // The entity row is unchanged, but the mixed undo step pairs
                    // every BIM patch with its entity row; keep a no-op patch.
                    entity_changes.push((id, Some(old_entity.clone())));
                    bim_changes.push((id, Some(element)));
                    old_entities.push((id, old_entity));
                    old_elements.push((id, old_element));
                    changed.push(id);
                }
                let transaction = crate::app_drawing::next_transaction_id();
                let change_set = candidate.apply_entity_changes_with_bim(
                    "LEVELEDIT",
                    transaction,
                    entity_changes,
                    &bim_changes,
                )?;
                let patches = old_entities
                    .into_iter()
                    .map(|(id, old)| {
                        let after = candidate.entity(id).cloned().unwrap_or_else(|| old.clone());
                        drawing_patch(id, Some(old), Some(after))
                    })
                    .collect();
                let conformed = old_elements
                    .into_iter()
                    .map(|(id, before)| BimPatch {
                        id,
                        before: Some(before),
                        after: candidate.bim_element(id).cloned(),
                    })
                    .collect();
                let objects = std::iter::once(line_id)
                    .chain(changed.into_iter().skip(1))
                    .map(|id| ObjectId(id.0))
                    .collect();
                self.publish_candidate_with_bim(
                    document_id,
                    candidate,
                    DrawingUndoRecord {
                        transaction: change_set.transaction,
                        label: "LEVELEDIT".into(),
                        patches,
                        block_patches: Vec::new(),
                        layer_patches: Vec::new(),
                        style_patches: Vec::new(),
                        dim_style_patches: Vec::new(),
                        mleader_style_patches: Vec::new(),
                        layout_patches: Vec::new(),
                        merge_key: None,
                    },
                    conformed,
                )?;
                Ok(CommandOutcome {
                    objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: Some(ObjectId(line_id.0)),
                        code: "leveledit.renamed".into(),
                        message: format!(
                            "LEVELEDIT: renamed `{old_name}` to `{new_name}` and updated \
                             {} associated row(s)",
                            associated_count
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LevelEditInput::Delete { .. } => {
                if !associated.is_empty() {
                    let names: Vec<&str> = associated
                        .iter()
                        .filter_map(|(_, _, element)| element.name.as_deref())
                        .take(4)
                        .collect();
                    return Err(invalid(
                        "leveledit.in_use",
                        format!(
                            "cannot delete `{old_name}`: {} native component(s) are associated \
                             with it ({}); move or reassign them first",
                            associated.len(),
                            names.join(", ")
                        ),
                    ));
                }
                let transaction = crate::app_drawing::next_transaction_id();
                let change_set = candidate.apply_entity_changes_with_bim(
                    "LEVELEDIT",
                    transaction,
                    vec![(line_id, None), (old_label.id, None)],
                    &[(line_id, None)],
                )?;
                self.publish_candidate_with_bim(
                    document_id,
                    candidate,
                    DrawingUndoRecord {
                        transaction: change_set.transaction,
                        label: "LEVELEDIT".into(),
                        patches: vec![
                            drawing_patch(line_id, Some(old_line), None),
                            drawing_patch(old_label.id, Some(old_label), None),
                        ],
                        block_patches: Vec::new(),
                        layer_patches: Vec::new(),
                        style_patches: Vec::new(),
                        dim_style_patches: Vec::new(),
                        mleader_style_patches: Vec::new(),
                        layout_patches: Vec::new(),
                        merge_key: None,
                    },
                    vec![BimPatch {
                        id: line_id,
                        before: Some(old_element),
                        after: None,
                    }],
                )?;
                Ok(CommandOutcome {
                    objects: vec![ObjectId(line_id.0)],
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: Some(ObjectId(line_id.0)),
                        code: "leveledit.deleted".into(),
                        message: format!("LEVELEDIT: deleted `{old_name}`"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
        }
    }
}

/// The current associated entity ids, used for the outcome object list.
fn associated_ids(drawing: &DrawingDatabase, level_key: &str) -> Vec<EntityId> {
    drawing
        .bim_elements()
        .iter()
        .filter(|(_, element)| element.pset_text("Level", "Id") == Some(level_key))
        .map(|(id, _)| *id)
        .collect()
}
