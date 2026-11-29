#![allow(unused_imports, unused_macros)]
use super::*;

/// Which linear dimension [`Application::create_linear_dimension`] builds.
#[derive(Clone, Copy)]
pub(crate) enum LinearKind {
    /// DIMLINEAR: horizontal or vertical, decided by the location pick.
    Linear,
    /// DIMALIGNED: parallel to the origin-to-origin line.
    Aligned,
}
impl LinearKind {
    /// The command's stable ASCII name for refusal messages.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Linear => "DIMLINEAR",
            Self::Aligned => "DIMALIGNED",
        }
    }
}
/// The minimum world extent for two origins to define a direction, for the
/// location pick to define a direction, and for a created dimension to have a
/// non-zero measurement. A tiny relative-free world epsilon, like the other
/// create commands' degeneracy guards.
pub(crate) const MIN_DIMENSION_EXTENT: f64 = 1e-9;
impl Application {
    /// DIMLINEAR: a horizontal/vertical linear dimension (ADR 0017 decision C).
    pub(crate) fn dim_linear(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.create_linear_dimension(session, command, LinearKind::Linear)
    }

    /// DIMALIGNED: a dimension parallel to the origin-to-origin line (ADR 0017
    /// decision C).
    pub(crate) fn dim_aligned(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.create_linear_dimension(session, command, LinearKind::Aligned)
    }

    /// The shared DIMLINEAR/DIMALIGNED body: validate, build the definition and
    /// the resolved style snapshot, synthesize, then insert one entity.
    ///
    /// Payload is `Points([first, second, location])` — the two extension-line
    /// origins and the dimension-line location in click order (the construction
    /// input, exactly like ELLIPSE/RECTANG/POLYGON; a pre-built geometry arm
    /// would be a second source of truth). Every input is resolved to plain data
    /// before any write, so a refusal changes nothing.
    fn create_linear_dimension(
        &mut self,
        session: &SessionState,
        command: &Command,
        kind: LinearKind,
    ) -> CadResult<CommandOutcome> {
        let name = kind.name();
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(format!(
                "{name} needs a Points([first, second, location]) payload"
            )));
        };
        if points.len() != 3 {
            return Err(CadError::InvalidInput(format!(
                "{name} needs exactly three points (two origins and the dimension-line \
                 location), got {}",
                points.len()
            )));
        }
        let first = points[0];
        let second = points[1];
        let location = points[2];
        if !is_finite_point(first) || !is_finite_point(second) || !is_finite_point(location) {
            return Err(CadError::InvalidInput(format!(
                "{name} points must all be finite"
            )));
        }
        // Flat `+Z` subset (ADR 0017 D.6): the definition points must lie in one
        // `+Z` plane; an off-plane triple is refused rather than guessed onto a
        // work plane.
        let z_tol = 1e-9 * (1.0 + first.z.abs() + second.z.abs() + location.z.abs());
        if (second.z - first.z).abs() > z_tol || (location.z - first.z).abs() > z_tol {
            return Err(CadError::InvalidInput(format!(
                "{name} points must lie in one +Z plane; off-plane dimension creation is \
                 NOT IMPLEMENTED"
            )));
        }
        // The two origins must define a segment: coincident origins have no
        // direction and no measurement.
        if distance(first, second) <= MIN_DIMENSION_EXTENT {
            return Err(CadError::InvalidInput(format!(
                "{name} needs two distinct extension-line origins"
            )));
        }
        let dimension_kind = match kind {
            // DIMLINEAR: the location pick decides horizontal (rotation 0, measures
            // X) or vertical (rotation π/2, measures Y). A tie (including a pick at
            // the origins' midpoint) leaves the direction undefined, so it is an
            // explicit refusal rather than an arbitrary tie-break.
            LinearKind::Linear => {
                let mid = midpoint(first, second);
                let dx = (location.x - mid.x).abs();
                let dy = (location.y - mid.y).abs();
                if (dx - dy).abs() <= MIN_DIMENSION_EXTENT {
                    return Err(CadError::InvalidInput(format!(
                        "{name} location pick does not define a horizontal or vertical \
                         direction"
                    )));
                }
                let rotation = if dy > dx {
                    0.0
                } else {
                    std::f64::consts::FRAC_PI_2
                };
                DimensionKind::Linear { rotation }
            }
            LinearKind::Aligned => DimensionKind::Aligned,
        };
        let definition = DimensionDefinition {
            kind: dimension_kind,
            points: DimensionPoints::Linear {
                first,
                second,
                dimension_line: location,
            },
            // Group 11 (text middle) and group 53 (text rotation) are left at the
            // zero "derive from the dimension line" sentinel, so the synthesis
            // places the text itself (ADR 0017 A.3/decision C).
            text_middle: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            text_rotation: 0.0,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        };
        // The current style is `Standard` (ADR 0017 B.3: P5 has no interactive
        // style manager; creation resolves the one stored style). The resolved
        // snapshot bakes `DIMSCALE` into the sizes and resolves the text style.
        let document_id = command.document;
        let (style_name, style) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            super::super::helpers::current_dim_style(document.drawing.as_ref(), session)?
        };
        let dimension = DimensionGeometry::synthesized(definition, style_name, style, None)?;
        // A zero measurement is a degenerate dimension: the chosen direction
        // projects the two distinct origins onto the same point. Refuse rather
        // than store a dimension that measures nothing.
        if dimension.measurement() <= MIN_DIMENSION_EXTENT {
            return Err(CadError::InvalidInput(format!(
                "{name} is degenerate: the chosen direction measures zero"
            )));
        }
        self.commit_new_entity(
            session,
            command,
            SemanticGeometry::Dimension(Box::new(dimension)),
            match kind {
                LinearKind::Linear => "create dimlinear",
                LinearKind::Aligned => "create dimaligned",
            },
        )
    }
}
/// The midpoint of two points.
pub(crate) fn midpoint(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: (a.x + b.x) * 0.5,
        y: (a.y + b.y) * 0.5,
        z: (a.z + b.z) * 0.5,
    }
}

// DIMROTATED's create path lives in `super::super::dimension_rotated` (split out for
// the 1000-line code gate).

// ---------------------------------------------------------------------------
// DIMRADIUS / DIMDIAMETER (ADR 0017 decision C, P5d).
// ---------------------------------------------------------------------------
/// Which radial dimension [`Application::create_radial_dimension`] builds.
#[derive(Clone, Copy)]
pub(crate) enum RadialKind {
    /// DIMRADIUS: group 10 is the circle centre; measures the radius.
    Radius,
    /// DIMDIAMETER: group 10 is the opposite chord point; measures the diameter.
    Diameter,
}
impl RadialKind {
    /// The command's stable ASCII name for refusal messages.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Radius => "DIMRADIUS",
            Self::Diameter => "DIMDIAMETER",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Radius => "create dimradius",
            Self::Diameter => "create dimdiameter",
        }
    }
}
/// The circle/arc frame a radial dimension or centre mark consumes.
pub(crate) struct CircleFrame {
    pub(crate) center: Point3,
    pub(crate) radius: f64,
    pub(crate) normal: Point3,
}
/// Resolve a picked entity's geometry to the circle/arc frame, refusing every
/// other kind explicitly (ADR 0017 decision C: the pick must be an arc or circle;
/// a FILLET commits an `Arc`, so a filleted corner is a legal pick).
pub(crate) fn resolve_arc_or_circle(
    geometry: &SemanticGeometry,
    command: &str,
) -> CadResult<CircleFrame> {
    match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => Ok(CircleFrame {
            center: *center,
            radius: *radius,
            normal: *normal,
        }),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            ..
        } => Ok(CircleFrame {
            center: *center,
            radius: *radius,
            normal: *normal,
        }),
        other => Err(CadError::Unsupported(format!(
            "{command} needs an arc or circle pick; {} is not supported",
            geometry_kind(other)
        ))),
    }
}
/// The off-plane / degeneracy refusals shared by the radial pair and DIMCENTER.
///
/// The arc/circle must lie in an XY-parallel plane (ADR 0017 D.6): a normal with
/// any X/Y component is refused rather than guessed onto a work plane. A `-Z`
/// normal is accepted — the entity is still planar-parallel to XY, and the radial
/// synthesis does not read the normal. The radius must be positive and finite.
pub(crate) fn check_circle_frame(frame: &CircleFrame, command: &str) -> CadResult<()> {
    if frame.normal.x.abs() > 1e-9 || frame.normal.y.abs() > 1e-9 {
        return Err(CadError::InvalidInput(format!(
            "{command} needs an arc/circle in the XY plane; off-plane dimension creation is \
             NOT IMPLEMENTED"
        )));
    }
    if !frame.radius.is_finite() || frame.radius <= MIN_DIMENSION_EXTENT {
        return Err(CadError::InvalidInput(format!(
            "{command} needs an arc/circle with a positive finite radius"
        )));
    }
    Ok(())
}
/// Build the radius/diameter definition from the resolved frame and the location
/// pick (ADR 0017 A.3).
///
/// The location pick sets the **direction** from the centre toward which the
/// leader meets the circle; `point_on_arc` (group 15) is the centre plus the
/// radius along that direction. Group 10 is the **centre** for a radius and the
/// **opposite chord point** for a diameter. Group 40 (leader length) is written
/// as `0.0`: our synthesis draws the leader from group 10 to group 15 and does not
/// model a leader extension (declared), and `0.0` is AutoCAD's neutral value.
///
/// Refuses a location on the entity's plane violation, a location at the centre
/// (no direction) and a non-finite location.
pub(crate) fn radial_definition(
    kind: RadialKind,
    frame: &CircleFrame,
    location: Point3,
    command: &str,
) -> CadResult<DimensionDefinition> {
    if !is_finite_point(location) {
        return Err(CadError::InvalidInput(format!(
            "{command} location must be finite"
        )));
    }
    check_circle_frame(frame, command)?;
    let z_tol = 1e-9 * (1.0 + frame.center.z.abs() + location.z.abs());
    if (location.z - frame.center.z).abs() > z_tol {
        return Err(CadError::InvalidInput(format!(
            "{command} location must lie in the arc/circle's plane"
        )));
    }
    let dx = location.x - frame.center.x;
    let dy = location.y - frame.center.y;
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= MIN_DIMENSION_EXTENT {
        return Err(CadError::InvalidInput(format!(
            "{command} location pick must differ from the arc/circle centre to set the direction"
        )));
    }
    let ux = dx / len;
    let uy = dy / len;
    let on_arc = Point3 {
        x: frame.center.x + ux * frame.radius,
        y: frame.center.y + uy * frame.radius,
        z: frame.center.z,
    };
    let (dimension_kind, center_slot) = match kind {
        RadialKind::Radius => (DimensionKind::Radius, frame.center),
        RadialKind::Diameter => (
            DimensionKind::Diameter,
            Point3 {
                x: frame.center.x - ux * frame.radius,
                y: frame.center.y - uy * frame.radius,
                z: frame.center.z,
            },
        ),
    };
    Ok(DimensionDefinition {
        kind: dimension_kind,
        points: DimensionPoints::Radial {
            center: center_slot,
            point_on_arc: on_arc,
            leader_length: 0.0,
        },
        // Group 11/53 stay at the zero "derive from the geometry" sentinel, so the
        // synthesis places the text at the leader midpoint (ADR 0017 A.3).
        text_middle: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        text_rotation: 0.0,
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    })
}
