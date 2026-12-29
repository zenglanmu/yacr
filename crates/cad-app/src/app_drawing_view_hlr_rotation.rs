//! In-paper rotation of a `DRAWVIEW ... HIDDEN` pair.
//!
//! `DRAWVIEW <orthographic> ... HIDDEN ROTATE <deg>` spins every copied row of
//! both the visible (`VIEW_<dir>`) and hidden (`VIEW_HIDDEN_<dir>`) layers
//! about the centre of their **combined** pre-rotation projected bounds. The
//! two layers keep their layer/space/id/draw_order/type_key; only the geometry
//! is transformed. The caller re-fits the view to the combined rotated bounds,
//! and the rotation record is stored under the visible layer's id so
//! `DRAWMODELITEMS` applies the same mapping for a selection on either layer.

use cad_db::DbEntity;
use cad_domain::{CadError, CadResult, Transform3};

/// Rotate `copies` (the visible + hidden rows of one HIDDEN view) about the
/// centre of their combined pre-rotation bounds. Returns the recorded
/// `(degrees, (center_x, center_y))` when `rotate_angle` is `Some`; `None`
/// leaves the rows untouched (the caller passes `None` for an omitted rotation
/// or `ROTATE 0`).
pub(crate) fn rotate_hidden_copies(
    copies: &mut [DbEntity],
    rotate_angle: Option<f64>,
) -> CadResult<Option<(f64, (f64, f64))>> {
    let Some(degrees) = rotate_angle else {
        return Ok(None);
    };
    let (min, max) = crate::app_drawing_view::bounds_of(copies).ok_or_else(|| {
        CadError::InvalidInput(
            "drawing.view_empty: the hidden-line view has no drawable geometry".to_string(),
        )
    })?;
    let center_x = (min.x + max.x) * 0.5;
    let center_y = (min.y + max.y) * 0.5;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = cos;
    matrix[0][1] = -sin;
    matrix[0][3] = center_x - cos * center_x + sin * center_y;
    matrix[1][0] = sin;
    matrix[1][1] = cos;
    matrix[1][3] = center_y - sin * center_x - cos * center_y;
    let rotation = Transform3 { matrix };
    for entity in copies.iter_mut() {
        entity.geometry = cad_db::transform_geometry(&entity.geometry, &rotation)?;
    }
    Ok(Some((degrees, (center_x, center_y))))
}
