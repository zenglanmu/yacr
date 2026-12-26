//! `GEOMCONSTRAINT <kind>` / `DIMCONSTRAINT <length>`: typed relation arguments.
//!
//! The geometry/selection rules live in `cad-app`; this module only parses the
//! closed kind vocabulary (and one positive length) and dispatches the typed
//! payload. An unknown kind, missing kind or invalid length is a named refusal
//! and never a default.

use cad_app::{
    CommandId, CommandPayload, ExtendedCommandId, SketchConstraint, SketchDimensionKind,
};

const SELECTOR: &str = "GEOMCONSTRAINT";

impl super::CadSession {
    pub(super) fn geomconstraint_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let kind = match parse_geomconstraint_kind(argument) {
            Ok(kind) => kind,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            SELECTOR,
            CommandId::Extended(ExtendedCommandId::GeomConstraint),
            CommandPayload::SketchConstraint(kind),
        )
    }
}

/// Parse the closed `GEOMCONSTRAINT <kind>` vocabulary (case-insensitive).
pub(crate) fn parse_geomconstraint_kind(argument: &str) -> Result<SketchConstraint, String> {
    Ok(match argument.trim().to_ascii_uppercase().as_str() {
        "COINCIDENT" | "COINCIDENTAL" => SketchConstraint::Coincident,
        "HORIZONTAL" | "H" => SketchConstraint::Horizontal,
        "VERTICAL" | "V" => SketchConstraint::Vertical,
        "PARALLEL" | "PAR" => SketchConstraint::Parallel,
        "PERPENDICULAR" | "PERP" => SketchConstraint::Perpendicular,
        "EQUAL" | "EQ" => SketchConstraint::Equal,
        "LENGTH" | "DIMENSION" | "DIM" => SketchConstraint::Length,
        "CONCENTRIC" | "CONC" => SketchConstraint::Concentric,
        "TANGENT" | "TAN" => SketchConstraint::Tangent,
        "MIDPOINT" | "MID" => SketchConstraint::Midpoint,
        "SYMMETRIC" | "SYM" => SketchConstraint::Symmetric,
        "FIX" | "FIXED" => SketchConstraint::Fix,
        "PIERCE" => SketchConstraint::Pierce,
        _ => {
            return Err(
                "constraint.unknown_kind: GEOMCONSTRAINT takes HORIZONTAL, VERTICAL, \
                 COINCIDENT, PARALLEL, PERPENDICULAR, EQUAL, LENGTH, CONCENTRIC, TANGENT, \
                 MIDPOINT, SYMMETRIC, FIX or PIERCE"
                    .to_string(),
            )
        }
    })
}

impl super::CadSession {
    /// `DIMCONSTRAINT <length>`: one positive driving length in drawing units.
    pub(super) fn dimconstraint_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let (kind, value) = match parse_dimconstraint_argument(argument) {
            Ok(parsed) => parsed,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "DIMCONSTRAINT",
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(kind, value),
        )
    }
}

/// Parse `DIMCONSTRAINT [LENGTH] <length>` / `DIMCONSTRAINT ANGULAR <degrees>`.
pub(crate) fn parse_dimconstraint_argument(
    argument: &str,
) -> Result<(SketchDimensionKind, f64), String> {
    let trimmed = argument.trim();
    if trimmed.is_empty() {
        return Err(
            "constraint.dimension_requires_value: DIMCONSTRAINT takes one length or ANGULAR <degrees>"
                .to_string(),
        );
    }
    let (kind, rest) = match trimmed
        .split_once(char::is_whitespace)
        .map(|(head, tail)| (head.to_ascii_uppercase(), tail.trim()))
    {
        Some((head, tail)) if head == "ANGULAR" || head == "ANGLE" => {
            (SketchDimensionKind::Angular, tail)
        }
        Some((head, tail)) if head == "LENGTH" || head == "LEN" => {
            (SketchDimensionKind::Length, tail)
        }
        Some((head, tail)) if head == "RADIUS" || head == "RAD" => {
            (SketchDimensionKind::Radius, tail)
        }
        Some((head, tail)) if head == "DIAMETER" || head == "DIA" => {
            (SketchDimensionKind::Diameter, tail)
        }
        Some((head, tail)) if head == "HDIST" || head == "HORIZONTAL_DISTANCE" => {
            (SketchDimensionKind::HorizontalDistance, tail)
        }
        Some((head, tail)) if head == "VDIST" || head == "VERTICAL_DISTANCE" => {
            (SketchDimensionKind::VerticalDistance, tail)
        }
        Some((head, tail)) if head == "COORDX" || head == "XCOORD" => {
            (SketchDimensionKind::CoordinateX, tail)
        }
        Some((head, tail)) if head == "COORDY" || head == "YCOORD" => {
            (SketchDimensionKind::CoordinateY, tail)
        }
        Some((head, tail)) if head == "COORDXEND" || head == "XEND" => {
            (SketchDimensionKind::CoordinateXEnd, tail)
        }
        Some((head, tail)) if head == "COORDYEND" || head == "YEND" => {
            (SketchDimensionKind::CoordinateYEnd, tail)
        }
        Some((head, tail)) if head == "COORDXPOINT" || head == "XPCOORD" => {
            (SketchDimensionKind::CoordinateXPoint, tail)
        }
        Some((head, tail)) if head == "COORDYPOINT" || head == "YPCOORD" => {
            (SketchDimensionKind::CoordinateYPoint, tail)
        }
        Some((head, tail)) if head == "ALIGNED" || head == "ALIGN" => {
            (SketchDimensionKind::Distance, tail)
        }
        Some((head, tail)) if head == "DISTANCE" || head == "DIST" => {
            (SketchDimensionKind::Distance, tail)
        }
        _ => (SketchDimensionKind::Length, trimmed),
    };
    let value = rest.parse::<f64>().map_err(|_| {
        "constraint.value_invalid: DIMCONSTRAINT takes one positive length or ANGULAR <degrees>"
            .to_string()
    })?;
    match kind {
        SketchDimensionKind::Angular => {
            if !(value.is_finite() && value > 0.0 && value < 180.0) {
                return Err(
                    "constraint.angle_invalid: a driving angle must be finite and in (0, 180) degrees"
                        .to_string(),
                );
            }
        }
        SketchDimensionKind::Length
        | SketchDimensionKind::Radius
        | SketchDimensionKind::Diameter
        | SketchDimensionKind::HorizontalDistance
        | SketchDimensionKind::VerticalDistance
        | SketchDimensionKind::Distance => {
            if !(value.is_finite() && value > 0.0) {
                return Err(
                    "constraint.value_invalid: a driving length/radius/diameter/distance must be finite and positive"
                        .to_string(),
                );
            }
        }
        SketchDimensionKind::CoordinateX
        | SketchDimensionKind::CoordinateY
        | SketchDimensionKind::CoordinateXEnd
        | SketchDimensionKind::CoordinateYEnd
        | SketchDimensionKind::CoordinateXPoint
        | SketchDimensionKind::CoordinateYPoint => {
            if !value.is_finite() {
                return Err(
                    "constraint.coordinate_invalid: a driving coordinate must be finite"
                        .to_string(),
                );
            }
        }
    }
    Ok((kind, value))
}
