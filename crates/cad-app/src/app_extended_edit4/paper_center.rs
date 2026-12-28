//! Paper-space `CENTERMARK` / `CENTERLINE`.
//!
//! When the session's active space is a sheet (`SpaceId::Paper(layout)`) the
//! two commands keep the model-space geometry rules, options and error codes
//! but write plain `AcDbLine` rows on layer 0 in that paper layout at
//! `draw_order = 805` (paper mm, z = 0) through one transaction / one undo
//! step. Every selected row must already live on the same active sheet; a row
//! from model space or another sheet is refused by name
//! (`centermark.paper_space` / `centerline.paper_space`), never silently
//! skipped. The model-space branch stays in `insert_similarity_tolerance.rs`
//! and is untouched.

use super::*;

/// Paper `draw_order` shared by the `CENTERMARK` and `CENTERLINE` LINE rows:
/// above the note leader/border bands (`790..=795`) and below the note TEXT
/// (`800`), the symbol band (`810`) and the BOM (`>= 1000`).
const PAPER_CENTER_ORDER: i64 = 805;

/// Refuse a selection that is not entirely on the active paper sheet.
fn require_paper_selection(
    entities: &[DbEntity],
    layout: LayoutId,
    prefix: &str,
    detail: &str,
) -> CadResult<()> {
    for entity in entities {
        if entity.space != SpaceId::Paper(layout) {
            return Err(invalid(
                prefix,
                "paper_space",
                format!(
                    "{detail}; entity {} is not on sheet {}",
                    entity.id.0, layout.0
                ),
            ));
        }
    }
    Ok(())
}

/// The shared paper-sheet gate: the layout and layer 0 must exist (the same
/// explicit refusals the other paper annotations use).
fn require_paper_sheet(drawing: &DrawingDatabase, layout: LayoutId, op: &str) -> CadResult<()> {
    if drawing.layout(layout).is_none() {
        return Err(invalid(
            "drawing",
            "no_sheet",
            format!("layout {} does not exist", layout.0),
        ));
    }
    if drawing.layer(LayerId(0)).is_none() {
        return Err(invalid(
            "drawing",
            "missing_layer",
            format!("{op} writes on layer 0, which this document does not have"),
        ));
    }
    Ok(())
}

/// Flatten a paper coordinate onto the paper plane (`z = 0`).
fn paper_point(point: Point3) -> Point3 {
    Point3 {
        x: point.x,
        y: point.y,
        z: 0.0,
    }
}

impl Application {
    /// Paper-space `CENTERMARK`: two crossing paper LINEs at each selected
    /// paper CIRCLE/ARC centre. Arm default and options match the model
    /// branch exactly; the centre z is flattened to the paper plane.
    pub(crate) fn paper_center_mark(
        &mut self,
        session: &SessionState,
        command: &Command,
        layout: LayoutId,
        drawing: &DrawingDatabase,
        options: crate::CenterMarkCommand,
    ) -> CadResult<CommandOutcome> {
        let entities = resolve_direct(session, drawing, command, "centermark", false)?;
        require_paper_selection(
            &entities,
            layout,
            "centermark",
            "CENTERMARK on a sheet needs paper-space CIRCLE/ARC selections",
        )?;
        let mut geometries = Vec::with_capacity(entities.len() * 2);
        for entity in &entities {
            let (center, radius) = match &entity.geometry {
                SemanticGeometry::Circle { center, radius, .. }
                | SemanticGeometry::Arc { center, radius, .. } => (*center, *radius),
                other => {
                    return Err(unsupported(
                        "centermark",
                        "unsupported",
                        format!(
                            "entity {} is {}; CENTERMARK supports CIRCLE and ARC only",
                            entity.id.0,
                            class_name(other)
                        ),
                    ))
                }
            };
            if !radius.is_finite() || radius <= 0.0 {
                return Err(invalid(
                    "centermark",
                    "degenerate",
                    format!("entity {} has a non-positive radius", entity.id.0),
                ));
            }
            let arm = match options.arm {
                None => radius * 0.10,
                Some(crate::CenterArm::Absolute(value)) => value,
                Some(crate::CenterArm::Factor(factor)) => radius * factor,
            };
            if !arm.is_finite() || arm <= 0.0 {
                return Err(invalid(
                    "centermark",
                    "invalid_arm",
                    format!(
                        "entity {} would get the degenerate centre-mark arm {arm}; \
                         CENTERMARK needs a positive finite arm",
                        entity.id.0
                    ),
                ));
            }
            geometries.push(SemanticGeometry::Line {
                start: Point3 {
                    x: center.x - arm,
                    y: center.y,
                    z: 0.0,
                },
                end: Point3 {
                    x: center.x + arm,
                    y: center.y,
                    z: 0.0,
                },
            });
            geometries.push(SemanticGeometry::Line {
                start: Point3 {
                    x: center.x,
                    y: center.y - arm,
                    z: 0.0,
                },
                end: Point3 {
                    x: center.x,
                    y: center.y + arm,
                    z: 0.0,
                },
            });
        }
        require_paper_sheet(drawing, layout, "CENTERMARK")?;
        let mut outcome = self.commit_paper_center_entities(
            command,
            "centermark",
            drawing,
            layout,
            geometries,
        )?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "centermark.applied".into(),
            message: centermark_applied_message(options.arm),
        });
        Ok(outcome)
    }

    /// Paper-space `CENTERLINE`: one midway paper LINE between two parallel
    /// selected paper LINEs on the active sheet, spanning the projection
    /// overlap with the same `EXTENSION` / `GAP` rules as the model branch.
    pub(crate) fn paper_center_line(
        &mut self,
        session: &SessionState,
        command: &Command,
        layout: LayoutId,
        drawing: &DrawingDatabase,
        options: crate::CenterLineCommand,
    ) -> CadResult<CommandOutcome> {
        let entities = resolve_direct(session, drawing, command, "centerline", false)?;
        require_paper_selection(
            &entities,
            layout,
            "centerline",
            "CENTERLINE on a sheet needs paper-space LINE selections",
        )?;
        if entities.len() != 2 {
            return Err(invalid(
                "centerline",
                "selection",
                format!(
                    "CENTERLINE needs exactly two selected LINEs, got {}",
                    entities.len()
                ),
            ));
        }
        let (a, b) = match (&entities[0].geometry, &entities[1].geometry) {
            (
                SemanticGeometry::Line { start: a0, end: a1 },
                SemanticGeometry::Line { start: b0, end: b1 },
            ) => (
                (paper_point(*a0), paper_point(*a1)),
                (paper_point(*b0), paper_point(*b1)),
            ),
            _ => {
                return Err(unsupported(
                    "centerline",
                    "unsupported",
                    "CENTERLINE supports exactly two LINEs; mixed or non-LINE selection refused",
                ))
            }
        };
        let mut line = midway_parallel_line(a, b)?;
        extend_centerline(&mut line, options.extension, options.gap)?;
        require_paper_sheet(drawing, layout, "CENTERLINE")?;
        let mut outcome = self.commit_paper_center_entities(
            command,
            "centerline",
            drawing,
            layout,
            vec![line],
        )?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "centerline.applied".into(),
            message: centerline_applied_message(options.extension, options.gap),
        });
        Ok(outcome)
    }

    /// One transaction, one ChangeSet, one entity-only undo record with an add
    /// patch per paper LINE row.
    fn commit_paper_center_entities(
        &mut self,
        command: &Command,
        label: &'static str,
        drawing: &DrawingDatabase,
        layout: LayoutId,
        geometries: Vec<SemanticGeometry>,
    ) -> CadResult<CommandOutcome> {
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let entities: Vec<DbEntity> = geometries
            .into_iter()
            .map(|geometry| {
                let id = candidate.allocate_entity_id();
                DbEntity {
                    object: cad_db::DbObject {
                        id: ObjectId(id.0),
                        type_key: "AcDbLine".into(),
                        revision: Revision(0),
                        source_handle: None,
                    },
                    id,
                    layer: LayerId(0),
                    space: SpaceId::Paper(layout),
                    geometry,
                    draw_order: PAPER_CENTER_ORDER,
                }
            })
            .collect();
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            label,
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[],
        )?;
        let patches = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord::entity_only(transaction, label, patches),
        )?;
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: Vec::new(),
            measurement: None,
            point_report: None,
        })
    }
}
