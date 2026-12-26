//! Distance dimension for `DRAWSMARTDIM` on two parallel model `LINE`s.
//!
//! Two parallel lines have no acute angle to dimension; instead the model-space
//! perpendicular distance between them is written as an ordinary linear
//! dimension: a paper dimension line between the feet of the perpendicular,
//! two end ticks and the `{distance:.2}` value text, reusing
//! `linear_dimension_entities`. Collinear lines have zero distance and are
//! refused by name. Non-parallel pairs return `None` so the caller keeps the
//! existing two-line angle path untouched.

use super::invalid;
use super::sheet_w::linear_dimension_entities;
use crate::app_drawing::next_transaction_id;
use crate::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{EntityId, LayoutId, ObjectId, Point3};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// Magnitude of `cross(unit d1, unit d2)` (the sine of the angle) at or below
/// which the two lines are parallel. Same tolerance as the angle path's
/// `ANGLE_PARALLEL_EPS` (1e-6) in `app_drawing_items.rs`.
const PARALLEL_CROSS_EPS: f64 = 1e-6;
/// Model-space distance at or below which two parallel lines are collinear.
const COLLINEAR_EPS: f64 = 1e-9;

/// The paper-space dimension line endpoints and the model distance of one
/// parallel-lines dimension.
pub(crate) struct ParallelLinesPlanned {
    pub(crate) a: (f64, f64),
    pub(crate) b: (f64, f64),
    pub(crate) distance: f64,
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn length(v: Point3) -> f64 {
    dot(v, v).sqrt()
}

/// Decide whether two validated model `LINE`s are parallel and, if they are,
/// plan their distance annotation. `Ok(None)` means the pair is not parallel
/// and must go through the existing two-line angle path.
///
/// `u = unit(end - start)` of each line; `a1` is line 1's start and `b2` line
/// 2's start. The perpendicular distance is `d = |cross(u1, b2 - a1)|`; the
/// perpendicular foot on line 2 is
/// `foot = b2 + u2 * dot(a1 - b2, u2)` (a point of line 2 with `a1 - foot`
/// perpendicular to the line). The paper dimension line runs from
/// `model_to_paper(a1)` to `model_to_paper(foot)`.
pub(crate) fn plan_parallel_line_dimension(
    first: (Point3, Point3),
    second: (Point3, Point3),
    viewport: &cad_representation::layout::ViewportTransform,
) -> CadResult<Option<ParallelLinesPlanned>> {
    let (a1, b1) = first;
    let (a2, b2) = second;
    let d1 = sub(b1, a1);
    let d2 = sub(b2, a2);
    let l1 = length(d1);
    let l2 = length(d2);
    if !(l1.is_finite() && l1 > 1e-9) || !(l2.is_finite() && l2 > 1e-9) {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "a selected LINE has zero or non-finite model length",
        ));
    }
    let u1 = Point3 {
        x: d1.x / l1,
        y: d1.y / l1,
        z: d1.z / l1,
    };
    let u2 = Point3 {
        x: d2.x / l2,
        y: d2.y / l2,
        z: d2.z / l2,
    };
    let sine = length(cross(u1, u2));
    if !sine.is_finite() {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the two LINEs have no finite relative direction",
        ));
    }
    // Non-parallel pairs keep the existing angle dimension path verbatim.
    if sine > PARALLEL_CROSS_EPS {
        return Ok(None);
    }
    let distance = length(cross(u1, sub(b2, a1)));
    if !distance.is_finite() {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the two parallel LINEs do not have a finite distance",
        ));
    }
    if distance <= COLLINEAR_EPS {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the two lines are collinear; their distance is zero",
        ));
    }
    // Perpendicular foot of line 1's start on line 2's infinite support line.
    let along = dot(sub(a1, b2), u2);
    let foot = Point3 {
        x: b2.x + u2.x * along,
        y: b2.y + u2.y * along,
        z: b2.z + u2.z * along,
    };
    let a_paper = viewport.model_to_paper(a1);
    let b_paper = viewport.model_to_paper(foot);
    let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
    let inside = |point: &Point3| {
        point.x >= min_x - 1e-9
            && point.x <= max_x + 1e-9
            && point.y >= min_y - 1e-9
            && point.y <= max_y + 1e-9
    };
    if !inside(&a_paper) || !inside(&b_paper) {
        return Err(invalid(
            "drawsmartdim.outside_view",
            "the perpendicular distance between the two parallel LINEs does not project inside \
             the active view",
        ));
    }
    Ok(Some(ParallelLinesPlanned {
        a: (a_paper.x, a_paper.y),
        b: (b_paper.x, b_paper.y),
        distance,
    }))
}

/// Build the four paper entities of one parallel-lines distance dimension by
/// reusing the linear dimension writer (dimension line, two end ticks, value
/// text; layer 0, paper space, draw orders 100..=103). Returns the entities and
/// the `drawing.smart_dimension` diagnostic message.
pub(crate) fn parallel_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    planned: &ParallelLinesPlanned,
) -> (Vec<DbEntity>, String) {
    let entities =
        linear_dimension_entities(candidate, layout, planned.a, planned.b, planned.distance);
    let message = format!(
        "DRAWSMARTDIM: measured distance {:.2} model units between two parallel lines on layout \
         {} and wrote a paper-space linear annotation",
        planned.distance, layout.0
    );
    (entities, message)
}

impl Application {
    /// Write the distance dimension for two parallel model `LINE`s in one
    /// transaction / one undo step. Called by `draw_smart_angle_dim` once the
    /// pair passed the shared two-line validation and was found parallel.
    pub(crate) fn draw_smart_parallel_dim(
        &mut self,
        command: &Command,
        layout: LayoutId,
        planned: ParallelLinesPlanned,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let mut candidate = self.drawing(document_id)?.clone();
        let transaction = next_transaction_id();
        let (entities, diagnostic_message) =
            parallel_dimension_entities(&mut candidate, layout, &planned);
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "drawsmartdim",
                transaction,
                &[],
                entity_changes,
                &[],
                &[],
                &[],
            )?;
        change_set.scope.header();
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawsmartdim".into(),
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
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.smart_dimension".into(),
                message: diagnostic_message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
