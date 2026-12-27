//! `DETAILVIEW POLY x1 y1 x2 y2 ...`: the simple-polygon detail boundary.
//!
//! The `POLY` keyword is case-insensitive. After it come an even number of at
//! least six finite model values, read in pairs as `(x, y)` vertices in input
//! order; the last vertex closes back to the first. Polygon validity (simple,
//! non-degenerate, non-overlapping) is checked by the drawing command.

/// Parse the `POLY` detail boundary from the whitespace-split argument words
/// (the first word is the `POLY` keyword).
pub(crate) fn parse_detail_poly_argument(
    words: &[&str],
    text: &str,
    scale: Option<f64>,
) -> Result<cad_app::DetailViewInput, String> {
    let values = &words[1..];
    let numbers: Vec<f64> = values
        .iter()
        .filter_map(|word| word.parse::<f64>().ok())
        .collect();
    if values.len() < 6
        || !values.len().is_multiple_of(2)
        || numbers.len() != values.len()
        || !numbers.iter().all(|value| value.is_finite())
    {
        return Err(format!(
            "drawing.detail_argument: DETAILVIEW POLY takes an even list of at least six finite \
             model values (x1 y1 x2 y2 ...), optionally followed by SCALE <factor>; got {text}"
        ));
    }
    let vertices: Vec<[f64; 2]> = numbers.as_chunks::<2>().0.to_vec();
    Ok(cad_app::DetailViewInput::Poly { vertices, scale })
}
