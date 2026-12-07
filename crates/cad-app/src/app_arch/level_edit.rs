//! `LEVELEDIT`: move, rename or delete one native level datum.
//!
//! A native level is three rows created by [`super::Application::build_level`]:
//! a datum LINE carrying the BIM `level` element, a label TEXT
//! (`"<name> @ <elevation>"`), and the BIM `Level Data` psets. `LEVELEDIT`
//! updates those rows together, or removes all three, in **one revision and one
//! undo step**.
//!
//! # Honest limits
//!
//! * Native elements carry no level reference (`BimElement.level` is `None`), so
//!   moving a level does **not** move walls/floors/doors. Only the datum LINE,
//!   its label and the level psets move. Level propagation is not implemented.
//! * The label is resolved by its exact `"<name> @ <elevation>"` text. A label
//!   the user edited by hand is not found (`leveledit.label_missing`) rather
//!   than guessed.
//! * `NAME` refuses a name already used by another level (case-insensitive).

use super::*;

use cad_domain::EntityId;

const LEVEL_PSET: &str = "Level Data";
const ELEVATION: &str = "Elevation";
const NAME: &str = "Name";

fn pset_text<'a>(element: &'a BimElement, set: &str, name: &str) -> Option<&'a str> {
    element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .and_then(|property| match &property.value {
            BimValue::Text(text) => Some(text.as_str()),
            _ => None,
        })
}

fn pset_real(element: &BimElement, set: &str, name: &str) -> Option<f64> {
    element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .and_then(|property| match property.value {
            BimValue::Real { value, .. } => Some(value),
            _ => None,
        })
}

fn set_pset_real(element: &mut BimElement, set: &str, name: &str, value: f64) -> CadResult<()> {
    let property = element
        .psets
        .iter_mut()
        .find(|candidate| candidate.name == set)
        .and_then(|candidate| {
            candidate
                .properties
                .iter_mut()
                .find(|property| property.name == name)
        })
        .ok_or_else(|| {
            invalid(
                "leveledit.data_missing",
                format!("the level has no {set}.{name} property"),
            )
        })?;
    property.value = BimValue::Real {
        value,
        ifc_type: None,
        unit: None,
    };
    Ok(())
}

fn set_pset_text(element: &mut BimElement, set: &str, name: &str, value: &str) -> CadResult<()> {
    let property = element
        .psets
        .iter_mut()
        .find(|candidate| candidate.name == set)
        .and_then(|candidate| {
            candidate
                .properties
                .iter_mut()
                .find(|property| property.name == name)
        })
        .ok_or_else(|| {
            invalid(
                "leveledit.data_missing",
                format!("the level has no {set}.{name} property"),
            )
        })?;
    property.value = BimValue::Text(value.to_string());
    Ok(())
}

fn validate_elevation(value: f64) -> CadResult<f64> {
    if !(value.is_finite() && value.abs() <= MAX_ELEMENT_EXTENT) {
        return Err(invalid(
            "leveledit.elevation",
            format!("the elevation must be finite and within ±{MAX_ELEMENT_EXTENT}, got {value}"),
        ));
    }
    Ok(value)
}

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
                pset_text(element, LEVEL_PSET, NAME)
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
        let old_z = pset_real(&old_element, LEVEL_PSET, ELEVATION).ok_or_else(|| {
            invalid(
                "leveledit.data_missing",
                "the level has no Level Data.Elevation property",
            )
        })?;
        let old_name = pset_text(&old_element, LEVEL_PSET, NAME)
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

        let mut new_line = old_line.clone();
        let mut new_label = old_label.clone();
        let mut new_element = old_element.clone();
        let (code, message) = match &input {
            LevelEditInput::Elevation { elevation, .. } => {
                let z = validate_elevation(*elevation)?;
                let SemanticGeometry::Line { start, end } = &mut new_line.geometry else {
                    return Err(invalid("leveledit.line", "the level datum is not a LINE"));
                };
                start.z = z;
                end.z = z;
                let SemanticGeometry::Text { text, position, .. } = &mut new_label.geometry else {
                    return Err(invalid("leveledit.label", "the level label is not a TEXT"));
                };
                position.z = z;
                *text = format!("{old_name} @ {z}");
                set_pset_real(&mut new_element, LEVEL_PSET, ELEVATION, z)?;
                (
                    "leveledit.moved",
                    format!("LEVELEDIT: moved `{old_name}` to elevation {z}"),
                )
            }
            LevelEditInput::Rename { new_name, .. } => {
                let new_name = validate_name("leveledit.name", new_name)?;
                if candidate.bim_elements().iter().any(|(id, element)| {
                    *id != line_id
                        && element.category.as_deref() == Some("level")
                        && pset_text(element, LEVEL_PSET, NAME)
                            .is_some_and(|stored| stored.eq_ignore_ascii_case(&new_name))
                }) {
                    return Err(invalid(
                        "leveledit.name_taken",
                        format!("another level is already named `{new_name}`"),
                    ));
                }
                let SemanticGeometry::Text { text, .. } = &mut new_label.geometry else {
                    return Err(invalid("leveledit.label", "the level label is not a TEXT"));
                };
                *text = format!("{new_name} @ {old_z}");
                set_pset_text(&mut new_element, LEVEL_PSET, NAME, &new_name)?;
                new_element.name = Some(new_name.clone());
                (
                    "leveledit.renamed",
                    format!("LEVELEDIT: renamed `{old_name}` to `{new_name}`"),
                )
            }
            LevelEditInput::Delete { .. } => {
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
                return Ok(CommandOutcome {
                    objects: vec![ObjectId(line_id.0)],
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: Some(ObjectId(line_id.0)),
                        code: "leveledit.deleted".into(),
                        message: format!("LEVELEDIT: deleted `{old_name}`"),
                    }],
                    measurement: None,
                    point_report: None,
                });
            }
        };

        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            "LEVELEDIT",
            transaction,
            vec![
                (line_id, Some(new_line.clone())),
                (old_label.id, Some(new_label.clone())),
            ],
            &[(line_id, Some(new_element.clone()))],
        )?;
        let stored_line = candidate
            .entity(line_id)
            .cloned()
            .unwrap_or_else(|| new_line.clone());
        let stored_label = candidate
            .entity(old_label.id)
            .cloned()
            .unwrap_or_else(|| new_label.clone());
        let stored_element = candidate
            .bim_element(line_id)
            .cloned()
            .unwrap_or_else(|| new_element.clone());
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "LEVELEDIT".into(),
                patches: vec![
                    drawing_patch(line_id, Some(old_line), Some(stored_line)),
                    drawing_patch(old_label.id, Some(old_label), Some(stored_label)),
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
                after: Some(stored_element),
            }],
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(line_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(line_id.0)),
                code: code.into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
