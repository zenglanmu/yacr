#![allow(unused_imports, unused_macros)]
use super::*;

/// Algorithm a measurement tool is capturing for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasurementToolKind {
    Distance,
    PolylineLength,
    Angle,
    Area,
    /// `ID`: report the picked world coordinate with its snap provenance and
    /// space. It is **not** a measurement algorithm — see
    /// [`MeasurementToolKind::algorithm`] (returns `None`) and
    /// [`crate::PointReport`].
    Id,
    /// SketchUp's **Protractor**: the same `Angle3Points` algorithm, captured as
    /// **vertex, first-ray point, second-ray point** (SketchUp's order). The
    /// engine measures at its *second* point, so [`Self::engine_points`] maps the
    /// capture order onto it; the stored picks are never reordered for display.
    ///
    /// Guide-line creation is **not modeled**: `PROTRACTOR GUIDE` is refused by
    /// name (`protractor.guide_not_implemented`) instead of drawing a guide.
    Protractor,
}
impl MeasurementToolKind {
    /// Every kind, in the order the UI selector presents them. This is the one
    /// authoritative ordering; the UI panel mirrors it instead of keeping a
    /// second hand-written list that can drift.
    pub const ALL: [MeasurementToolKind; 6] = [
        MeasurementToolKind::Distance,
        MeasurementToolKind::PolylineLength,
        MeasurementToolKind::Angle,
        MeasurementToolKind::Area,
        MeasurementToolKind::Id,
        MeasurementToolKind::Protractor,
    ];

    /// Stable, locale-independent machine key (never translated).
    pub fn key(self) -> &'static str {
        match self {
            Self::Distance => "distance",
            Self::PolylineLength => "polyline",
            Self::Angle => "angle",
            Self::Area => "area",
            Self::Id => "id",
            Self::Protractor => "protractor",
        }
    }

    /// Parse a machine key back to a kind; unknown keys are rejected instead of
    /// silently falling back to a default algorithm.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "distance" => Some(Self::Distance),
            "polyline" => Some(Self::PolylineLength),
            "angle" => Some(Self::Angle),
            "area" => Some(Self::Area),
            "id" => Some(Self::Id),
            "protractor" => Some(Self::Protractor),
            _ => None,
        }
    }

    /// Resolve a kind from its user-facing label (as displayed by a combobox).
    ///
    /// The labels come from [`Self::label`], so the UI model and this lookup
    /// share one source of truth. Unknown labels are rejected.
    pub fn from_label(label: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.label() == label)
    }

    /// Position in [`Self::ALL`], for a combobox `current-index`.
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|kind| *kind == self)
            .expect("every kind is listed in ALL")
    }

    /// Kind at a UI index, or `None` for an out-of-range index.
    pub fn from_index(index: i32) -> Option<Self> {
        usize::try_from(index)
            .ok()
            .and_then(|i| Self::ALL.get(i).copied())
    }

    /// The engine algorithm this tool evaluates with, or `None` for a tool that
    /// is not a measurement at all.
    ///
    /// `ID` is the one `None`: it reports a coordinate (see [`crate::PointReport`])
    /// and is deliberately **not** routed through [`crate::MeasurementEngine`].
    /// `MeasurementAlgorithm` has no point variant and
    /// `cad_db::MeasurementRecord::value` is a single `f64`, so evaluating an
    /// identifier through the engine would have to invent a scalar.
    pub fn algorithm(self) -> Option<MeasurementAlgorithm> {
        let algorithm = match self {
            Self::Distance => MeasurementAlgorithm::Distance3d,
            Self::PolylineLength => MeasurementAlgorithm::PolylineLength,
            Self::Angle => MeasurementAlgorithm::Angle3Points,
            // The Protractor measures the same angle; only its capture order and
            // the guide refusal differ.
            Self::Protractor => MeasurementAlgorithm::Angle3Points,
            Self::Area => MeasurementAlgorithm::PlanarPolygonArea,
            Self::Id => return None,
        };
        Some(algorithm)
    }

    /// Points required before an evaluation is defined.
    pub fn min_points(self) -> usize {
        match self {
            Self::Distance | Self::PolylineLength => 2,
            Self::Angle | Self::Area | Self::Protractor => 3,
            Self::Id => 1,
        }
    }

    /// Exact point count for tools that commit as soon as they are complete.
    pub fn exact_points(self) -> Option<usize> {
        match self {
            Self::Distance => Some(2),
            Self::Angle | Self::Protractor => Some(3),
            // ID is a single-pick command: the existing auto-complete path
            // (`MeasurementTool::auto_ready`) commits it as soon as the one point
            // lands, exactly like DISTANCE does after two.
            Self::Id => Some(1),
            Self::PolylineLength | Self::Area => None,
        }
    }

    /// Whether the tool commits automatically once it has enough points.
    pub fn auto_completes(self) -> bool {
        self.exact_points().is_some()
    }

    /// The captured points in the **engine's** order.
    ///
    /// The `Angle3Points` engine measures at its second point (`a, v, b`); the
    /// Protractor captures the vertex first (`v, a, b`). This is the one place
    /// the two orders meet: the preview and the recorded picks keep the capture
    /// order, and only the evaluation request is adapted. Any other kind (or a
    /// short capture) is returned unchanged.
    pub fn engine_points(self, points: Vec<Point3>) -> Vec<Point3> {
        match self {
            Self::Protractor if points.len() == 3 => {
                vec![points[1], points[0], points[2]]
            }
            _ => points,
        }
    }

    /// Short user-facing label.
    ///
    /// `ID`'s label is deliberately ASCII: it is AutoCAD's own command word, it
    /// needs no translation, and every other label here is the recorded CJK
    /// baseline (`crates/cad-app/src/tests/cjk_baseline.rs`) — new user-visible
    /// copy belongs in the i18n catalog (`measure.kind.id`), not here.
    pub fn label(self) -> &'static str {
        match self {
            Self::Distance => "距离",
            Self::PolylineLength => "折线长度",
            Self::Angle => "角度",
            Self::Area => "面积",
            Self::Id => "ID",
            // SketchUp's own word; ASCII like ID (no new CJK literal).
            Self::Protractor => "PROTRACTOR",
        }
    }
}
/// The guide a guide-mode measurement writes when it completes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideMode {
    /// `DIST GUIDE`: an infinite line through the two captured points.
    DistanceLine,
    /// `PROTRACTOR GUIDE`: an infinite line from the vertex along the second ray.
    ProtractorLine,
}
impl GuideMode {
    /// The measurement kind this mode starts.
    pub fn measurement_kind(self) -> MeasurementToolKind {
        match self {
            Self::DistanceLine => MeasurementToolKind::Distance,
            Self::ProtractorLine => MeasurementToolKind::Protractor,
        }
    }
}
/// Snapshot of an in-progress measurement for the UI preview layer.
#[derive(Debug, Clone, PartialEq)]
pub struct MeasurementPreview {
    pub kind: MeasurementToolKind,
    /// Captured points in order.
    pub points: Vec<Point3>,
    /// Live cursor position, if any; never part of a result until captured.
    pub cursor: Option<Point3>,
    /// Captured points still needed before the measurement is defined.
    pub remaining: usize,
    /// Whether the current capture can be evaluated. Open-ended tools are still
    /// `ready` only after an explicit confirm.
    pub ready: bool,
}
impl MeasurementPreview {
    /// Whether the captured points can be committed right now.
    ///
    /// Open-ended tools (polyline/area) are only confirmable after an explicit
    /// confirm; auto-completing tools commit as soon as they are ready. The UI
    /// uses this to enable its confirm affordance without guessing.
    pub fn can_confirm(&self) -> bool {
        self.ready
    }

    /// One-line, locale-facing capture step for the tool panel.
    ///
    /// Kept in `cad-app` so the UI layer never re-implements the state
    /// machine's counting rules.
    pub fn status_line(&self) -> String {
        // The Protractor captures in SketchUp's order, so its prompts name the
        // step instead of only counting (locale-neutral ASCII, like the new
        // CAD-side tool copy).
        if self.kind == MeasurementToolKind::Protractor {
            return match self.points.len() {
                0 => "protractor: pick the angle vertex".to_string(),
                1 => "protractor: pick a point on the first ray".to_string(),
                _ => "protractor: pick a point on the second ray".to_string(),
            };
        }
        if self.remaining > 0 {
            format!(
                "{}：已选 {} 点，还需 {} 点",
                self.kind.label(),
                self.points.len(),
                self.remaining
            )
        } else if self.ready {
            format!(
                "{}：已选 {} 点，可确认",
                self.kind.label(),
                self.points.len()
            )
        } else {
            format!("{}：已选 {} 点", self.kind.label(), self.points.len())
        }
    }
}
/// Measurement tool state machine.
#[derive(Debug, Clone)]
pub struct MeasurementTool {
    kind: MeasurementToolKind,
    points: Vec<Point3>,
    cursor: Option<Point3>,
    /// Snap provenance of each captured point, positionally parallel to
    /// [`Self::points`].
    ///
    /// A captured point with no object snap stores `None` rather than a
    /// fabricated provenance. Every capture pushes exactly one entry, so the
    /// vectors cannot drift; cancel/new drops the whole tool (and therefore the
    /// list), so a stale pick can never be attributed to a later measurement.
    snaps: Vec<Option<InputSnap>>,
}
impl MeasurementTool {
    pub fn new(kind: MeasurementToolKind) -> Self {
        Self {
            kind,
            points: Vec::new(),
            cursor: None,
            snaps: Vec::new(),
        }
    }

    pub fn kind(&self) -> MeasurementToolKind {
        self.kind
    }

    pub fn points(&self) -> &[Point3] {
        &self.points
    }

    pub fn cursor(&self) -> Option<Point3> {
        self.cursor
    }

    /// The snap provenance of the most recently captured point, if any.
    ///
    /// `None` means "no object snap resolved for that pick" — it is never a
    /// fabricated `analytic` provenance.
    pub fn snap(&self) -> Option<&InputSnap> {
        self.snaps.last().and_then(Option::as_ref)
    }

    /// Snap provenance of every captured point, positionally parallel to
    /// [`Self::points`].
    ///
    /// The measurement summary reads this to decide whether the result is a raw
    /// user-point measurement or one derived from snapped object geometry (and
    /// how exact that geometry is).
    pub fn snaps(&self) -> &[Option<InputSnap>] {
        &self.snaps
    }

    /// Move the preview cursor without capturing a point.
    pub fn set_cursor(&mut self, cursor: Option<Point3>) {
        self.cursor = cursor;
    }

    /// Capture one point with the snap provenance the host resolved for it.
    ///
    /// Capture is unbounded; [`Self::is_ready`] decides when an evaluation is
    /// defined. The provenance is stored beside the point it belongs to, so the
    /// report and the measurement summary read the same picks the preview shows.
    pub fn push_point_with_snap(&mut self, point: Point3, snap: Option<InputSnap>) {
        self.points.push(point);
        self.snaps.push(snap);
    }

    /// Capture one point without snap provenance.
    ///
    /// Used by callers with no acquisition layer (`Points` payloads, tests). The
    /// stored provenance is cleared, so a stale snap from a previous pick can
    /// never be attributed to this one.
    pub fn push_point(&mut self, point: Point3) {
        self.push_point_with_snap(point, None);
    }

    pub fn is_ready(&self) -> bool {
        match self.kind.exact_points() {
            Some(exact) => self.points.len() == exact,
            None => self.points.len() >= self.kind.min_points(),
        }
    }

    /// True when the tool commits as soon as it is ready (no explicit confirm).
    pub fn auto_ready(&self) -> bool {
        self.kind.auto_completes() && self.is_ready()
    }

    pub fn remaining(&self) -> usize {
        self.kind.min_points().saturating_sub(self.points.len())
    }

    pub fn preview(&self) -> MeasurementPreview {
        MeasurementPreview {
            kind: self.kind,
            points: self.points.clone(),
            cursor: self.cursor,
            remaining: self.remaining(),
            ready: self.is_ready(),
        }
    }
}
