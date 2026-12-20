//! `MVIEW`: append one paper viewport to the active layout, or change one
//! existing viewport's stored state.
//!
//! Two shapes are supported and both are one `set_layout_viewports` write, one
//! revision and one undo step:
//!
//! * **two corner points** — the axis-aligned `min`/`max` rectangle
//!   (`mview.created`), stored as the documented four paper corners;
//! * **three or more points** — a polygonal (non-rectangular) boundary
//!   (`mview.created_polygon`), stored verbatim as
//!   [`cad_db::PaperViewport::clip`].
//!
//! Both shapes are **drawn**: `cad-representation` resolves a simple polygon
//! clip (concave boundaries included) and limits every primitive to it, so the
//! polygonal viewport is a real viewport rather than stored-only data.
//!
//! Both follow the importer's paper→model convention with `model_per_paper =
//! 1.0` and translation `-paper_center`, so the model origin sits at the clip
//! envelope's centre. Degenerate, non-coplanar and self-intersecting polygons are
//! refused before anything mutates.
//!
//! A three-point boundary whose envelope centre is the paper origin would be
//! stored with a zero translation, which is exactly the legacy
//! `[a, b, view_center]` rectangle record; that one shape is refused
//! (`mview.ambiguous_triangle`) instead of storing a clip that reads back as a
//! rectangle.
//!
//! # Viewport state options (`MVIEW LOCK|UNLOCK`, `MVIEW HIDEPLOT ON|OFF`,
//! `MVIEW ON|OFF`)
//!
//! `MVIEW LOCK [<index>]` / `MVIEW UNLOCK [<index>]` write
//! [`cad_db::PaperViewport::locked`] and `MVIEW HIDEPLOT ON|OFF [<index>]`
//! writes [`cad_db::PaperViewport::hide_plot`]; `MVIEW ON|OFF [<index>]`
//! writes [`cad_db::PaperViewport::off`] on the targeted viewport row
//! (the session `CVPORT` current viewport, or the explicit zero-based index).
//! `hide_plot` is the flag the plot narrow rule already reads, so a
//! `MVIEW HIDEPLOT ON` viewport contributes neither its model content nor its
//! frame to `build_paper_space_plot`; `off` hides only the model content seen
//! through the viewport while the frame stays visible; `locked` is enforced by `VPSCALE` /
//! `ALIGNSPACE`. Each write is one validated `set_layout_viewports` call (one
//! revision, one undo step) and an already-matching value is `mview.unchanged`
//! with no revision.
//!
//! Options with no backing field in this build (`SHADEPLOT`, `Fit`, `Restore`,
//! `LAyer`, `OBJECT`) are named refusals from the argument parser rather than
//! stored guesses — see
//! `parse_mview_command` in `cad-ui-core`.
//!
//! # Residual
//!
//! Viewport **holes** are still not modeled (one boundary per viewport); the
//! command reports that as `mview.no_holes`.

use super::*;

use cad_db::PaperViewport;

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_layout::{layout_viewports, require_paper_space};
use crate::app_layout_geometry::{clip_center, validate_clip_polygon};
use crate::session_state::target_viewport;

impl Application {
    /// Dispatch one `MVIEW` payload: a `Points` payload creates a viewport,
    /// while `Layout(ViewportState { .. })` writes the stored state options.
    ///
    /// The rectangle is a paper-space axis-aligned `min`/`max` pair (not
    /// canonicalised: the caller must give `minx < maxx` and `miny < maxy`).
    /// Three or more points are a closed polygon in the given order.
    pub(crate) fn mview(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match &command.payload {
            CommandPayload::Layout(payload) => match payload.as_ref() {
                LayoutPayload::ViewportState {
                    locked,
                    hide_plot,
                    off,
                    viewport,
                } => {
                    self.mview_viewport_state(session, command, *locked, *hide_plot, *off, *viewport)
                }
                _ => Err(CadError::InvalidInput(
                    "mview.invalid_payload: MVIEW takes viewport corners or a ViewportState \
                     layout payload"
                        .into(),
                )),
            },
            CommandPayload::Points(points) => self.mview_create(session, command, points),
            _ => Err(CadError::InvalidInput(
                "mview.invalid_rect: MVIEW needs exactly two corner points or three or more \
                 polygon points (or LOCK|UNLOCK|HIDEPLOT ON|OFF|ON|OFF)"
                    .into(),
            )),
        }
    }

    /// Create one paper viewport from a typed two-corner rectangle **or** a
    /// polygonal boundary.
    fn mview_create(
        &mut self,
        session: &SessionState,
        command: &Command,
        points: &[Point3],
    ) -> CadResult<CommandOutcome> {
        let layout_id = require_paper_space(session, "mview")?;
        let (clip, description, created_code) = match points {
            [min, max] => {
                if !min.x.is_finite()
                    || !min.y.is_finite()
                    || !max.x.is_finite()
                    || !max.y.is_finite()
                    || min.x >= max.x
                    || min.y >= max.y
                {
                    return Err(CadError::InvalidInput(
                        "mview.invalid_rect: MVIEW needs finite minx < maxx and miny < maxy".into(),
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
                let description = format!(
                    "the paper rectangle ({}, {})-({}, {})",
                    min.x, min.y, max.x, max.y
                );
                (clip, description, "mview.created")
            }
            _ if points.len() >= 3 => {
                validate_clip_polygon(points, "mview")?;
                let description = format!("a {}-point polygonal boundary", points.len());
                (points.to_vec(), description, "mview.created_polygon")
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "mview.invalid_rect: MVIEW needs exactly two corner points or three or more \
                     polygon points"
                        .into(),
                ))
            }
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let old_viewports = layout_viewports(&drawing, layout_id)?;
        let mut viewports = old_viewports.clone();
        let paper_center = clip_center(&clip).ok_or_else(|| {
            CadError::InvalidInput(
                "mview.invalid_rect: the MVIEW boundary has no finite paper extent".into(),
            )
        })?;
        // The stored transform translation is `-paper_center`; a three-point
        // boundary centred on the paper origin would therefore land on the
        // legacy `[a, b, view_center]` encoding (see
        // `cad_representation::layout`) and read back as a rectangle.
        if clip.len() == 3 && paper_center.x.abs() <= 1e-9 && paper_center.y.abs() <= 1e-9 {
            return Err(CadError::InvalidInput(
                "mview.ambiguous_triangle: a three-point boundary centred on the paper origin \
                 would be stored with a zero transform translation, which is the legacy \
                 [a, b, view_center] rectangle encoding; use four or more points"
                    .into(),
            ));
        }
        let mut matrix = Transform3::identity().matrix;
        matrix[0][0] = 1.0;
        matrix[1][1] = 1.0;
        matrix[0][3] = -paper_center.x;
        matrix[1][3] = -paper_center.y;
        viewports.push(PaperViewport {
            clip,
            model_to_paper: Transform3 { matrix },
            completeness: Completeness::Complete,
            layer_overrides: std::collections::BTreeMap::new(),
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
        });
        let index = viewports.len() - 1;
        let transaction = next_transaction_id();
        let (change_set, frame_ids) = self.publish_layout_viewports_with_frames(
            document_id,
            drawing,
            layout_id,
            &old_viewports,
            viewports,
            session,
            transaction,
            "mview",
            &[index],
        )?;
        Ok(CommandOutcome {
            objects: frame_ids.iter().map(|id| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![
                Diagnostic {
                    object: None,
                    code: created_code.into(),
                    message: format!(
                        "MVIEW: appended viewport {index} to layout {} with {description}",
                        layout_id.0
                    ),
                },
                Diagnostic {
                    object: None,
                    code: "mview.no_holes".into(),
                    message: format!(
                        "MVIEW: viewport {index} is one boundary with no holes; viewport holes \
                         are NOT IMPLEMENTED"
                    ),
                },
            ],
            measurement: None,
            point_report: None,
        })
    }

    /// `MVIEW LOCK|UNLOCK` / `MVIEW HIDEPLOT ON|OFF` / `MVIEW ON|OFF`: write
    /// one stored viewport-row state flag.
    ///
    /// The target is the explicit zero-based index when the payload carries
    /// one, otherwise the session `CVPORT` current viewport of the active paper
    /// layout (a stale marker is refused by name, never clamped). Nothing is
    /// written when the value would not change (`mview.unchanged`, no revision
    /// and no undo entry).
    fn mview_viewport_state(
        &mut self,
        session: &SessionState,
        command: &Command,
        locked: Option<bool>,
        hide_plot: Option<bool>,
        off: Option<bool>,
        explicit: Option<usize>,
    ) -> CadResult<CommandOutcome> {
        if locked.is_none() && hide_plot.is_none() && off.is_none() {
            return Err(CadError::InvalidInput(
                "mview.invalid_payload: MVIEW viewport state needs a locked, hide_plot or off \
                 value"
                .into(),
            ));
        }
        let layout_id = require_paper_space(session, "mview")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut viewports = layout_viewports(&drawing, layout_id)?;
        if viewports.is_empty() {
            return Err(CadError::Unsupported(format!(
                "mview.no_viewport: layout {} has no viewport to configure",
                layout_id.0
            )));
        }
        let index = target_viewport(
            layout_id,
            explicit,
            session.viewport_marker(layout_id),
            viewports.len(),
            "mview",
        )?;
        let viewport = &mut viewports[index];
        let mut changed = false;
        if let Some(value) = locked {
            if viewport.locked != value {
                viewport.locked = value;
                changed = true;
            }
        }
        if let Some(value) = hide_plot {
            if viewport.hide_plot != value {
                viewport.hide_plot = value;
                changed = true;
            }
        }
        if let Some(value) = off {
            if viewport.off != value {
                viewport.off = value;
                changed = true;
            }
        }
        if !changed {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "mview.unchanged".into(),
                    message: format!(
                        "MVIEW: viewport {index} of layout {} already stores the requested \
                         state; no transaction was opened",
                        layout_id.0
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let frame = viewport.frame;
        let (code, description) = match (locked, hide_plot, off) {
            (Some(true), None, None) => ("mview.locked", "display locked"),
            (Some(false), None, None) => ("mview.unlocked", "display unlocked"),
            (None, Some(true), None) => ("mview.hide_plot_set", "hide plot set"),
            (None, Some(false), None) => ("mview.hide_plot_cleared", "hide plot cleared"),
            (None, None, Some(true)) => ("mview.off", "viewport content switched off"),
            (None, None, Some(false)) => ("mview.on", "viewport content switched on"),
            _ => ("mview.viewport_state", "viewport state updated"),
        };
        let before = layout_row(&drawing, layout_id);
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set =
            candidate.set_layout_viewports(layout_id, viewports, transaction, "mview")?;
        let after = layout_row(&candidate, layout_id);
        self.publish_layout_record(
            document_id,
            candidate,
            transaction,
            "mview",
            vec![layout_patch(layout_id, before, after)],
        )?;
        Ok(CommandOutcome {
            objects: frame.map(|id| vec![ObjectId(id.0)]).unwrap_or_default(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: code.into(),
                message: format!(
                    "MVIEW: {description} on viewport {index} of layout {} (target came from {}); \
                     the flag is stored on the viewport row and the linked AcDbViewport frame was \
                     left linked",
                    layout_id.0,
                    if explicit.is_some() {
                        "the explicit payload index, which overrides CVPORT"
                    } else {
                        "the session CVPORT current viewport"
                    }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
