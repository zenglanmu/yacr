//! `DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]`: the elliptical detail
//! boundary, optionally rotated.
//!
//! The `ELLIPSE` keyword is case-insensitive. After it come four or five
//! finite model values: the centre `cx cy`, the two positive semi-axes `rx`
//! and `ry`, and optionally the rotation of those axes in degrees
//! (counter-clockwise about the model +Z axis). Omitting the angle means `0`,
//! the historical axis-aligned ellipse. Any finite angle is accepted (negative
//! and over a full turn included); the host normalises the angle and rejects
//! non-finite payload values.

/// Parse the `ELLIPSE` detail boundary from the whitespace-split argument words
/// (the first word is the `ELLIPSE` keyword).
pub(crate) fn parse_detail_ellipse_argument(
    words: &[&str],
    text: &str,
    scale: Option<f64>,
) -> Result<cad_app::DetailViewInput, String> {
    let values = &words[1..];
    let numbers: Vec<f64> = values
        .iter()
        .filter_map(|word| word.parse::<f64>().ok())
        .collect();
    if !matches!(values.len(), 4 | 5)
        || numbers.len() != values.len()
        || !numbers.iter().all(|value| value.is_finite())
        || numbers[2] <= 0.0
        || numbers[3] <= 0.0
    {
        return Err(format!(
            "drawing.detail_argument: DETAILVIEW ELLIPSE takes four or five finite model values \
             (cx cy rx ry [angle-deg]) with rx > 0 and ry > 0, optionally followed by SCALE \
             <factor>; got {text}"
        ));
    }
    Ok(cad_app::DetailViewInput::Ellipse {
        center: [numbers[0], numbers[1]],
        rx: numbers[2],
        ry: numbers[3],
        angle_deg: numbers.get(4).copied().unwrap_or(0.0),
        scale,
    })
}
