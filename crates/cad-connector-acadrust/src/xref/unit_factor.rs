//! Source-unit → host-unit conversion for external references.
//!
//! `$INSUNITS` is mapped to [`cad_domain::Unit`] by the importer; attaching a
//! referenced drawing multiplies the placement scale by the factor that
//! converts one source unit into one host drawing unit. Unknown units
//! (`Unit::DrawingUnits`) have no ratio: the caller uses factor `1` and reports
//! that the units are unknown instead of guessing millimetres or metres.

use cad_domain::Unit;

/// Metres represented by one coordinate unit, or `None` for an unknown unit.
pub fn metres_per_unit(unit: Unit) -> Option<f64> {
    match unit {
        Unit::Millimeter => Some(0.001),
        Unit::Centimeter => Some(0.01),
        Unit::Meter => Some(1.0),
        Unit::Inch => Some(0.0254),
        Unit::Foot => Some(0.3048),
        Unit::DrawingUnits => None,
    }
}

/// The factor that converts a length in the referenced drawing's source units
/// into the host drawing's units (`source metres / host metres`).
///
/// Returns `None` when either side is unknown (`Unit::DrawingUnits`) or the
/// computed ratio is not finite and positive; the caller must then keep the
/// scale at factor `1` and report the unknown units.
pub fn xref_unit_factor(source: Unit, host: Unit) -> Option<f64> {
    let source_metres = metres_per_unit(source)?;
    let host_metres = metres_per_unit(host)?;
    let factor = source_metres / host_metres;
    (factor.is_finite() && factor > 0.0).then_some(factor)
}

/// Stable lower-case token for one unit (diagnostics and wire text).
pub fn xref_unit_token(unit: Unit) -> &'static str {
    match unit {
        Unit::DrawingUnits => "drawing-units",
        Unit::Millimeter => "mm",
        Unit::Centimeter => "cm",
        Unit::Meter => "m",
        Unit::Inch => "in",
        Unit::Foot => "ft",
    }
}
