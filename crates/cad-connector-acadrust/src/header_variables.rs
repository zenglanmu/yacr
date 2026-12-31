//! Shared value rules for the DXF/DWG header variables this build models in
//! the document and session (`$CECOLOR`, `$CELTYPE`, `$CELWEIGHT`,
//! `$TEXTSTYLE`, `$TEXTSIZE`, `$LTSCALE`, `$INSUNITS`, `$INSBASE`, `$LIMMIN`,
//! `$LIMMAX`).
//!
//! The import direction reads an acadrust header into the document's
//! [`cad_db::DocumentFileSettings`] seed (and the three vector header values
//! into the database); the export direction writes the stored values back into
//! an acadrust header. Both directions go through the pure mappings below so a
//! token/ACI/code mapping can never drift between the two.
//!
//! Only values the model can represent are mapped. A source value outside the
//! model (a true-colour `$CECOLOR`, an unknown `$CELTYPE`, a non-positive
//! `$TEXTSIZE`, a `$CELWEIGHT` outside the DXF weight table) returns `None` and
//! the caller reports it by name and keeps the documented default instead of
//! guessing or clamping.

/// The DXF `$CELWEIGHT` hundredths-of-millimetre table the acadrust DXF writer
/// accepts (it silently falls back to `ByLayer` outside this list). Mirrored
/// here so the exporter can name an unrepresentable stored token in its report
/// instead of relying on that silent fallback.
pub(crate) const CELWEIGHT_CODES: [i16; 54] = [
    0, 5, 9, 13, 14, 15, 16, 18, 20, 23, 25, 30, 35, 40, 45, 50, 53, 55, 60, 65, 70, 75, 78, 80,
    85, 90, 95, 100, 103, 105, 109, 112, 118, 120, 125, 130, 135, 140, 145, 150, 155, 158, 160,
    165, 170, 175, 180, 185, 190, 195, 200, 205, 209, 211,
];

/// The symbolic `CELTYPE` tokens the session model accepted before the table
/// lookup (built in `ByLayer`/`ByBlock` linetypes).
pub(crate) const SYMBOLIC_LINETYPES: [&str; 2] = ["ByLayer", "ByBlock"];

/// The documented default `TEXTSTYLE` name (and the Standard style every
/// drawing is expected to carry).
pub(crate) const DEFAULT_TEXT_STYLE: &str = "Standard";

/// `$CECOLOR`: acadrust `Color` → the session's ACI token (`0` ByBlock,
/// `1..=255` an ACI index, `256` ByLayer).
///
/// True colour (`Color::Rgb`) and `Color::None` (ACI 257) are not part of the
/// ACI token this build stores, so they return `None` and are reported instead
/// of being approximated to a palette entry.
pub(crate) fn header_color_aci(color: &acadrust::Color) -> Option<i16> {
    match color {
        acadrust::Color::ByLayer => Some(256),
        acadrust::Color::ByBlock => Some(0),
        acadrust::Color::Index(index) if *index <= 255 => Some(i16::from(*index)),
        _ => None,
    }
}

/// The inverse of [`header_color_aci`] for an in-range stored ACI.
pub(crate) fn acadrust_color(aci: i16) -> Option<acadrust::Color> {
    match aci {
        0 => Some(acadrust::Color::ByBlock),
        1..=255 => Some(acadrust::Color::Index(aci as u8)),
        256 => Some(acadrust::Color::ByLayer),
        _ => None,
    }
}

/// `$CELWEIGHT`: DXF group 370 code → the session's canonical token.
///
/// `-3`/`-2`/`-1` are `Default`/`ByBlock`/`ByLayer`; a code in the DXF weight
/// table is printed as its millimetres (`25` → `"0.25"`). Any other code
/// returns `None` (reported, not clamped).
pub(crate) fn header_lineweight_token(code: i16) -> Option<String> {
    match code {
        -3 => Some("Default".to_string()),
        -2 => Some("ByBlock".to_string()),
        -1 => Some("ByLayer".to_string()),
        code if CELWEIGHT_CODES.contains(&code) => Some(format!("{:.2}", f64::from(code) / 100.0)),
        _ => None,
    }
}

/// `$CELWEIGHT`: the stored token → DXF group 370 code.
///
/// A canonical millimetre token (`"0.25"`) maps to its hundredths code; the
/// symbolic tokens map to `-1`/`-2`/`-3`. A token outside the DXF table returns
/// `None` so the exporter names it and leaves the writer default.
pub(crate) fn header_lineweight_code(token: &str) -> Option<i16> {
    let token = token.trim();
    if token.eq_ignore_ascii_case("ByLayer") {
        return Some(-1);
    }
    if token.eq_ignore_ascii_case("ByBlock") {
        return Some(-2);
    }
    if token.eq_ignore_ascii_case("Default") {
        return Some(-3);
    }
    let millimetres: f64 = token.parse().ok()?;
    if !millimetres.is_finite() || millimetres < 0.0 {
        return None;
    }
    let scaled = millimetres * 100.0;
    let code = scaled.round() as i16;
    if (scaled - f64::from(code)).abs() > 1e-4 || !CELWEIGHT_CODES.contains(&code) {
        return None;
    }
    Some(code)
}

/// The stored current-token shape `DocumentFileSettings::validate` accepts
/// (non-empty, at most [`cad_db::CURRENT_TOKEN_MAX_CHARS`] characters, no
/// control characters).
pub(crate) fn valid_current_token(value: &str) -> bool {
    !value.is_empty()
        && value.chars().count() <= cad_db::CURRENT_TOKEN_MAX_CHARS
        && !value.chars().any(char::is_control)
}
