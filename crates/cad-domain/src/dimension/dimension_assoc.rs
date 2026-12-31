//! Bounded associative dimensions: which source CIRCLE/ARC an associated
//! radial, diameter, arc-length or jogged large-radius dimension follows, and
//! how its definition is rebuilt from the **post-edit** source geometry.
//!
//! The domain type is data only. The shared drawing write path
//! (`cad-db`'s `drawing::dimension_rebind`) rebuilds an associated dimension
//! from its post-edit source circle/arc inside the same transaction / `ChangeSet`
//! (and one undo step), and clears the record (keeping the stored geometry and
//! text verbatim) when the source is missing or no longer yields a valid frame.
//! The stored record survives `.ymodel` save/load (`cad:Dimension.assoc`) and is
//! **not** written to DXF/DWG (no `ACAD_DIMASSOC`).
//!
//! The record names one source entity and the anchor semantics that the
//! dimension type uses:
//!
//! | dimension kind | anchor | what follows the source |
//! |---|---|---|
//! | `Radius`, `Diameter` | `center_radius` | centre + radius; the leader direction is kept from the stored definition |
//! | `ArcLength` | `center_radius_angles` | centre + radius + the source arc's start/sweep (the measured span is the whole source arc) |
//! | `LargeRadial` | `center_radius_chord` | centre + radius; the jog point / override centre follow the source centre delta, the chord direction is kept |
//!
//! Anchor validation is strict: the anchor token must be the one the stored
//! dimension kind uses, so a malformed or hand-edited record is refused instead
//! of rebuilding a different dimension type. Only a synthesized-display
//! dimension can carry an association (the external-picture branch has no
//! definition-driven display to rebuild).

use super::*;
use crate::{CadError, CadResult, DimensionKind, EntityId, Point3, SemanticGeometry};

/// The minimum source radius an associated dimension rebuilds from; the same
/// world epsilon the creation paths use for their degenerate guards.
const ASSOC_MIN_RADIUS: f64 = 1e-9;
/// A direction vector shorter than this has no angle to keep.
const ASSOC_MIN_DIRECTION: f64 = 1e-9;
/// The explicit text-middle sentinel threshold (group 11 `0,0,0` means
/// "derive from the geometry").
const ASSOC_TEXT_MIDDLE_EPSILON: f64 = 1e-9;

/// What part of a source CIRCLE/ARC an associated dimension is anchored to.
///
/// One anchor per dimension subtype family; see the module docs for the exact
/// rebuild semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DimensionAssocAnchor {
    /// Centre + radius + the stored leader direction (`Radius`, `Diameter`).
    CenterRadius,
    /// Centre + radius + the source arc's start and sweep (`ArcLength`).
    CenterRadiusAngles,
    /// Centre + radius + the jog/chord direction (`LargeRadial`).
    CenterRadiusChord,
}

impl DimensionAssocAnchor {
    /// The stable payload token.
    pub const fn token(self) -> &'static str {
        match self {
            Self::CenterRadius => "center_radius",
            Self::CenterRadiusAngles => "center_radius_angles",
            Self::CenterRadiusChord => "center_radius_chord",
        }
    }

    /// The anchor for a payload token, or `None` for an unknown token.
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "center_radius" => Some(Self::CenterRadius),
            "center_radius_angles" => Some(Self::CenterRadiusAngles),
            "center_radius_chord" => Some(Self::CenterRadiusChord),
            _ => None,
        }
    }

    /// The anchor a dimension of `kind` uses, or `None` for a subtype this
    /// build does not associate (linear, aligned, angular, ordinate).
    pub fn for_kind(kind: DimensionKind) -> Option<Self> {
        match kind {
            DimensionKind::Radius | DimensionKind::Diameter => Some(Self::CenterRadius),
            DimensionKind::ArcLength { .. } => Some(Self::CenterRadiusAngles),
            DimensionKind::LargeRadial { .. } => Some(Self::CenterRadiusChord),
            DimensionKind::Linear { .. }
            | DimensionKind::Aligned
            | DimensionKind::Angular2Ln
            | DimensionKind::Angular3Pt
            | DimensionKind::Ordinate { .. } => None,
        }
    }
}

/// The association recorded on an associated dimension: one source entity and
/// the anchor semantics its subtype uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DimensionAssociativity {
    /// The source CIRCLE/ARC entity this dimension follows.
    pub source: EntityId,
    /// The anchor semantics the dimension subtype uses.
    pub anchor: DimensionAssocAnchor,
}

impl DimensionAssociativity {
    /// A record naming `source` with `anchor`.
    pub fn new(source: EntityId, anchor: DimensionAssocAnchor) -> Self {
        DimensionAssociativity { source, anchor }
    }

    pub fn source(&self) -> EntityId {
        self.source
    }

    pub fn anchor(&self) -> DimensionAssocAnchor {
        self.anchor
    }

    /// Validate that the record belongs to a dimension of `kind`.
    ///
    /// Only the associated subtype families accept a record and the anchor must
    /// be the one that subtype uses; a mismatch is refused rather than
    /// silently rebuilding another subtype's geometry.
    pub fn validate_for_kind(&self, kind: DimensionKind) -> CadResult<()> {
        let expected = DimensionAssocAnchor::for_kind(kind).ok_or_else(|| {
            CadError::InvalidInput(
                "dimension association: this dimension subtype does not support an association"
                    .to_string(),
            )
        })?;
        if self.anchor != expected {
            return Err(CadError::InvalidInput(format!(
                "dimension association: anchor '{}' does not match the dimension subtype, which \
                 uses '{}'",
                self.anchor.token(),
                expected.token()
            )));
        }
        Ok(())
    }
}

/// The source geometry a rebuild reads: a CIRCLE or ARC in the XY plane with a
/// positive finite radius (an ARC also has finite start/sweep and a non-zero
/// sweep).
struct SourceFrame {
    center: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    is_arc: bool,
}

/// Resolve the post-edit source geometry to its circle/arc frame, refusing any
/// other geometry and every frame the synthesis cannot represent.
fn source_frame(geometry: &SemanticGeometry) -> CadResult<SourceFrame> {
    let (center, normal, radius, start, sweep, is_arc) = match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => (*center, *normal, *radius, 0.0, 0.0, false),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => (*center, *normal, *radius, *start, *sweep, true),
        _ => {
            return Err(CadError::InvalidInput(
                "the associated source entity is not a CIRCLE or ARC".to_string(),
            ));
        }
    };
    if !is_finite_point(center) {
        return Err(CadError::InvalidInput(
            "the associated source has a non-finite centre".to_string(),
        ));
    }
    if !radius.is_finite() || radius <= ASSOC_MIN_RADIUS {
        return Err(CadError::InvalidInput(
            "the associated source has a zero or non-finite radius".to_string(),
        ));
    }
    if normal.x.abs() > 1e-9 || normal.y.abs() > 1e-9 {
        return Err(CadError::InvalidInput(
            "the associated source is no longer in the XY plane".to_string(),
        ));
    }
    if is_arc {
        if !start.is_finite() || !sweep.is_finite() {
            return Err(CadError::InvalidInput(
                "the associated source arc has a non-finite start angle or sweep".to_string(),
            ));
        }
        if sweep.abs() <= 1e-12 {
            return Err(CadError::InvalidInput(
                "the associated source arc has zero sweep".to_string(),
            ));
        }
    }
    Ok(SourceFrame {
        center,
        radius,
        start,
        sweep,
        is_arc,
    })
}

/// The centre of a CIRCLE/ARC geometry, or `None` for any other geometry.
pub(crate) fn source_center(geometry: &SemanticGeometry) -> Option<Point3> {
    match geometry {
        SemanticGeometry::Circle { center, .. } | SemanticGeometry::Arc { center, .. } => {
            Some(*center)
        }
        _ => None,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn scale(a: Point3, factor: f64) -> Point3 {
    Point3 {
        x: a.x * factor,
        y: a.y * factor,
        z: a.z * factor,
    }
}

fn length(a: Point3) -> f64 {
    a.x.hypot(a.y).hypot(a.z)
}

fn distance(a: Point3, b: Point3) -> f64 {
    length(sub(a, b))
}

/// A unit XY direction from `delta`, or `None` when the delta has no direction.
fn unit_xy(delta: Point3) -> Option<(f64, f64)> {
    let len = delta.x.hypot(delta.y);
    if !len.is_finite() || len <= ASSOC_MIN_DIRECTION {
        return None;
    }
    Some((delta.x / len, delta.y / len))
}

/// A point on the circle/arc at `angle`, with the frame centre's z.
fn point_at(center: Point3, radius: f64, angle: f64) -> Point3 {
    Point3 {
        x: center.x + radius * angle.cos(),
        y: center.y + radius * angle.sin(),
        z: center.z,
    }
}

/// The XY in-plane direction from `delta`, or `None` when it has no direction.
fn direction_xy(delta: Point3) -> Option<Point3> {
    let (ux, uy) = unit_xy(delta)?;
    Some(Point3 {
        x: ux,
        y: uy,
        z: 0.0,
    })
}

impl DimensionGeometry {
    /// The recorded association, or `None` for a non-associative dimension.
    pub fn assoc(&self) -> Option<&DimensionAssociativity> {
        self.assoc.as_ref()
    }

    /// Attach (or clear) the recorded association.
    ///
    /// Strict: an association on a subtype this build does not associate, an
    /// anchor that does not match the subtype, or an association on a
    /// picture-display dimension is refused. Nothing else on the dimension
    /// changes; the derived display does not depend on the association record.
    pub fn with_associativity(&self, assoc: Option<DimensionAssociativity>) -> CadResult<Self> {
        if let Some(assoc) = &assoc {
            if self.source != DisplaySource::Synthesized {
                return Err(CadError::InvalidInput(
                    "dimension association: a picture-display dimension has no synthesized display \
                     to rebuild from its source"
                        .to_string(),
                ));
            }
            assoc.validate_for_kind(self.definition.kind)?;
        }
        let mut dimension = self.clone();
        dimension.assoc = assoc;
        Ok(dimension)
    }

    /// The source centre the stored dimension currently follows, derived from
    /// its own definition: the radius centre, the diameter chord midpoint, the
    /// arc-length centre or the jogged definition point.
    pub fn anchor_center(&self) -> CadResult<Point3> {
        match (&self.definition.kind, &self.definition.points) {
            (DimensionKind::Radius, DimensionPoints::Radial { center, .. }) => Ok(*center),
            (
                DimensionKind::Diameter,
                DimensionPoints::Radial {
                    center,
                    point_on_arc,
                    ..
                },
            ) => Ok(Point3 {
                x: (center.x + point_on_arc.x) * 0.5,
                y: (center.y + point_on_arc.y) * 0.5,
                z: (center.z + point_on_arc.z) * 0.5,
            }),
            (DimensionKind::ArcLength { .. }, DimensionPoints::ArcLength { center, .. }) => {
                Ok(*center)
            }
            (
                DimensionKind::LargeRadial { .. },
                DimensionPoints::LargeRadial { definition, .. },
            ) => Ok(*definition),
            _ => Err(CadError::InvalidInput(
                "dimension association: this dimension subtype has no anchor centre".to_string(),
            )),
        }
    }

    /// Rebuild this associated dimension after its source entity changed.
    ///
    /// `old_source` is the source's pre-edit geometry; its centre (or, when the
    /// old geometry is not a circle/arc, the stored definition's anchor centre)
    /// is the anchor the jogged subtype's absolute offsets are measured from.
    /// `new_source` is the post-edit geometry that supplies centre, radius and
    /// (for arc length) start/sweep.
    ///
    /// Kept from the stored dimension: the style name and snapshot, the text
    /// override, the glyph alignment, the display provenance, the dimension
    /// plane normal, the leader length / leader flags and the arc-length
    /// `is_partial`/`has_leader` flags. An explicit text-middle anchor is
    /// translated with the geometry; the `(0,0,0)` "derive from the geometry"
    /// sentinel stays a sentinel, so the synthesizer re-places the text.
    pub fn rebuilt_for_source_change(
        &self,
        old_source: &SemanticGeometry,
        new_source: &SemanticGeometry,
    ) -> CadResult<Self> {
        let old_anchor = source_center(old_source)
            .or_else(|| self.anchor_center().ok())
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "dimension association: the old source has no centre to measure from"
                        .to_string(),
                )
            })?;
        self.rebuilt_from_source(new_source, old_anchor)
    }

    /// Re-anchor this dimension to a source as it stands now (the
    /// `DIMREASSOCIATE` path): the stored definition's anchor centre is the
    /// reference the new source is applied to, so the leader/jog direction is
    /// kept from what the dimension currently draws.
    pub fn rebound_to_source(&self, source: &SemanticGeometry) -> CadResult<Self> {
        let old_anchor = self.anchor_center()?;
        self.rebuilt_from_source(source, old_anchor)
    }

    /// The shared rebuild body: `old_anchor` is the centre the stored dimension
    /// currently follows. The association record must already be present and
    /// valid for this subtype.
    fn rebuilt_from_source(
        &self,
        new_source: &SemanticGeometry,
        old_anchor: Point3,
    ) -> CadResult<Self> {
        let assoc = self.assoc.as_ref().ok_or_else(|| {
            CadError::InvalidInput(
                "dimension association: the dimension carries no association record".to_string(),
            )
        })?;
        let anchor = assoc.anchor;
        anchor.validate_for_kind(self.definition.kind)?;
        let frame = source_frame(new_source)?;
        let mut definition = self.definition.clone();
        let mut text_middle = definition.text_middle;
        let explicit_text = length(text_middle) > ASSOC_TEXT_MIDDLE_EPSILON;
        match anchor {
            DimensionAssocAnchor::CenterRadius => {
                let DimensionPoints::Radial {
                    center,
                    point_on_arc,
                    leader_length,
                } = definition.points
                else {
                    return Err(CadError::InvalidInput(
                        "dimension association: radial points are missing".to_string(),
                    ));
                };
                let old_center = match definition.kind {
                    DimensionKind::Radius => center,
                    DimensionKind::Diameter => Point3 {
                        x: (center.x + point_on_arc.x) * 0.5,
                        y: (center.y + point_on_arc.y) * 0.5,
                        z: (center.z + point_on_arc.z) * 0.5,
                    },
                    _ => {
                        return Err(CadError::InvalidInput(
                            "dimension association: the anchor does not match the subtype"
                                .to_string(),
                        ));
                    }
                };
                let direction = direction_xy(sub(point_on_arc, old_center)).ok_or_else(|| {
                    CadError::InvalidInput(
                        "dimension association: the stored leader direction is degenerate"
                            .to_string(),
                    )
                })?;
                let new_on_arc = add(frame.center, scale(direction, frame.radius));
                let new_center = match definition.kind {
                    DimensionKind::Radius => frame.center,
                    DimensionKind::Diameter => sub(frame.center, scale(direction, frame.radius)),
                    _ => unreachable!("checked above"),
                };
                definition.points = DimensionPoints::Radial {
                    center: new_center,
                    point_on_arc: new_on_arc,
                    leader_length,
                };
                if explicit_text {
                    text_middle = add(text_middle, sub(frame.center, old_center));
                }
            }
            DimensionAssocAnchor::CenterRadiusAngles => {
                if !frame.is_arc {
                    return Err(CadError::InvalidInput(
                        "dimension association: an arc-length dimension needs an ARC source"
                            .to_string(),
                    ));
                }
                let DimensionKind::ArcLength {
                    radius: old_radius,
                    is_partial,
                    has_leader,
                    ..
                } = definition.kind
                else {
                    return Err(CadError::InvalidInput(
                        "dimension association: the anchor does not match the subtype".to_string(),
                    ));
                };
                let DimensionPoints::ArcLength {
                    center: old_center,
                    arc_point,
                    first_leader,
                    second_leader,
                    ..
                } = definition.points
                else {
                    return Err(CadError::InvalidInput(
                        "dimension association: arc-length points are missing".to_string(),
                    ));
                };
                // Keep the dimension arc's radius ratio (an offset dimension arc
                // stays offset when the measured arc's radius changes).
                let location_radius = distance(old_center, arc_point);
                let ratio = if location_radius.is_finite()
                    && location_radius > ASSOC_MIN_RADIUS
                    && old_radius > ASSOC_MIN_RADIUS
                {
                    location_radius / old_radius
                } else {
                    1.0
                };
                let new_start = frame.start;
                let new_end = frame.start + frame.sweep;
                let middle = frame.start + frame.sweep * 0.5;
                definition.kind = DimensionKind::ArcLength {
                    radius: frame.radius,
                    start_angle: new_start,
                    end_angle: new_end,
                    is_partial,
                    has_leader,
                };
                definition.points = DimensionPoints::ArcLength {
                    center: frame.center,
                    first_extension: point_at(frame.center, frame.radius, new_start),
                    second_extension: point_at(frame.center, frame.radius, new_end),
                    arc_point: point_at(frame.center, frame.radius * ratio, middle),
                    first_leader,
                    second_leader,
                };
                if explicit_text {
                    text_middle = add(text_middle, sub(frame.center, old_center));
                }
            }
            DimensionAssocAnchor::CenterRadiusChord => {
                let DimensionPoints::LargeRadial {
                    override_center,
                    jog,
                    ..
                } = definition.points
                else {
                    return Err(CadError::InvalidInput(
                        "dimension association: large-radial points are missing".to_string(),
                    ));
                };
                let delta = sub(frame.center, old_anchor);
                let new_jog = add(jog, delta);
                let new_override = add(override_center, delta);
                // The chord direction is the stored centre -> jog direction; a
                // jog exactly at the centre falls back to +X, the creation rule.
                let (ux, uy) = unit_xy(sub(jog, old_anchor)).unwrap_or((1.0, 0.0));
                let new_chord = Point3 {
                    x: frame.center.x + ux * frame.radius,
                    y: frame.center.y + uy * frame.radius,
                    z: frame.center.z,
                };
                definition.points = DimensionPoints::LargeRadial {
                    definition: frame.center,
                    chord: new_chord,
                    override_center: new_override,
                    jog: new_jog,
                };
                if explicit_text {
                    text_middle = add(text_middle, delta);
                }
            }
        }
        definition.text_middle = text_middle;
        // The single synthesizer rebuilds the display and the measurement
        // (ADR 0017 A.4 invariant 1): this helper never hand-builds geometry.
        let mut rebuilt = DimensionGeometry::synthesized(
            definition,
            self.style_name.clone(),
            self.style.clone(),
            self.text_override.clone(),
        )?;
        rebuilt.text_h_align = self.text_h_align;
        rebuilt.assoc = self.assoc.clone();
        Ok(rebuilt)
    }
}
