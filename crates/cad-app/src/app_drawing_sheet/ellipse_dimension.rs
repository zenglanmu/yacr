//! Geometry validation and paper planning for `DRAWSMARTDIM` on a model ELLIPSE.
//!
//! A full ellipse facing the active view is dimensioned by its major-axis
//! diameter: `Ø<2·|major_axis|>.2f` text, with a leader LINE from the projected
//! positive major-axis endpoint to a text anchor pushed 4 mm outward along the
//! paper major-axis direction.

use super::invalid;
use super::sheet_w::radial_dimension_entities;
use crate::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{LayoutId, Point3};

/// The paper-space geometry of one ellipse major-diameter dimension.
pub(crate) struct EllipseMajorPlanned {
    pub(crate) paper_major: (f64, f64),
    pub(crate) anchor: (f64, f64),
    pub(crate) diameter: f64,
}

/// Paper offset of the ellipse text anchor from the major-axis endpoint, in
/// millimetres.
const ELLIPSE_TEXT_OFFSET: f64 = 4.0;

/// Validate a model `ELLIPSE` like the CIRCLE/ARC paths (finite,
/// non-degenerate, full turn, facing the view, projected inside the view) and
/// plan its paper-space major-diameter annotation. `major_axis` stores the
/// half major axis as a vector; `ratio` is the minor/major semi-axis ratio.
/// The displayed diameter is the true model major diameter `2·|major_axis|`;
/// `plan_ellipse_major_dimension_with_diameter` is the same validation and
/// paper planning for a projected (tilted) ellipse, where `major_axis` is the
/// projected semi-major vector and the value text keeps the true model
/// diameter.
pub(crate) fn plan_ellipse_major_dimension(
    center: &Point3,
    normal: &Point3,
    major_axis: &Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
    viewport: &cad_representation::layout::ViewportTransform,
) -> CadResult<EllipseMajorPlanned> {
    let major =
        (major_axis.x * major_axis.x + major_axis.y * major_axis.y + major_axis.z * major_axis.z)
            .sqrt();
    plan_ellipse_major_dimension_with_diameter(
        center,
        normal,
        major_axis,
        ratio,
        start,
        sweep,
        major * 2.0,
        viewport,
    )
}

/// Validate an `ELLIPSE` and plan its paper-space major-diameter annotation
/// with an explicit displayed `true_diameter`. A tilted model ellipse passes
/// its projected semi-major vector as `major_axis` while the text keeps the
/// true model diameter; the facing DRAWSMARTDIM path calls
/// `plan_ellipse_major_dimension`, which passes `2·|major_axis|`.
pub(crate) fn plan_ellipse_major_dimension_with_diameter(
    center: &Point3,
    normal: &Point3,
    major_axis: &Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
    true_diameter: f64,
    viewport: &cad_representation::layout::ViewportTransform,
) -> CadResult<EllipseMajorPlanned> {
    if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the selected ELLIPSE has a non-finite centre",
        ));
    }
    let major =
        (major_axis.x * major_axis.x + major_axis.y * major_axis.y + major_axis.z * major_axis.z)
            .sqrt();
    if !(major.is_finite() && major > 1e-9) {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the selected ELLIPSE has a zero or non-finite major axis",
        ));
    }
    let diameter = true_diameter;
    if !(diameter.is_finite() && diameter > 0.0) {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the selected ELLIPSE has a non-finite major diameter",
        ));
    }
    if !(ratio.is_finite() && ratio > 0.0 && ratio <= 1.0) {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the selected ELLIPSE needs a finite ratio in (0, 1] (minor / major semi-axis)",
        ));
    }
    if !(start.is_finite() && sweep.is_finite()) {
        return Err(invalid(
            "drawsmartdim.degenerate",
            "the selected ELLIPSE has a non-finite start angle or sweep",
        ));
    }
    // Same full-turn rule as the display tessellator and AREA OBJECT: an
    // ellipse whose stored sweep is short of one full turn is an elliptical
    // arc and has no single major-axis diameter to annotate.
    if sweep.abs() < std::f64::consts::TAU - crate::FULL_TURN_TOLERANCE_RADIANS {
        return Err(invalid(
            "drawsmartdim.ellipse_partial",
            "DRAWSMARTDIM dimensions a full ELLIPSE; elliptical arcs are not implemented",
        ));
    }
    if !crate::app_drawing_items::normal_faces_view(normal) {
        return Err(invalid(
            "drawsmartdim.not_in_view",
            "the selected ELLIPSE does not face the active view",
        ));
    }
    let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
    let inside = |point: &Point3| {
        point.x >= min_x - 1e-9
            && point.x <= max_x + 1e-9
            && point.y >= min_y - 1e-9
            && point.y <= max_y + 1e-9
    };
    let paper_center = viewport.model_to_paper(*center);
    let paper_plus = viewport.model_to_paper(Point3 {
        x: center.x + major_axis.x,
        y: center.y + major_axis.y,
        z: center.z + major_axis.z,
    });
    let paper_minus = viewport.model_to_paper(Point3 {
        x: center.x - major_axis.x,
        y: center.y - major_axis.y,
        z: center.z - major_axis.z,
    });
    if !inside(&paper_center) {
        return Err(invalid(
            "drawsmartdim.outside_view",
            "the selected ELLIPSE centre does not project inside the active view",
        ));
    }
    if !inside(&paper_plus) || !inside(&paper_minus) {
        return Err(invalid(
            "drawsmartdim.outside_view",
            "the selected ELLIPSE major-axis endpoints do not project inside the active view",
        ));
    }
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    let offset = if length.is_finite() && length > 1e-9 {
        (
            dx / length * ELLIPSE_TEXT_OFFSET,
            dy / length * ELLIPSE_TEXT_OFFSET,
        )
    } else {
        // An in-plane ellipse always projects a non-zero major axis; keep a
        // deterministic anchor if a malformed out-of-plane axis collapses it.
        (ELLIPSE_TEXT_OFFSET, ELLIPSE_TEXT_OFFSET)
    };
    let paper_major = (paper_plus.x, paper_plus.y);
    let anchor = (paper_major.0 + offset.0, paper_major.1 + offset.1);
    Ok(EllipseMajorPlanned {
        paper_major,
        anchor,
        diameter,
    })
}

/// Build the two paper entities of one ellipse major-diameter dimension: one
/// leader LINE from the projected major-axis endpoint to the text anchor, plus
/// the `Ø<diameter>` text on the same annotation band as the circle/arc
/// dimensions. Returns the new entities and the `drawing.smart_dimension`
/// diagnostic message.
pub(crate) fn ellipse_major_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    planned: &EllipseMajorPlanned,
) -> (Vec<DbEntity>, String) {
    let entities = radial_dimension_entities(
        candidate,
        layout,
        planned.paper_major,
        planned.anchor,
        "Ø",
        planned.diameter,
    );
    let message = format!(
        "DRAWSMARTDIM: measured major diameter {:.2} model units on layout {} and wrote a \
         paper-space major-diameter annotation (angular smart dimensions are NOT IMPLEMENTED)",
        planned.diameter, layout.0
    );
    (entities, message)
}
