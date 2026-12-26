//! `EXPLODEASSEMBLY`: move selected INSERT components radially by a typed distance
//! or translate them along an explicit world direction.
//!
//! The selected rows must be top-level model-space `INSERT`s (assembly
//! components). With `CommandPayload::None` the command computes their insertion
//! centroid, then offsets each component along the unit vector from that centroid
//! to its insertion point by the session `explodeDistance`; coincident insertion
//! points fall back to +X / +Y by selection order so the result stays
//! deterministic. With `CommandPayload::Explode(ExplodeInput)` the command
//! instead left-multiplies every selected INSERT transform by the world-space
//! translation of the finite, non-zero `(dx, dy, dz)` vector, so the rotation and
//! scale of the old transform are preserved and `explodeDistance` is ignored.
//! Either form updates only ordinary INSERT transforms (no new table) in one
//! transaction / one undo entry.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_domain::Transform3;
use cad_history::{drawing_patch, DrawingUndoRecord};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

pub(crate) fn validate_explode_distance(value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 {
        return Ok(value);
    }
    Err(invalid(
        "explode.distance_invalid",
        format!("the explode distance must be finite and positive, got {value}"),
    ))
}

/// Validate the explicit direction form: three finite numbers, not the zero vector.
pub(crate) fn validate_explode_direction(input: crate::ExplodeInput) -> CadResult<Point3> {
    if input.dx.is_finite()
        && input.dy.is_finite()
        && input.dz.is_finite()
        && !(input.dx == 0.0 && input.dy == 0.0 && input.dz == 0.0)
    {
        return Ok(Point3 {
            x: input.dx,
            y: input.dy,
            z: input.dz,
        });
    }
    Err(invalid(
        "explode.direction_invalid",
        "the explode direction must be finite and non-zero",
    ))
}

impl Application {
    /// `EXPLODEASSEMBLY`: move every selected INSERT radially by the session
    /// distance, or translate every selected INSERT by a world direction vector.
    pub(crate) fn explode_assembly(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let direction = match &command.payload {
            CommandPayload::None => None,
            CommandPayload::Explode(input) => Some(validate_explode_direction(*input)?),
            _ => {
                return Err(invalid(
                    "explode.invalid_payload",
                    "EXPLODEASSEMBLY takes no payload or a direction (dx dy dz)",
                ))
            }
        };
        // The direction form ignores `explodeDistance` entirely; only the radial
        // form reads and validates the session tool parameter.
        let distance = match direction {
            Some(_) => None,
            None => Some(validate_explode_distance(
                session
                    .tool_parameter(ToolParameter::ExplodeDistance)
                    .number()
                    .unwrap_or(0.0),
            )?),
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "explode.selection_required",
                "EXPLODEASSEMBLY moves selected INSERT components; select at least one",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut targets: Vec<DbEntity> = Vec::new();
        for reference in &refs {
            if reference.document != document_id {
                return Err(invalid(
                    "explode.selection_changed",
                    "the selected row belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "explode.not_addressable",
                    "EXPLODEASSEMBLY reads whole top-level INSERT rows, never a block member",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "explode.selection_changed",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "explode.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            if !matches!(entity.geometry, SemanticGeometry::Insert { .. }) {
                return Err(invalid(
                    "explode.not_component",
                    format!("entity {} is not an INSERT component", entity.id.0),
                ));
            }
            if !targets.iter().any(|target| target.id == entity.id) {
                targets.push(entity.clone());
            }
        }
        let insertion = |entity: &DbEntity| -> Option<Point3> {
            match &entity.geometry {
                SemanticGeometry::Insert { transform, .. } => Some(Point3 {
                    x: transform.matrix[0][3],
                    y: transform.matrix[1][3],
                    z: transform.matrix[2][3],
                }),
                _ => None,
            }
        };
        let count = targets.len() as f64;
        let mut centroid = Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        for entity in &targets {
            let point = insertion(entity).ok_or_else(|| {
                invalid(
                    "explode.not_component",
                    format!("entity {} is not an INSERT component", entity.id.0),
                )
            })?;
            centroid.x += point.x;
            centroid.y += point.y;
            centroid.z += point.z;
        }
        centroid.x /= count;
        centroid.y /= count;
        centroid.z /= count;

        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = drawing;
        let mut updates: Vec<(DbEntity, DbEntity)> = Vec::with_capacity(targets.len());
        if let Some(delta) = direction {
            let translation = Transform3::translation(delta);
            for entity in &targets {
                let mut after = entity.clone();
                if let SemanticGeometry::Insert { transform, .. } = &mut after.geometry {
                    *transform = translation.matrix_mul(transform);
                }
                updates.push((entity.clone(), after));
            }
        } else {
            let distance = distance.expect("the radial distance was validated above");
            for (index, entity) in targets.iter().enumerate() {
                let point = insertion(entity).expect("checked INSERT above");
                let mut direction = Point3 {
                    x: point.x - centroid.x,
                    y: point.y - centroid.y,
                    z: point.z - centroid.z,
                };
                let length = (direction.x * direction.x
                    + direction.y * direction.y
                    + direction.z * direction.z)
                    .sqrt();
                if length <= 1e-12 {
                    direction = if index % 2 == 0 {
                        Point3 {
                            x: 1.0,
                            y: 0.0,
                            z: 0.0,
                        }
                    } else {
                        Point3 {
                            x: 0.0,
                            y: 1.0,
                            z: 0.0,
                        }
                    };
                } else {
                    direction.x /= length;
                    direction.y /= length;
                    direction.z /= length;
                }
                let mut after = entity.clone();
                if let SemanticGeometry::Insert { transform, .. } = &mut after.geometry {
                    transform.matrix[0][3] += direction.x * distance;
                    transform.matrix[1][3] += direction.y * distance;
                    transform.matrix[2][3] += direction.z * distance;
                }
                updates.push((entity.clone(), after));
            }
        }
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("explode assembly", transaction)?;
            for (_, after) in &updates {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let patches = updates
            .iter()
            .map(|(before, after)| {
                drawing_patch(before.id, Some(before.clone()), Some(after.clone()))
            })
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "explode assembly".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        let message = match direction {
            Some(delta) => format!(
                "EXPLODEASSEMBLY: moved {} component(s) by direction ({}, {}, {})",
                targets.len(),
                delta.x,
                delta.y,
                delta.z
            ),
            None => format!(
                "EXPLODEASSEMBLY: moved {} component(s) {} from the selection centroid",
                targets.len(),
                distance.expect("the radial distance was validated above")
            ),
        };
        Ok(CommandOutcome {
            objects: targets.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "explode.applied".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
