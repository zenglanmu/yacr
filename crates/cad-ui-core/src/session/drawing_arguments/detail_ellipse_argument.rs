//! `DETAILVIEW ELLIPSE cx cy rx ry`: the axis-aligned elliptical detail
//! boundary.
//!
//! The `ELLIPSE` keyword is case-insensitive. After it come exactly four
//! finite model values: the centre `cx cy` and the two positive semi-axes
//! `rx` and `ry` (no rotation; the axes are the model X/Y axes).

/// Parse the `ELLIPSE` detail boundary from the whitespace-split argument words
/// (the first word is the `ELLIPSE` keyword).
pub(crate) fn parse_detail_ellipse_argument(
    words: &[&str],
    text: &str,
) -> Result<cad_app::DetailViewInput, String> {
    let values = &words[1..];
    let numbers: Vec<f64> = values
        .iter()
        .filter_map(|word| word.parse::<f64>().ok())
        .collect();
    if values.len() != 4
        || numbers.len() != 4
        || !numbers.iter().all(|value| value.is_finite())
        || numbers[2] <= 0.0
        || numbers[3] <= 0.0
    {
        return Err(format!(
            "drawing.detail_argument: DETAILVIEW ELLIPSE takes four finite model values \
             (cx cy rx ry) with rx > 0 and ry > 0; got {text}"
        ));
    }
    Ok(cad_app::DetailViewInput::Ellipse {
        center: [numbers[0], numbers[1]],
        rx: numbers[2],
        ry: numbers[3],
    })
}
