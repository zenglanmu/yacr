//! `VPCLIP`: replace (or refuse to remove) the clip boundary of the targeted
//! layout viewport.
//!
//! Both the rectangular and the polygonal form are **real** viewport clips, not
//! just stored data: `cad-representation` carries the boundary as a
//! [`cad_representation::layout::PaperClip`] and limits every primitive (lines,
//! meshes, images, conics) to it, including concave boundaries. There is no
//! "written but not drawable" residual left for these commands.
//!
//! # Targeting
//!
//! `parse_vpclip_argument` (`VPCLIP RECT …`) produces `viewport: None`, and so
//! does every other producer that has no explicit selection: the **session
//! `CVPORT` current viewport of the active paper layout** is clipped. A payload
//! with `Some(index)` — the explicit-index form — always wins over the marker.
//! The marker itself is session state ([`crate::command_id::extras`]) and is
//! never written by this command; the clip write below is one revision and one
//! undo step.
//!
//! # Refusals (nothing written, no revision, no undo entry)
//!
//! * `vpclip.paper_space_required` — the active space is not a paper layout;
//! * `vpclip.degenerate_rect` — a non-finite or inverted rectangle;
//! * `vpclip.degenerate_polygon` — fewer than three points, a non-finite
//!   coordinate, a repeated vertex, or a zero-area boundary;
//! * `vpclip.non_coplanar` — the points do not lie on one paper plane;
//! * `vpclip.self_intersecting` — two non-adjacent edges cross or touch;
//! * `vpclip.no_viewport` — the active layout has no viewport to clip;
//! * `vpclip.unknown_viewport` — an explicit index outside the viewport count;
//! * `vpclip.current_viewport_out_of_range` — a stale `CVPORT` marker (never
//!   clamped to the first viewport);
//! * `vpclip.ambiguous_triangle` — a three-point boundary on a viewport whose
//!   transform carries no translation, which is exactly the legacy
//!   `[a, b, view_center]` rectangle record; writing it would store a clip that
//!   reads back as a rectangle, so the write is refused instead (a four-or-more
//!   point boundary, or a viewport whose transform is translated, is
//!   unambiguous).
//!
//! # Residual
//!
//! * `VPCLIP OBJECT` implements the **closed straight-segment paper-space
//!   polyline** subset. Open polylines, bulged polylines, arcs/circles/
//!   ellipses/splines, and entities outside the active paper space are refused
//!   by name (`vpclip.object_*`); nothing is approximated. The selected
//!   boundary entity is kept (non-destructive).
//! * `VPCLIP DELETE` is a named refusal (`vpclip.delete_not_implemented`): a
//!   viewport row stores one current clip ring and no pre-clip rectangle, so
//!   restoring a "deleted" boundary would require inventing one.
//! * Viewport **holes** are still not modeled: one boundary per viewport.
//! * A clip write also updates the linked `AcDbViewport` frame entity's
//!   geometry to the new closed boundary ring in the same revision/undo step,
//!   so the drawn paper boundary matches what the representation clips to.

use super::*;

use cad_db::{DbEntity, Layout, LayoutRow};

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_layout::{layout_viewports, require_paper_space};
use crate::app_layout_geometry::validate_clip_polygon;
use crate::session_state::target_viewport;

impl Application {
    /// Handle `LayoutPayload::ClipRect`: one rectangular `VPCLIP` write.
    pub(super) fn clip_rect(
        &mut self,
        session: &SessionState,
        command: &Command,
        min: Point3,
        max: Point3,
        explicit: Option<usize>,
    ) -> CadResult<CommandOutcome> {
        // The paper-space refusal comes first, so a degenerate rectangle in
        // model space reports the space, not the numbers.
        require_paper_space(session, "vpclip")?;
        if !min.x.is_finite()
            || !min.y.is_finite()
            || !max.x.is_finite()
            || !max.y.is_finite()
            || min.x >= max.x
            || min.y >= max.y
        {
            return Err(CadError::InvalidInput(
                "vpclip.degenerate_rect: VPCLIP RECT needs finite minx < maxx and miny < maxy"
                    .into(),
            ));
        }
        let clip = vec![
            Point3 {
                x: min.x,
                y: min.y,
                z: 0.0,
            },
            Point3 {
                x: max.x,
                y: min.y,
                z: 0.0,
            },
            Point3 {
                x: max.x,
                y: max.y,
                z: 0.0,
            },
            Point3 {
                x: min.x,
                y: max.y,
                z: 0.0,
            },
        ];
        self.write_viewport_clip(
            session,
            command,
            explicit,
            clip,
            ClipReport {
                code: "vpclip.applied",
                spelling: "VPCLIP RECT",
                boundary: format!(
                    "the rectangle ({}, {})-({}, {})",
                    min.x, min.y, max.x, max.y
                ),
            },
        )
    }

    /// Handle `LayoutPayload::ClipPolygon`: one polygonal `VPCLIP` write.
    pub(super) fn clip_polygon(
        &mut self,
        session: &SessionState,
        command: &Command,
        points: &[Point3],
        explicit: Option<usize>,
    ) -> CadResult<CommandOutcome> {
        validate_clip_polygon(points, "vpclip")?;
        self.write_viewport_clip(
            session,
            command,
            explicit,
            points.to_vec(),
            ClipReport {
                code: "vpclip.applied_polygon",
                spelling: "VPCLIP",
                boundary: format!("a {}-point polygonal boundary", points.len()),
            },
        )
    }

    /// Handle `LayoutPayload::ClipObject`: use one selected closed
    /// straight-segment paper-space polyline as the new clip boundary.
    pub(super) fn clip_object(
        &mut self,
        session: &SessionState,
        command: &Command,
        explicit: Option<usize>,
    ) -> CadResult<CommandOutcome> {
        let layout_id = require_paper_space(session, "vpclip")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let references = session.selection.refs();
        let [reference] = references else {
            let count = references.len();
            return Err(CadError::InvalidInput(if count == 0 {
                "vpclip.object_no_selection: VPCLIP OBJECT needs exactly one selected closed \
                 straight-segment polyline in the active paper space; nothing is selected"
                    .into()
            } else {
                format!(
                    "vpclip.object_multiple_selection: VPCLIP OBJECT needs exactly one selected \
                     boundary object, got {count}; nothing was changed"
                )
            }));
        };
        if reference.document != document_id {
            return Err(CadError::InvalidInput(format!(
                "vpclip.object_wrong_document: selected object {} belongs to another document",
                reference.entity.0
            )));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(CadError::Unsupported(
                "vpclip.object_direct_only: block-instance members and sub-elements have no \
                 directly addressable paper-space identity and cannot define a viewport boundary"
                    .into(),
            ));
        }
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "vpclip.object_missing: selected entity {} does not exist in this drawing",
                reference.entity.0
            ))
        })?;
        if entity.space != SpaceId::Paper(layout_id) {
            return Err(CadError::InvalidInput(format!(
                "vpclip.object_wrong_space: entity {} is not in the active paper space of layout \
                 {}; the boundary object must live in the same layout as the viewport",
                entity.id.0, layout_id.0
            )));
        }
        let clip = match &entity.geometry {
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                if !*closed {
                    return Err(CadError::InvalidInput(format!(
                        "vpclip.object_open_polyline: entity {} is an open polyline; VPCLIP \
                         OBJECT needs a closed boundary",
                        entity.id.0
                    )));
                }
                if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                    return Err(CadError::Unsupported(format!(
                        "vpclip.object_bulge_not_implemented: entity {} has arc bulges; this \
                         build's VPCLIP OBJECT subset supports straight polyline segments only \
                         (arcs are not approximated), and nothing was written",
                        entity.id.0
                    )));
                }
                validate_clip_polygon(points, "vpclip")?;
                points.clone()
            }
            _ => {
                return Err(CadError::Unsupported(format!(
                    "vpclip.object_unsupported_geometry: entity {} is {}; VPCLIP OBJECT supports \
                     only a closed straight-segment polyline in paper space (arcs, circles, \
                     ellipses and splines are not approximated), and nothing was written",
                    entity.id.0, entity.object.type_key
                )))
            }
        };
        let point_count = clip.len();
        self.write_viewport_clip(
            session,
            command,
            explicit,
            clip,
            ClipReport {
                code: "vpclip.applied_object",
                spelling: "VPCLIP OBJECT",
                boundary: format!(
                    "the closed polyline of entity {} ({point_count} points, kept unchanged)",
                    entity.id.0
                ),
            },
        )
    }

    /// Handle `LayoutPayload::ClipDelete`: a named refusal — the viewport row
    /// stores one current clip ring and no pre-clip rectangle to restore.
    pub(super) fn clip_delete(
        &mut self,
        session: &SessionState,
        command: &Command,
        explicit: Option<usize>,
    ) -> CadResult<CommandOutcome> {
        let _ = command;
        require_paper_space(session, "vpclip")?;
        Err(CadError::Unsupported(format!(
            "vpclip.delete_not_implemented: VPCLIP DELETE would have to restore a rectangle from \
             before the clip, but a viewport row stores only its current clip ring and no \
             pre-clip boundary (persisting one would add a field and raise the archive minor); \
             nothing was changed{}",
            explicit
                .map(|index| format!(" (target viewport index {index})"))
                .unwrap_or_default()
        )))
    }

    /// The one clip write both `VPCLIP` forms share.
    ///
    /// `explicit` is the payload's zero-based viewport index (`None` = the
    /// session `CVPORT` current viewport). Everything that can refuse is checked
    /// before the candidate drawing is touched, so a refusal records no revision
    /// and no undo entry.
    fn write_viewport_clip(
        &mut self,
        session: &SessionState,
        command: &Command,
        explicit: Option<usize>,
        clip: Vec<Point3>,
        report: ClipReport<'_>,
    ) -> CadResult<CommandOutcome> {
        let layout_id = require_paper_space(session, "vpclip")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut viewports = layout_viewports(&drawing, layout_id)?;
        if viewports.is_empty() {
            return Err(CadError::Unsupported(format!(
                "vpclip.no_viewport: layout {} has no viewport to clip",
                layout_id.0
            )));
        }
        let index = target_viewport(
            layout_id,
            explicit,
            session.viewport_marker(layout_id),
            viewports.len(),
            "vpclip",
        )?;
        let viewport = &mut viewports[index];
        // A three-point boundary is only distinguishable from the legacy
        // `[a, b, view_center]` rectangle record by the transform translation
        // (see `cad_representation::layout`); refuse rather than store a clip
        // that would read back as a rectangle.
        let translation = &viewport.model_to_paper.matrix;
        let translated = [translation[0][3], translation[1][3], translation[2][3]]
            .iter()
            .any(|value| value.abs() > 1e-9);
        if clip.len() == 3 && !translated {
            return Err(CadError::InvalidInput(format!(
                "vpclip.ambiguous_triangle: viewport {index} of layout {} has a translation-free \
                 transform, so a three-point boundary would be read back as the legacy \
                 [a, b, view_center] rectangle; use four or more points",
                layout_id.0
            )));
        }
        viewport.clip = clip;
        let frame_id = viewport.frame;
        let before = layout_row(&drawing, layout_id);
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        // The linked frame entity draws the paper boundary: keep its polyline
        // geometry in step with the viewport row's clip in the same batch.
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut frame_patches = Vec::new();
        if let Some(frame_id) = frame_id {
            let before_frame = candidate.entity(frame_id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "VPCLIP: linked frame entity {} vanished",
                    frame_id.0
                ))
            })?;
            let mut after_frame = before_frame.clone();
            after_frame.geometry = SemanticGeometry::Polyline {
                points: viewports[index].clip.clone(),
                bulges: Vec::new(),
                closed: true,
                width: 0.0,
            };
            if after_frame != before_frame {
                entity_changes.push((frame_id, Some(after_frame.clone())));
                frame_patches.push(drawing_patch(
                    frame_id,
                    Some(before_frame),
                    Some(after_frame),
                ));
            }
        }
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
            "vpclip",
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[(layout_id, Some(row))],
        )?;
        let after = layout_row(&candidate, layout_id);
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "vpclip".to_string(),
                patches: frame_patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: vec![layout_patch(layout_id, before, after)],
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: frame_id.map(|id| vec![ObjectId(id.0)]).unwrap_or_default(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: report.code.into(),
                message: format!(
                    "{}: replaced the clip of viewport {index} of layout {} with {}; the \
                     representation layer clips that viewport to the polygon; the target came \
                     from {} and the CVPORT marker itself was not written{}",
                    report.spelling,
                    layout_id.0,
                    report.boundary,
                    if explicit.is_some() {
                        "the explicit payload index, which overrides CVPORT"
                    } else {
                        "the session CVPORT current viewport"
                    },
                    if frame_id.is_some() {
                        "; the linked AcDbViewport frame boundary was updated in the same step"
                    } else {
                        ""
                    }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// What one clip write reports: its stable code, the selector spelling and the
/// boundary description (`VPCLIP RECT` and the polygonal form share the write).
struct ClipReport<'a> {
    code: &'a str,
    spelling: &'a str,
    boundary: String,
}
