//! Line decorations on a linear/aligned dimension line: `DIMJOGLINE` (a jog
//! symbol) and `DIMBREAK` (gaps where crossing objects pass the dimension or
//! extension lines).
//!
//! Both records are stored on the dimension entity as optional, sparse
//! decoration state and are **independent of the measurement and text**: the
//! definition still measures the same distance and the measurement text is
//! composed from the same definition/style snapshot. Only the derived display
//! line children change:
//!
//! * [`DimensionJog`] — the dimension line is split around `position` and a
//!   raised rectangular jog (three added line segments) is drawn there. The
//!   command projects the typed point onto the dimension line; a position
//!   outside that drawn span is refused by name.
//! * [`DimensionBreak`] — a gap interval `start..end` on one target line
//!   (dimension line, first extension line or second extension line). Every
//!   display `Line` child collinear with the gap line has the open interval
//!   removed, so the dimension line / extension line is literally broken with
//!   the recorded gap. The command records a fixed gap width
//!   ([`DIMBREAK_GAP_WIDTH`]) centred on the crossing point; the endpoints are
//!   stored in world coordinates.
//!
//! Each gap may name the crossing entities it was computed from
//! ([`DimensionBreakSource`]): a gap with a non-empty source list is
//! **associative** and is recomputed by the shared drawing write path when
//! any of those source entities moves/edits (or is erased). A gap with an
//! empty source list is a **static** gap (every pre-R62 record and a
//! hand-authored one): moving a crossing object never touches it. A
//! MOVE/ROTATE/SCALE of the dimension itself transforms the stored gaps with
//! the geometry, and the shared write path then re-derives the associative
//! gaps from the post-transform dimension and sources.
//!
//! A picture-display dimension (an imported anonymous content block) has no
//! synthesized dimension line to decorate, so attaching a decoration to it is
//! refused.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::dimension_synthesis::{add, dot, length, perpendicular, project_onto_line, scale, sub};
use crate::EntityId;

/// The fixed width (drawing units) of a `DIMBREAK` gap: every crossing records
/// `center - u * width/2 .. center + u * width/2` along the broken line, where
/// `u` is the line's unit direction. Declared rule: AutoCAD exposes no
/// per-dimension break-size field in this build's domain; the width is fixed so
/// the stored gap endpoints are self-describing and deterministic.
pub const DIMBREAK_GAP_WIDTH: f64 = 1.0;
/// Tolerance for the collinearity / point-on-line checks.
const DECORATION_EPS: f64 = 1e-7;

/// A jog (break symbol) on a linear or aligned dimension's dimension line.
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionJog {
    pub(crate) position: Point3,
    pub(crate) height: f64,
}
impl DimensionJog {
    /// Build a jog record. `position` is the point on the dimension line where
    /// the jog is drawn (the command projects the typed point onto the line);
    /// `height` is the jog's perpendicular height in drawing units.
    pub fn new(position: Point3, height: f64) -> CadResult<Self> {
        if !is_finite_point(position) {
            return Err(CadError::InvalidInput(
                "dimension jog: the position must be finite".to_string(),
            ));
        }
        if !height.is_finite() || height <= 0.0 {
            return Err(CadError::InvalidInput(
                "dimension jog: the height must be a positive finite number".to_string(),
            ));
        }
        Ok(Self { position, height })
    }
    /// The jog position on the dimension line.
    pub fn position(&self) -> Point3 {
        self.position
    }
    /// The jog height (drawing units).
    pub fn height(&self) -> f64 {
        self.height
    }
    /// Transform the jog by a similarity (rotation + uniform scale): the
    /// position moves and the height scales.
    pub fn transformed(&self, transform: &Transform3, scale_factor: f64) -> Self {
        Self {
            position: transform.apply_point(self.position),
            height: self.height * scale_factor,
        }
    }
}

/// Which drawn line a [`DimensionBreak`] gap belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DimensionBreakTarget {
    /// The dimension line between the two extension-line feet.
    DimensionLine,
    /// The first extension line (from the first definition point).
    ExtensionLine1,
    /// The second extension line (from the second definition point).
    ExtensionLine2,
}
impl DimensionBreakTarget {
    /// The stable payload token.
    pub fn token(self) -> &'static str {
        match self {
            Self::DimensionLine => "dimension_line",
            Self::ExtensionLine1 => "extension_line_1",
            Self::ExtensionLine2 => "extension_line_2",
        }
    }
    /// Parse a payload token; `None` for an unknown token.
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "dimension_line" => Some(Self::DimensionLine),
            "extension_line_1" => Some(Self::ExtensionLine1),
            "extension_line_2" => Some(Self::ExtensionLine2),
            _ => None,
        }
    }
}

/// The crossing geometry kind a [`DimensionBreakSource`] recorded when the gap
/// was computed.
///
/// This is provenance/validation information: the rebuild always reads the
/// source entity's **current** geometry kind, so a source that is edited into
/// another supported kind is followed through the new kind, and one edited
/// into an unsupported kind drops its gaps with a named diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DimensionBreakSourceKind {
    /// A `LINE` crossing.
    Line,
    /// A `POLYLINE` (straight or bulge-arc segments) crossing.
    Polyline,
    /// A `CIRCLE` crossing.
    Circle,
    /// An `ARC` crossing.
    Arc,
}
impl DimensionBreakSourceKind {
    /// The stable payload token.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Polyline => "polyline",
            Self::Circle => "circle",
            Self::Arc => "arc",
        }
    }
    /// Parse a payload token; `None` for an unknown token.
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "line" => Some(Self::Line),
            "polyline" => Some(Self::Polyline),
            "circle" => Some(Self::Circle),
            "arc" => Some(Self::Arc),
            _ => None,
        }
    }
    /// The crossing kind of a geometry, or `None` when DIMBREAK cannot cross it.
    pub fn of_geometry(geometry: &SemanticGeometry) -> Option<Self> {
        match geometry {
            SemanticGeometry::Line { .. } => Some(Self::Line),
            SemanticGeometry::Polyline { .. } => Some(Self::Polyline),
            SemanticGeometry::Circle { .. } => Some(Self::Circle),
            SemanticGeometry::Arc { .. } => Some(Self::Arc),
            _ => None,
        }
    }
}

/// One crossing entity a [`DimensionBreak`] gap was computed from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DimensionBreakSource {
    pub(crate) entity: EntityId,
    pub(crate) kind: DimensionBreakSourceKind,
}
impl DimensionBreakSource {
    /// Build a source record. The entity id must be non-zero (a persistent
    /// entity id is 1-based; id 0 cannot address an entity).
    pub fn new(entity: EntityId, kind: DimensionBreakSourceKind) -> CadResult<Self> {
        if entity.0 == 0 {
            return Err(CadError::InvalidInput(
                "dimension break source: the source entity id must be non-zero".to_string(),
            ));
        }
        Ok(Self { entity, kind })
    }
    /// The crossing source entity.
    pub fn entity(&self) -> EntityId {
        self.entity
    }
    /// The crossing geometry kind recorded when the gap was computed.
    pub fn kind(&self) -> DimensionBreakSourceKind {
        self.kind
    }
}

/// Upper bound on the crossing sources one gap may record. A gap whose
/// crossings merge from more sources than this is refused rather than recorded
/// partially (the payload decoder enforces the same bound).
pub const MAX_DIMENSION_BREAK_SOURCES: usize = 16;

/// One gap on a linear/aligned dimension line or extension line.
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionBreak {
    pub(crate) target: DimensionBreakTarget,
    pub(crate) start: Point3,
    pub(crate) end: Point3,
    /// The crossing entities this gap follows (empty = static gap).
    pub(crate) sources: Vec<DimensionBreakSource>,
}
impl DimensionBreak {
    /// Build a break gap. Both endpoints must be finite and distinct (the gap
    /// has a positive length); `start`/`end` are the two sides of the gap on the
    /// target line, in world coordinates.
    pub fn new(target: DimensionBreakTarget, start: Point3, end: Point3) -> CadResult<Self> {
        if !is_finite_point(start) || !is_finite_point(end) {
            return Err(CadError::InvalidInput(
                "dimension break: the gap endpoints must be finite".to_string(),
            ));
        }
        if gap_length(start, end) <= 1e-9 {
            return Err(CadError::InvalidInput(
                "dimension break: the gap must have a positive length".to_string(),
            ));
        }
        Ok(Self {
            target,
            start,
            end,
            sources: Vec::new(),
        })
    }
    /// The drawn line this gap belongs to.
    pub fn target(&self) -> DimensionBreakTarget {
        self.target
    }
    /// One side of the gap.
    pub fn start(&self) -> Point3 {
        self.start
    }
    /// The other side of the gap.
    pub fn end(&self) -> Point3 {
        self.end
    }
    /// The gap length.
    pub fn width(&self) -> f64 {
        gap_length(self.start, self.end)
    }
    /// The crossing sources this gap follows (empty = a static gap).
    pub fn sources(&self) -> &[DimensionBreakSource] {
        &self.sources
    }
    /// Whether this gap is static (no crossing source; never recomputed).
    pub fn is_static(&self) -> bool {
        self.sources.is_empty()
    }
    /// Return this gap with the given crossing sources.
    ///
    /// Strict: at most [`MAX_DIMENSION_BREAK_SOURCES`], every entity id
    /// non-zero and no source entity listed twice. The stored list is
    /// canonicalised to ascending source entity id order.
    pub fn with_sources(mut self, mut sources: Vec<DimensionBreakSource>) -> CadResult<Self> {
        validate_break_sources(&sources)?;
        sources.sort_by_key(|source| source.entity.0);
        self.sources = sources;
        Ok(self)
    }
    /// Transform both gap endpoints by a similarity.
    pub fn transformed(&self, transform: &Transform3) -> Self {
        Self {
            target: self.target,
            start: transform.apply_point(self.start),
            end: transform.apply_point(self.end),
            // Source entity ids are identity, not geometry: they do not
            // transform with the dimension.
            sources: self.sources.clone(),
        }
    }
}

/// Validate one gap's crossing source list: bounded, non-zero and unique by
/// source entity.
pub(crate) fn validate_break_sources(sources: &[DimensionBreakSource]) -> CadResult<()> {
    if sources.len() > MAX_DIMENSION_BREAK_SOURCES {
        return Err(CadError::InvalidInput(format!(
            "dimension break: one gap may follow at most {MAX_DIMENSION_BREAK_SOURCES} crossing \
             sources; got {}",
            sources.len()
        )));
    }
    for (index, source) in sources.iter().enumerate() {
        if source.entity.0 == 0 {
            return Err(CadError::InvalidInput(
                "dimension break: a source entity id must be non-zero".to_string(),
            ));
        }
        if sources[..index]
            .iter()
            .any(|other| other.entity == source.entity)
        {
            return Err(CadError::InvalidInput(format!(
                "dimension break: source entity {} is listed twice on one gap",
                source.entity.0
            )));
        }
    }
    Ok(())
}

fn gap_length(start: Point3, end: Point3) -> f64 {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let dz = end.z - start.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn kind_name(kind: DimensionKind) -> &'static str {
    match kind {
        DimensionKind::Linear { .. } => "a linear dimension",
        DimensionKind::Aligned => "an aligned dimension",
        DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => "an angular dimension",
        DimensionKind::Radius => "a radius dimension",
        DimensionKind::Diameter => "a diameter dimension",
        DimensionKind::Ordinate { .. } => "an ordinate dimension",
        DimensionKind::ArcLength { .. } => "an arc-length dimension",
        DimensionKind::LargeRadial { .. } => "a jogged large-radius dimension",
    }
}

/// Validate a decoration set against a dimension subtype.
///
/// Only a linear or aligned dimension has a dimension line / extension lines to
/// jog or break. The jog record must be finite with a positive height, every
/// break must be finite with a positive length, and two gaps on the same target
/// line may not overlap.
pub(crate) fn validate_line_decorations(
    kind: DimensionKind,
    jog: Option<&DimensionJog>,
    breaks: &[DimensionBreak],
) -> CadResult<()> {
    let linear = matches!(kind, DimensionKind::Linear { .. } | DimensionKind::Aligned);
    if !linear {
        if jog.is_some() {
            return Err(CadError::InvalidInput(format!(
                "dimension jog: only a linear or aligned dimension has a dimension line to jog; \
                 got {}",
                kind_name(kind)
            )));
        }
        if !breaks.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "dimension break: only a linear or aligned dimension has dimension/extension \
                 lines to break; got {}",
                kind_name(kind)
            )));
        }
        return Ok(());
    }
    if let Some(jog) = jog {
        if !is_finite_point(jog.position) {
            return Err(CadError::InvalidInput(
                "dimension jog: the position must be finite".to_string(),
            ));
        }
        if !jog.height.is_finite() || jog.height <= 0.0 {
            return Err(CadError::InvalidInput(
                "dimension jog: the height must be a positive finite number".to_string(),
            ));
        }
    }
    for (index, item) in breaks.iter().enumerate() {
        if !is_finite_point(item.start) || !is_finite_point(item.end) {
            return Err(CadError::InvalidInput(
                "dimension break: the gap endpoints must be finite".to_string(),
            ));
        }
        if item.width() <= 1e-9 {
            return Err(CadError::InvalidInput(
                "dimension break: the gap must have a positive length".to_string(),
            ));
        }
        validate_break_sources(&item.sources)?;
        for other in &breaks[..index] {
            if other.target == item.target && gaps_overlap(other, item) {
                return Err(CadError::InvalidInput(format!(
                    "dimension break: two gap records overlap on the {}",
                    item.target.token()
                )));
            }
        }
    }
    Ok(())
}

/// Whether two gaps on the same target line overlap along that line.
fn gaps_overlap(a: &DimensionBreak, b: &DimensionBreak) -> bool {
    let raw = sub(b.end, b.start);
    let len = gap_length(b.start, b.end);
    if len <= 1e-12 {
        return false;
    }
    let u = scale(raw, 1.0 / len);
    let a0 = dot(sub(a.start, b.start), u);
    let a1 = dot(sub(a.end, b.start), u);
    let (lo, hi) = if a0 <= a1 { (a0, a1) } else { (a1, a0) };
    // The two intervals overlap when the projection of the other gap onto this
    // gap's line intersects (0, len) with positive length. The command always
    // stores gaps on the same target line collinear, so the projection is the
    // 1D interval check; a non-collinear same-target record with overlapping
    // projection is refused too (stricter is safe).
    let overlap = hi.min(len) - lo.max(0.0);
    overlap > 1e-9
}

/// Build the decorated display children: the synthesized line children plus
/// the jog symbol and/or break gaps. The measurement text is appended by the
/// caller afterwards and is never touched here.
pub(crate) fn decorate_children(
    definition: &DimensionDefinition,
    children: Vec<SemanticGeometry>,
    jog: Option<&DimensionJog>,
    breaks: &[DimensionBreak],
) -> CadResult<Vec<SemanticGeometry>> {
    validate_line_decorations(definition.kind, jog, breaks)?;
    let mut decorated = children;
    if let Some(jog) = jog {
        decorated = apply_jog(definition, decorated, jog)?;
    }
    if !breaks.is_empty() {
        decorated = apply_breaks(decorated, breaks);
    }
    Ok(decorated)
}

/// The linear dimension frame: the dimension-line direction, the two extension
/// origins, the dimension-line definition point and the two feet on the
/// dimension line.
fn linear_frame(
    definition: &DimensionDefinition,
) -> CadResult<(Point3, Point3, Point3, Point3, Point3, Point3)> {
    let (direction, first, second, dimension_line) = match (definition.kind, &definition.points) {
        (
            DimensionKind::Linear { rotation },
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => {
            let direction = Point3 {
                x: rotation.cos(),
                y: rotation.sin(),
                z: 0.0,
            };
            (direction, *first, *second, *dimension_line)
        }
        (
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => {
            let raw = sub(*second, *first);
            let len = length(raw);
            if len <= 1e-12 {
                return Err(CadError::InvalidInput(
                    "dimension decoration: the aligned dimension has no direction".to_string(),
                ));
            }
            (scale(raw, 1.0 / len), *first, *second, *dimension_line)
        }
        (kind, _) => {
            return Err(CadError::InvalidInput(format!(
                "dimension decoration: {} has no linear dimension line",
                kind_name(kind)
            )))
        }
    };
    let q1 = project_onto_line(dimension_line, direction, first);
    let q2 = project_onto_line(dimension_line, direction, second);
    Ok((direction, first, second, dimension_line, q1, q2))
}

/// Split a collinear display `Line` at the jog interval `[s, e]` and insert the
/// three raised jog segments after the first intersecting dimension-line child.
fn apply_jog(
    definition: &DimensionDefinition,
    children: Vec<SemanticGeometry>,
    jog: &DimensionJog,
) -> CadResult<Vec<SemanticGeometry>> {
    let (direction, _first, _second, dimension_line, q1, q2) = linear_frame(definition)?;
    let normal = perpendicular(direction);
    let t1 = dot(sub(q1, dimension_line), direction);
    let t2 = dot(sub(q2, dimension_line), direction);
    let (lo, hi) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
    let span = hi - lo;
    if span <= 1e-9 {
        return Err(CadError::InvalidInput(
            "dimension jog: the dimension line is degenerate".to_string(),
        ));
    }
    let tol = DECORATION_EPS * (1.0 + span);
    let tc = dot(sub(jog.position, dimension_line), direction);
    if !(lo - tol..=hi + tol).contains(&tc) {
        return Err(CadError::InvalidInput(
            "dimension jog: the jog position is outside the dimension line".to_string(),
        ));
    }
    let tc = tc.clamp(lo, hi);
    let center = add(dimension_line, scale(direction, tc));
    // The jog symbol spans at most half the dimension line so the two straight
    // ends always remain visible.
    let run = (jog.height * 0.5).min(span * 0.25);
    if run <= 1e-9 {
        return Err(CadError::InvalidInput(
            "dimension jog: the jog symbol is degenerate on this dimension line".to_string(),
        ));
    }
    let start = sub(center, scale(direction, run));
    let end = add(center, scale(direction, run));
    let raised_start = add(start, scale(normal, jog.height));
    let raised_end = add(end, scale(normal, jog.height));
    let mut out = Vec::with_capacity(children.len() + 2);
    let mut inserted = false;
    for child in children {
        if let SemanticGeometry::Line {
            start: line_start,
            end: line_end,
        } = &child
        {
            let (line_start, line_end) = (*line_start, *line_end);
            if collinear_with(line_start, line_end, dimension_line, direction, tol) {
                if let Some(pieces) = split_dimension_line(
                    line_start,
                    line_end,
                    dimension_line,
                    direction,
                    start,
                    end,
                ) {
                    for (a, b) in pieces {
                        if let Some(line) = line_between(a, b) {
                            out.push(line);
                        }
                    }
                    if !inserted {
                        for (a, b) in [
                            (start, raised_start),
                            (raised_start, raised_end),
                            (raised_end, end),
                        ] {
                            if let Some(line) = line_between(a, b) {
                                out.push(line);
                            }
                        }
                        inserted = true;
                    }
                    continue;
                }
            }
        }
        out.push(child);
    }
    if !inserted {
        return Err(CadError::InvalidInput(
            "dimension jog: the dimension line is not drawn (suppressed or too short), so no jog \
             can be placed"
                .to_string(),
        ));
    }
    Ok(out)
}

/// Split a dimension-line child at the jog interval `[start, end]`. Returns
/// `None` when the child does not meet the interval (so the caller keeps it
/// verbatim); `Some(pieces)` otherwise (possibly empty if the child lies inside
/// the jog interval).
fn split_dimension_line(
    line_start: Point3,
    line_end: Point3,
    origin: Point3,
    direction: Point3,
    start: Point3,
    end: Point3,
) -> Option<Vec<(Point3, Point3)>> {
    let t_start = dot(sub(line_start, origin), direction);
    let t_end = dot(sub(line_end, origin), direction);
    let gap_lo = dot(sub(start, origin), direction);
    let gap_hi = dot(sub(end, origin), direction);
    let (low, low_point) = if t_start <= t_end {
        (t_start, line_start)
    } else {
        (t_end, line_end)
    };
    let (high, high_point) = if t_start <= t_end {
        (t_end, line_end)
    } else {
        (t_start, line_start)
    };
    if high <= gap_lo || low >= gap_hi {
        return None;
    }
    let mut pieces = Vec::new();
    if low < gap_lo {
        pieces.push((low_point, start));
    }
    if high > gap_hi {
        pieces.push((end, high_point));
    }
    Some(pieces)
}

/// Remove every recorded break gap from the collinear display `Line` children.
fn apply_breaks(
    children: Vec<SemanticGeometry>,
    breaks: &[DimensionBreak],
) -> Vec<SemanticGeometry> {
    let mut out = Vec::with_capacity(children.len() + breaks.len());
    for child in children {
        let mut current = vec![child];
        for gap in breaks {
            let mut next = Vec::with_capacity(current.len());
            for item in current {
                match item {
                    SemanticGeometry::Line { start, end } => {
                        let tol = DECORATION_EPS * (1.0 + gap.width() + gap_length(start, end));
                        match subtract_gap(start, end, gap, tol) {
                            None => next.push(SemanticGeometry::Line { start, end }),
                            Some(pieces) => {
                                for (a, b) in pieces {
                                    if let Some(line) = line_between(a, b) {
                                        next.push(line);
                                    }
                                }
                            }
                        }
                    }
                    other => next.push(other),
                }
            }
            current = next;
        }
        out.extend(current);
    }
    out
}

/// Remove the open gap interval from one line. Returns `None` when the line is
/// not collinear with the gap's line (kept verbatim); otherwise the remaining
/// pieces (possibly empty when the gap covers the whole line).
fn subtract_gap(
    line_start: Point3,
    line_end: Point3,
    gap: &DimensionBreak,
    tol: f64,
) -> Option<Vec<(Point3, Point3)>> {
    let raw = sub(gap.end, gap.start);
    let len = gap_length(gap.start, gap.end);
    if len <= 1e-12 {
        return None;
    }
    let u = scale(raw, 1.0 / len);
    if perpendicular_distance(line_start, gap.start, u) > tol
        || perpendicular_distance(line_end, gap.start, u) > tol
    {
        return None;
    }
    let t_start = dot(sub(line_start, gap.start), u);
    let t_end = dot(sub(line_end, gap.start), u);
    let (low, low_point) = if t_start <= t_end {
        (t_start, line_start)
    } else {
        (t_end, line_end)
    };
    let (high, high_point) = if t_start <= t_end {
        (t_end, line_end)
    } else {
        (t_start, line_start)
    };
    let eps = 1e-9 * (1.0 + len);
    if high <= eps || low >= len - eps {
        return Some(vec![(line_start, line_end)]);
    }
    let mut pieces = Vec::new();
    if low < -eps {
        pieces.push((low_point, gap.start));
    }
    if high > len + eps {
        pieces.push((gap.end, high_point));
    }
    Some(pieces)
}

fn line_between(start: Point3, end: Point3) -> Option<SemanticGeometry> {
    (gap_length(start, end) > 1e-9).then_some(SemanticGeometry::Line { start, end })
}

/// Whether both endpoints of a display line lie on the infinite XY line through
/// `origin` with unit direction `direction` (within `tol`).
fn collinear_with(start: Point3, end: Point3, origin: Point3, direction: Point3, tol: f64) -> bool {
    perpendicular_distance(start, origin, direction) <= tol
        && perpendicular_distance(end, origin, direction) <= tol
}

/// Distance from `point` to the infinite XY line `origin + t * direction`.
fn perpendicular_distance(point: Point3, origin: Point3, direction: Point3) -> f64 {
    let normal = perpendicular(direction);
    let v = sub(point, origin);
    (v.x * normal.x + v.y * normal.y).abs()
}
