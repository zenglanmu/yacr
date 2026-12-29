//! Paper-space `CENTERMARK` / `CENTERLINE`.
//!
//! When the session's active space is a sheet (`SpaceId::Paper(layout)`) the
//! two commands keep the model-space geometry rules, options and error codes
//! but write plain `AcDbLine` rows on layer 0 in that paper layout at
//! `draw_order = 805` (paper mm, z = 0) through one transaction / one undo
//! step. A row selection on the active sheet is handled in paper coordinates.
//! A whole-entity selection of drawing copies on one visible
//! `VIEW_*`/`SECTION_*`/`DETAIL_*` layer, or spanning the paired visible +
//! hidden layers of one `DRAWVIEW ... HIDDEN` view, is mapped to paper through
//! that single supported viewport first (centre-mark arm and centreline
//! `EXTENSION`/`GAP` are paper millimetres); the copy rows themselves stay
//! untouched in model space. Any other selection — plain model rows, mixed
//! paper/copy rows, copies from different views, hidden or unmapped copy
//! layers — keeps the existing named refusal
//! (`centermark.paper_space` / `centerline.paper_space`), never silently
//! skipped. The model-space branch stays in `insert_similarity_tolerance.rs`
//! and is untouched.

use super::*;
use crate::app_drawing_detail_curves::is_model_source_layer;
use crate::app_drawing_items::{is_dimension_copy_layer, SupportedView};
use crate::app_drawing_view_owner::{copy_layer_view, CopyLayers};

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

/// Flatten one paper-sheet slot entity onto the paper plane (`z = 0`).
fn slot_paper_geometry(geometry: &SemanticGeometry) -> SemanticGeometry {
    match geometry {
        SemanticGeometry::Line { start, end } => SemanticGeometry::Line {
            start: paper_point(*start),
            end: paper_point(*end),
        },
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => SemanticGeometry::Arc {
            center: paper_point(*center),
            normal: *normal,
            radius: *radius,
            start: *start,
            sweep: *sweep,
        },
        other => other.clone(),
    }
}

/// Map one drawing-copy slot entity to the paper sheet through the copy
/// layer's viewport (the same uniform-scale mapping the per-CIRCLE/ARC branch
/// uses); LINE endpoints flatten to z = 0 and ARC radii take the paper scale.
fn slot_copy_paper_geometry(
    geometry: &SemanticGeometry,
    transform: &cad_representation::layout::ViewportTransform,
) -> SemanticGeometry {
    match geometry {
        SemanticGeometry::Line { start, end } => SemanticGeometry::Line {
            start: paper_point(transform.model_to_paper(*start)),
            end: paper_point(transform.model_to_paper(*end)),
        },
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let paper_center = paper_point(transform.model_to_paper(*center));
            let edge = transform.model_to_paper(Point3 {
                x: center.x + *radius,
                y: center.y,
                z: center.z,
            });
            let paper_radius = (edge.x - paper_center.x).hypot(edge.y - paper_center.y);
            SemanticGeometry::Arc {
                center: paper_center,
                normal: *normal,
                radius: paper_radius,
                start: *start,
                sweep: *sweep,
            }
        }
        other => other.clone(),
    }
}

/// The supported viewport that displays the whole-entity selection when every
/// selected row is a model-space copy (`SpaceId::Model`, the space
/// `DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` write) on one visible copy-geometry
/// layer (`VIEW_*`/`SECTION_*`/`DETAIL_*`, not a model source layer) that is
/// the sole unfrozen copy layer of that viewport, or on the paired visible +
/// hidden layers of one `DRAWVIEW ... HIDDEN` viewport (both layers share the
/// same owning viewport; copies from two other views decline).
///
/// `None` for paper rows, mixed spaces, ordinary model rows, hidden copy
/// layers and unmapped/ambiguous copy layers, so the caller keeps the existing
/// paper-space selection gate unchanged.
fn copy_selection_view<'a>(
    drawing: &'a DrawingDatabase,
    layout: LayoutId,
    entities: &[DbEntity],
) -> Option<SupportedView<'a>> {
    entities.first()?;
    let layout_row = drawing.layout(layout)?;
    let mut owned: Option<(SupportedView<'a>, CopyLayers)> = None;
    for entity in entities {
        if entity.space != SpaceId::Model {
            return None;
        }
        let layer = drawing.layer(entity.layer)?;
        if !layer.visible
            || !is_dimension_copy_layer(&layer.name)
            || is_model_source_layer(drawing, layer.id)
        {
            return None;
        }
        let (view, layers) = copy_layer_view(drawing, layout_row, layer.id)?;
        match &owned {
            Some((_, previous)) if *previous != layers => return None,
            Some(_) => {}
            None => owned = Some((view, layers)),
        }
    }
    owned.map(|(view, _)| view)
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
        let copy_view = copy_selection_view(drawing, layout, &entities);
        if copy_view.is_none() {
            require_paper_selection(
                &entities,
                layout,
                "centermark",
                "CENTERMARK on a sheet needs paper-space CIRCLE/ARC selections",
            )?;
        }
        if let Some(mode) = options.slot {
            let items: Vec<(u128, SemanticGeometry)> = entities
                .iter()
                .map(|entity| {
                    let geometry = match copy_view.as_ref() {
                        Some((transform, _)) => {
                            slot_copy_paper_geometry(&entity.geometry, transform)
                        }
                        None => slot_paper_geometry(&entity.geometry),
                    };
                    (entity.id.0, geometry)
                })
                .collect();
            let shape = slot_shape(&items)?;
            let geometries = slot_mark_geometries(&shape, mode, options.arm)?;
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
            return Ok(outcome);
        }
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
            let (center, radius) = match &copy_view {
                Some((transform, _)) => {
                    let paper_center = paper_point(transform.model_to_paper(center));
                    let edge = transform.model_to_paper(Point3 {
                        x: center.x + radius,
                        y: center.y,
                        z: center.z,
                    });
                    let paper_radius = (edge.x - paper_center.x).hypot(edge.y - paper_center.y);
                    if !paper_radius.is_finite() || paper_radius <= 0.0 {
                        return Err(invalid(
                            "centermark",
                            "degenerate",
                            format!("entity {} has a non-positive radius", entity.id.0),
                        ));
                    }
                    (paper_center, paper_radius)
                }
                None => (center, radius),
            };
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
        let mut outcome =
            self.commit_paper_center_entities(command, "centermark", drawing, layout, geometries)?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "centermark.applied".into(),
            message: centermark_applied_message(options.arm),
        });
        Ok(outcome)
    }

    /// Paper-space `CENTERLINE`: one paper LINE between two selected paper
    /// LINEs on the active sheet. Parallel pairs keep the midway LINE across the
    /// projection overlap; non-parallel pairs produce the angle bisector through
    /// their XY intersection; both use the model branch's `EXTENSION` / `GAP`.
    pub(crate) fn paper_center_line(
        &mut self,
        session: &SessionState,
        command: &Command,
        layout: LayoutId,
        drawing: &DrawingDatabase,
        options: crate::CenterLineCommand,
    ) -> CadResult<CommandOutcome> {
        let entities = resolve_direct(session, drawing, command, "centerline", false)?;
        let copy_view = copy_selection_view(drawing, layout, &entities);
        if copy_view.is_none() {
            require_paper_selection(
                &entities,
                layout,
                "centerline",
                "CENTERLINE on a sheet needs paper-space LINE selections",
            )?;
        }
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
        let (a, b) =
            match (&entities[0].geometry, &entities[1].geometry) {
                (
                    SemanticGeometry::Line { start: a0, end: a1 },
                    SemanticGeometry::Line { start: b0, end: b1 },
                ) => match &copy_view {
                    Some((transform, _)) => (
                        (
                            paper_point(transform.model_to_paper(*a0)),
                            paper_point(transform.model_to_paper(*a1)),
                        ),
                        (
                            paper_point(transform.model_to_paper(*b0)),
                            paper_point(transform.model_to_paper(*b1)),
                        ),
                    ),
                    None => (
                        (paper_point(*a0), paper_point(*a1)),
                        (paper_point(*b0), paper_point(*b1)),
                    ),
                },
                _ => return Err(unsupported(
                    "centerline",
                    "unsupported",
                    "CENTERLINE supports exactly two LINEs; mixed or non-LINE selection refused",
                )),
            };
        let mut line = centerline_between(a, b)?;
        extend_centerline(&mut line, options.extension, options.gap)?;
        require_paper_sheet(drawing, layout, "CENTERLINE")?;
        let mut outcome =
            self.commit_paper_center_entities(command, "centerline", drawing, layout, vec![line])?;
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
