//! `MVIEW`: append one paper viewport to the active layout.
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
//! # Residual
//!
//! Viewport **holes** are still not modeled (one boundary per viewport); the
//! command reports that as `mview.no_holes`.

use super::*;

use cad_db::PaperViewport;

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_layout::{layout_viewports, require_paper_space};
use crate::app_layout_geometry::{clip_center, validate_clip_polygon};

impl Application {
    /// Create one paper viewport from a typed two-corner rectangle **or** a
    /// polygonal boundary.
    ///
    /// The rectangle is a paper-space axis-aligned `min`/`max` pair (not
    /// canonicalised: the caller must give `minx < maxx` and `miny < maxy`).
    /// Three or more points are a closed polygon in the given order.
    pub(crate) fn mview(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let layout_id = require_paper_space(session, "mview")?;
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(
                "mview.invalid_rect: MVIEW needs exactly two corner points or three or more \
                 polygon points"
                    .into(),
            ));
        };
        let (clip, description, created_code) = match points.as_slice() {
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
                (points.clone(), description, "mview.created_polygon")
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
}
