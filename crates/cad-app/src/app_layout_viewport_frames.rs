//! Layout viewport objectification (minor 63): a `PaperViewport` row and its
//! `AcDbViewport` frame entity are one lifecycle unit.
//!
//! `MVIEW`/`VPORTS` create the frame entity in the same combined write as the
//! layout row (one revision, one undo step); replacing or removing a viewport
//! deletes the frame it owned; `LAYOUT COPY` clones linked frames under fresh
//! ids. The `cad-db` write validates the 1:1 link (existing entity, type
//! `AcDbViewport`, same paper space, never shared) on every path.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::app_drawing::{layout_row, next_transaction_id};
use cad_db::{DbEntity, DbObject, DrawingDatabase, Layout, LayoutRow, PaperViewport};
use cad_history::{drawing_patch, layout_patch, DrawingPatch, DrawingUndoRecord};
use std::collections::{BTreeMap, BTreeSet};

/// The viewport-row properties the properties palette may write through
/// `SETENTITYPROPERTY` on a selected `AcDbViewport` frame.
pub(crate) const VIEWPORT_LOCKED_PROPERTY: &str = "viewport_locked";
pub(crate) const VIEWPORT_HIDE_PLOT_PROPERTY: &str = "viewport_hide_plot";
pub(crate) const VIEWPORT_OFF_PROPERTY: &str = "viewport_off";

/// Whether `key` is one of the writable viewport-row property rows.
pub(crate) fn is_viewport_property_key(key: &str) -> bool {
    matches!(
        key,
        VIEWPORT_LOCKED_PROPERTY | VIEWPORT_HIDE_PLOT_PROPERTY | VIEWPORT_OFF_PROPERTY
    )
}

/// Parse the canonical `true`/`false` grammar of a viewport boolean row.
///
/// Only the two strings the row itself prints are accepted (trimmed, ASCII
/// case-insensitive); anything else is `property.invalid_value`, never a
/// truthy fallback.
fn parse_viewport_property_flag(key: &str, value: &str) -> CadResult<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(CadError::InvalidInput(format!(
            "property.invalid_value: {key} expects `true` or `false`, got {value:?}"
        ))),
    }
}

/// The layer a newly created viewport frame is placed on: the session's current
/// layer when it exists in the drawing, otherwise the drawing's default layer 0.
pub(crate) fn frame_layer(drawing: &DrawingDatabase, session: &SessionState) -> Option<LayerId> {
    if drawing.layer(session.active_layer).is_some() {
        Some(session.active_layer)
    } else {
        drawing.layers().next().map(|layer| layer.id)
    }
}

/// The next paper-space draw order for a layout.
pub(crate) fn next_paper_draw_order(drawing: &DrawingDatabase, layout_id: LayoutId) -> i64 {
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout_id))
        .map(|entity| entity.draw_order)
        .max()
        .map(|order| order.saturating_add(1))
        .unwrap_or(0)
}

/// Allocate a fresh `AcDbViewport` frame entity for one content viewport.
///
/// The entity is returned, not inserted: the caller stages it in the same
/// combined batch as the viewport row it frames. Its geometry is the clip ring
/// as a closed polyline, matching the imported frame shape.
pub(crate) fn new_viewport_frame_entity(
    drawing: &mut DrawingDatabase,
    layout_id: LayoutId,
    layer: LayerId,
    draw_order: i64,
    clip: &[Point3],
) -> DbEntity {
    let entity_id = drawing.allocate_entity_id();
    DbEntity {
        object: DbObject {
            id: ObjectId(entity_id.0),
            type_key: "AcDbViewport".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: entity_id,
        layer,
        space: SpaceId::Paper(layout_id),
        geometry: SemanticGeometry::Polyline {
            points: clip.to_vec(),
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        draw_order,
    }
}

/// Whether `id` is a selection-target geometry edit whose viewport-frame target
/// must be refused instead of being treated as a plain polyline.
pub(crate) fn is_viewport_frame_edit_command(id: crate::CommandId) -> bool {
    use crate::CommandId::*;
    matches!(
        id,
        MoveEntities
            | MoveArray
            | TrimEntity
            | ExtendEntity
            | Break
            | BreakAtPoint
            | Divide
            | MeasurePoints
            | Lengthen
            | Join
            | ExplodeEntities
            | CopyEntities
            | RotateEntities
            | ScaleEntities
            | ScaleAxes
            | MirrorEntities
            | StretchEntities
            | AlignEntities
            | OffsetEntity
            | MatchProp
            | GripStretch
            | Reverse
            | Pedit
            | Overkill
            | ChamferLines
            | FilletLines
            | ChamferPolyline
            | FilletPolyline
            | ArrayRectangular
            | ArrayPolar
            | ArrayPath
            | CopyToClipboard
            | CopyToClipboardBase
            | CutToClipboard
            | CutToClipboardBase
    )
}

/// The selected entity id that is an `AcDbViewport` frame, if any.
pub(crate) fn selected_viewport_frame(
    database: &DrawingDatabase,
    references: &[SelectionRef],
) -> Option<EntityId> {
    references.iter().find_map(|reference| {
        database
            .entity(reference.entity)
            .filter(|entity| entity.object.type_key == "AcDbViewport")
            .map(|entity| entity.id)
    })
}

impl Application {
    /// Write one layout's viewport list with its frame entities in a single
    /// revision and one undo step.
    ///
    /// `new_indices` are the positions of viewports created by this command:
    /// each gets a fresh `AcDbViewport` frame linked 1:1. Viewports that keep a
    /// `frame` link keep their existing entity untouched. A frame that belonged
    /// to an old viewport which the new list no longer carries is deleted in the
    /// same batch (the viewport row and its frame die together). A viewport that
    /// is *not* in `new_indices` and has `frame: None` stays unlinked (legacy
    /// imported state) rather than growing a second frame entity.
    pub(crate) fn publish_layout_viewports_with_frames(
        &mut self,
        document_id: DocumentId,
        drawing: DrawingDatabase,
        layout_id: LayoutId,
        old_viewports: &[PaperViewport],
        mut viewports: Vec<PaperViewport>,
        session: &SessionState,
        transaction: TransactionId,
        label: &str,
        new_indices: &[usize],
    ) -> CadResult<(ChangeSet, Vec<EntityId>)> {
        let mut candidate = drawing;
        // A database with no layer row at all cannot own a frame entity (every
        // entity must name a layer). Leave the viewport row unlinked there
        // instead of inventing a dangling layer reference; real drawings always
        // carry a layer table, so MVIEW/VPORTS link their frames.
        let layer = frame_layer(&candidate, session);
        let mut draw_order = next_paper_draw_order(&candidate, layout_id);
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut frame_ids: Vec<EntityId> = Vec::new();
        if let Some(layer) = layer {
            for index in new_indices {
                let Some(viewport) = viewports.get_mut(*index) else {
                    return Err(CadError::Invariant(format!(
                        "layout viewport frame index {index} is out of range"
                    )));
                };
                if viewport.frame.is_some() {
                    continue;
                }
                let frame = new_viewport_frame_entity(
                    &mut candidate,
                    layout_id,
                    layer,
                    draw_order,
                    &viewport.clip,
                );
                draw_order = draw_order.saturating_add(1);
                viewport.frame = Some(frame.id);
                frame_ids.push(frame.id);
                entity_changes.push((frame.id, Some(frame.clone())));
                patches.push(drawing_patch(frame.id, None, Some(frame)));
            }
        }
        let old_frames: BTreeSet<EntityId> = old_viewports
            .iter()
            .filter_map(|viewport| viewport.frame)
            .collect();
        let kept_frames: BTreeSet<EntityId> = viewports
            .iter()
            .filter_map(|viewport| viewport.frame)
            .collect();
        for frame in old_frames.difference(&kept_frames) {
            let before = candidate.entity(*frame).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "layout {} viewport frame entity {} vanished before delete",
                    layout_id.0, frame.0
                ))
            })?;
            entity_changes.push((*frame, None));
            patches.push(drawing_patch(*frame, Some(before), None));
        }
        let before_row = layout_row(&candidate, layout_id);
        let name = candidate
            .layout(layout_id)
            .map(|layout| layout.name.clone())
            .ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "layout.unknown_id: this drawing has no layout with id {}",
                    layout_id.0
                ))
            })?;
        let row = LayoutRow {
            layout: Layout {
                id: layout_id,
                name,
                viewports,
            },
            plot: candidate.plot_settings(layout_id).cloned(),
        };
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            label,
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[(layout_id, Some(row))],
        )?;
        let after_row = layout_row(&candidate, layout_id);
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: label.to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                layout_patches: vec![layout_patch(layout_id, before_row, after_row)],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok((change_set, frame_ids))
    }

    /// Refuse a geometry-edit command whose selection contains an
    /// `AcDbViewport` frame.
    ///
    /// The imported frame's geometry is a polyline, but the entity is viewport
    /// machinery, not editable line geometry: running MOVE/STRETCH/PEDIT/... on
    /// it would treat the frame as a plain polyline and leave the viewport row
    /// pointing at a moved boundary. The named refusal keeps the viewport row
    /// and its frame in step.
    pub(crate) fn refuse_viewport_frame_edit(
        &self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<()> {
        let Some(document) = self.workspace.documents.get(&command.document) else {
            return Ok(());
        };
        let drawing = document.drawing.as_ref();
        let frame = session.selection.refs().iter().find_map(|reference| {
            drawing
                .entity(reference.entity)
                .filter(|entity| entity.object.type_key == "AcDbViewport")
                .map(|entity| entity.id)
        });
        match frame {
            Some(id) => Err(CadError::Unsupported(format!(
                "viewport.not_a_polyline: entity {} is an AcDbViewport frame and cannot be \
                 edited as ordinary polyline geometry; use viewport commands instead",
                id.0
            ))),
            None => Ok(()),
        }
    }

    /// Write the `viewport_locked` / `viewport_hide_plot` / `viewport_off`
    /// property row of one
    /// or more selected `AcDbViewport` frame entities.
    ///
    /// The value lands on the linked [`PaperViewport`] row (never on the frame
    /// entity), so the properties palette and the command line write the same
    /// field the representation and plot narrow rule read. Every selected ref
    /// must be a linked frame in this document; a non-frame, an unlinked frame,
    /// a bad value or an empty selection refuses the whole command before any
    /// transaction (no partial write). The changed layouts are written in one
    /// combined batch: one revision, one undo step, one layout patch per
    /// changed layout. A value that already matches every selected viewport is
    /// `property.unchanged` with no revision and no undo entry.
    pub(crate) fn set_viewport_property(
        &mut self,
        session: &SessionState,
        command: &Command,
        key: &str,
        value: &str,
    ) -> CadResult<CommandOutcome> {
        let flag = parse_viewport_property_flag(key, value)?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let references = session.selection.refs();
        if references.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "property.selection_empty: select at least one AcDbViewport frame to change {key}"
            )));
        }
        for reference in references {
            crate::app_drawing::ensure_addressable(&drawing, command, reference)?;
        }
        let mut targets: Vec<(LayoutId, usize, EntityId)> = Vec::new();
        for reference in references {
            let entity = drawing
                .entity(reference.entity)
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "property.target_missing: entity {} does not exist in this drawing",
                        reference.entity.0
                    ))
                })?
                .clone();
            if entity.object.type_key != "AcDbViewport" {
                return Err(CadError::InvalidInput(format!(
                    "property.viewport_target: {key} writes a layout viewport row flag and \
                     applies only to an AcDbViewport frame entity; entity {} is {}",
                    entity.id.0, entity.object.type_key
                )));
            }
            let Some((layout_id, index)) = drawing.layouts().find_map(|layout| {
                layout
                    .viewports
                    .iter()
                    .position(|viewport| viewport.frame == Some(entity.id))
                    .map(|index| (layout.id, index))
            }) else {
                return Err(CadError::Unsupported(format!(
                    "viewport.frame_unlinked: AcDbViewport entity {} is not linked to any layout \
                     viewport row, so {key} has no row to write",
                    entity.id.0
                )));
            };
            if !targets
                .iter()
                .any(|(layout, position, _)| *layout == layout_id && *position == index)
            {
                targets.push((layout_id, index, entity.id));
            }
        }
        let mut staged: BTreeMap<LayoutId, Vec<PaperViewport>> = BTreeMap::new();
        let mut changed_layouts: Vec<LayoutId> = Vec::new();
        let mut changed_objects: Vec<ObjectId> = Vec::new();
        for (layout_id, index, frame_id) in &targets {
            let viewports = staged.entry(*layout_id).or_insert_with(|| {
                drawing
                    .layout(*layout_id)
                    .map(|layout| layout.viewports.clone())
                    .unwrap_or_default()
            });
            let Some(viewport) = viewports.get_mut(*index) else {
                continue;
            };
            let changed = match key {
                VIEWPORT_LOCKED_PROPERTY => {
                    if viewport.locked == flag {
                        false
                    } else {
                        viewport.locked = flag;
                        true
                    }
                }
                VIEWPORT_HIDE_PLOT_PROPERTY => {
                    if viewport.hide_plot == flag {
                        false
                    } else {
                        viewport.hide_plot = flag;
                        true
                    }
                }
                _ => {
                    if viewport.off == flag {
                        false
                    } else {
                        viewport.off = flag;
                        true
                    }
                }
            };
            if changed {
                changed_objects.push(ObjectId(frame_id.0));
                if !changed_layouts.contains(layout_id) {
                    changed_layouts.push(*layout_id);
                }
            }
        }
        if changed_objects.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "property.unchanged".into(),
                    message: format!(
                        "SETENTITYPROPERTY: {key} already has the requested value on every \
                         selected viewport"
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let mut before_rows: BTreeMap<LayoutId, Option<LayoutRow>> = BTreeMap::new();
        let mut layout_changes: Vec<(LayoutId, Option<LayoutRow>)> =
            Vec::with_capacity(changed_layouts.len());
        for layout_id in &changed_layouts {
            let Some(viewports) = staged.remove(layout_id) else {
                continue;
            };
            before_rows.insert(*layout_id, layout_row(&candidate, *layout_id));
            let name = candidate
                .layout(*layout_id)
                .map(|layout| layout.name.clone())
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "layout.unknown_id: this drawing has no layout with id {}",
                        layout_id.0
                    ))
                })?;
            let row = LayoutRow {
                layout: Layout {
                    id: *layout_id,
                    name,
                    viewports,
                },
                plot: candidate.plot_settings(*layout_id).cloned(),
            };
            layout_changes.push((*layout_id, Some(row)));
        }
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "set viewport property",
            transaction,
            &[],
            Vec::new(),
            &[],
            &[],
            &layout_changes,
        )?;
        let mut layout_patches = Vec::with_capacity(changed_layouts.len());
        for layout_id in &changed_layouts {
            let before = before_rows.remove(layout_id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "SETENTITYPROPERTY: missing before row for layout {}",
                    layout_id.0
                ))
            })?;
            let after = layout_row(&candidate, *layout_id);
            layout_patches.push(layout_patch(*layout_id, before, after));
        }
        let count = changed_objects.len();
        self.publish_layout_record(
            document_id,
            candidate,
            transaction,
            &format!("set {key}"),
            layout_patches,
        )?;
        Ok(CommandOutcome {
            objects: changed_objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.property.set".into(),
                message: format!(
                    "SETENTITYPROPERTY: set {key} on {count} viewport(s); the flag is stored on \
                     the layout viewport row and the frame entity stays linked"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
