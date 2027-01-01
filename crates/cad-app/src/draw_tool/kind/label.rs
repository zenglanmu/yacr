#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawToolKind {
    /// Short user-facing label. The shell substitutes the catalog label for the
    /// same ordering, so this is a default/fallback, not the chrome source.
    pub fn label(self) -> &'static str {
        match self {
            Self::Line => "直线",
            Self::Circle => "圆",
            Self::Arc => "圆弧",
            Self::Arc2Point => "ARC2POINT",
            Self::Polyline => "多段线",
            // FREEHAND uses the ASCII fallback like POINT/SPLINE (no new CJK).
            Self::Freehand => "FREEHAND",
            // POSITION CAMERA uses the ASCII fallback like the other new kinds.
            Self::PositionCamera => "CAMERA",
            Self::Walk => "WALK",
            Self::LookAround => "LOOKAROUND",
            Self::Rectang => "矩形",
            Self::Ellipse => "椭圆",
            Self::Polygon => "正多边形",
            // POINT/SPLINE deliberately use locale-neutral ASCII fallback labels:
            // the ADR fence forbids new CJK literals on the Rust side, and the
            // shell substitutes the catalog label for chrome anyway, so `label()`
            // stays a non-chrome fallback here (see the CJK baseline test).
            Self::Point => "POINT",
            Self::Spline => "SPLINE",
            Self::Move => "移动",
            Self::Trim => "修剪",
            Self::Copy => "复制",
            Self::Extend => "延伸",
            Self::Rotate => "旋转",
            Self::Scale => "缩放",
            Self::Mirror => "镜像",
            Self::Offset => "偏移",
            // CHAMFER/FILLET use locale-neutral ASCII fallback labels, exactly like
            // POINT/SPLINE: the ADR fence forbids new CJK literals on the Rust side
            // and the shell substitutes the catalog label for chrome anyway.
            Self::Chamfer => "CHAMFER",
            Self::Fillet => "FILLET",
            // ARRAYRECT/ARRAYPOLAR use locale-neutral ASCII fallback labels,
            // exactly like POINT/SPLINE/CHAMFER/FILLET: the ADR fence forbids new
            // CJK literals on the Rust side and the shell substitutes the catalog
            // label for chrome anyway.
            Self::ArrayRect => "ARRAYRECT",
            Self::ArrayPolar => "ARRAYPOLAR",
            // ALIGN uses a locale-neutral ASCII fallback label, exactly like
            // POINT/SPLINE/CHAMFER/FILLET/ARRAY*: the ADR fence forbids new CJK
            // literals on the Rust side and the shell substitutes the catalog label
            // for chrome anyway.
            Self::Align => "ALIGN",
            // STRETCH uses a locale-neutral ASCII fallback label, exactly like
            // POINT/SPLINE/CHAMFER/FILLET/ARRAY*/ALIGN: the ADR fence forbids new
            // CJK literals on the Rust side and the shell substitutes the catalog
            // label for chrome anyway.
            Self::Stretch => "STRETCH",
            // DIMLINEAR/DIMALIGNED use locale-neutral ASCII fallback labels,
            // exactly like POINT/SPLINE/CHAMFER/FILLET/ARRAY*/ALIGN/STRETCH: the
            // ADR fence forbids new CJK literals on the Rust side and the shell
            // substitutes the catalog label for chrome anyway.
            Self::DimLinear => "DIMLINEAR",
            Self::DimAligned => "DIMALIGNED",
            // DIMROTATED shares the locale-neutral ASCII fallback rule.
            Self::DimRotated => "DIMROTATED",
            // DIMRADIUS/DIMDIAMETER/DIMCENTER use locale-neutral ASCII fallback
            // labels, exactly like the other post-ADR-0015 kinds: the ADR fence
            // forbids new CJK literals on the Rust side and the shell substitutes
            // the catalog label for chrome anyway.
            Self::DimRadius => "DIMRADIUS",
            Self::DimDiameter => "DIMDIAMETER",
            Self::DimCenter => "DIMCENTER",
            // DIMANGULAR/DIMORDINATE use locale-neutral ASCII fallback labels,
            // exactly like the other post-ADR-0015 kinds: the ADR fence forbids
            // new CJK literals on the Rust side and the shell substitutes the
            // catalog label for chrome anyway.
            Self::DimAngular => "DIMANGULAR",
            Self::DimOrdinate => "DIMORDINATE",
            // DIMBASELINE/DIMCONTINUE use locale-neutral ASCII fallback labels,
            // exactly like the other dimension kinds.
            Self::DimBaseline => "DIMBASELINE",
            Self::DimContinue => "DIMCONTINUE",
            // HATCH uses a locale-neutral ASCII fallback label, exactly like the
            // other post-ADR-0015 kinds: the ADR fence forbids new CJK literals on
            // the Rust side and the shell substitutes the catalog label for chrome
            // anyway.
            Self::Hatch => "HATCH",
            // TEXT uses a locale-neutral ASCII fallback label, exactly like the
            // other post-ADR-0015 kinds: the ADR fence forbids new CJK literals on
            // the Rust side and the shell substitutes the catalog label for chrome
            // anyway.
            Self::Text => "TEXT",
            // TEXTEDIT uses a locale-neutral ASCII fallback label, exactly like
            // the other post-ADR-0015 kinds: the ADR fence forbids new CJK
            // literals on the Rust side and the shell substitutes the catalog
            // label for chrome anyway.
            Self::TextEdit => "TEXTEDIT",
            // MLEADER uses a locale-neutral ASCII fallback label, exactly like the
            // other post-ADR-0015 kinds: the ADR fence forbids new CJK literals on
            // the Rust side and the shell substitutes the catalog label anyway.
            Self::MLeader => "MLEADER",
            // MTEXT shares the same locale-neutral fallback rule (no new CJK on
            // the Rust side; the catalog carries the chrome copy).
            Self::MText => "MTEXT",
            // The clipboard cluster uses locale-neutral ASCII fallback labels for
            // the same reason (no new CJK literals on the Rust side; the shell
            // substitutes the catalog label for chrome).
            Self::CopyBase => "COPYBASE",
            Self::CutBase => "CUTBASE",
            Self::PasteClip => "PASTECLIP",
            // HATCHPOINT uses a locale-neutral ASCII fallback label, exactly like
            // HATCH and the other post-ADR-0015 kinds: the ADR fence forbids new
            // CJK literals on the Rust side and the shell substitutes the catalog
            // label for chrome anyway.
            Self::HatchPoint => "HATCHPOINT",
            // HATCHPICK is the HATCH command's pick-points capture: a locale-neutral
            // ASCII fallback label, like HATCH/HATCHPOINT.
            Self::HatchPick => "HATCHPICK",
            // BREAK shares the same locale-neutral fallback rule (no new CJK on
            // the Rust side; the catalog carries the chrome copy).
            Self::Break => "BREAK",
            Self::BreakAtPoint => "BREAKATPOINT",
            // DIVIDE/LENGTHEN share the same locale-neutral fallback rule.
            Self::Divide => "DIVIDE",
            Self::Lengthen => "LENGTHEN",
            Self::InsertBlock => "INSERT",
            Self::ScaleText => "SCALETEXT",
            Self::BlockDefine => "BLOCK",
            // PASTEBLOCK shares the locale-neutral ASCII fallback rule.
            Self::PasteBlock => "PASTEBLOCK",
            // XLINE/RAY share the same locale-neutral fallback rule.
            Self::XLine => "XLINE",
            Self::Ray => "RAY",
            // The CIRCLE construction options share the same locale-neutral
            // fallback rule; the canonical selectors are their labels.
            Self::Circle2P => "CIRCLE 2P",
            Self::Circle3P => "CIRCLE 3P",
            Self::CircleDiameter => "CIRCLE D",
            Self::CircleTtr => "CIRCLE TTR",
            // WIPEOUT shares the locale-neutral ASCII fallback rule.
            Self::Wipeout => "WIPEOUT",
            // POLYGON CIRCUMSCRIBED: the canonical multi-word selector is also the
            // locale-neutral fallback label.
            Self::PolygonCircumscribed => "POLYGON CIRCUMSCRIBED",
            // BOUNDARY shares the locale-neutral ASCII fallback rule.
            Self::Boundary => "BOUNDARY",
            // CHAMFEREDGE and PRESSPULL share the locale-neutral ASCII fallback
            // rule.
            Self::ChamferEdge => "CHAMFEREDGE",
            Self::FilletEdge => "FILLETEDGE",
            Self::PressPull => "PRESSPULL",
            Self::Extrude => "EXTRUDE",
            Self::Revolve => "REVOLVE",
            Self::WeldSymbol => "WELDSYMBOL",
            Self::DatumPlane => "DATUMPLANE",
            Self::DatumAxis => "DATUMAXIS",
            Self::DraftCheck => "DRAFTCHECK",
            Self::Thicken => "THICKEN",
            Self::Sweep => "SWEEP",
            Self::Loft => "LOFT",
            Self::FollowMe => "FOLLOWME",
            Self::RectangRotated => "RECTANGROTATED",
            Self::Pie => "PIE",
            Self::Slice => "SLICE",
            // 3DALIGN uses the same locale-neutral ASCII fallback rule.
            Self::Align3D => "3DALIGN",
        }
    }

    /// The capture arity: an exact complement, or an open-ended minimum.
    pub fn arity(self) -> PointArity {
        match self {
            // PLINE and SPLINE are the two open-ended captures: at least two
            // vertices (PLINE) / four fit points (SPLINE), more accepted,
            // finished with Enter. WIPEOUT is the same open-ended shape with the
            // three-vertex minimum a real closed ring needs.
            Self::Polyline => PointArity::AtLeast(2),
            // MLEADER is the **open-ended text** capture: the arrow position,
            // then each additional leader point (the points between the ends are
            // bends), and the last captured point is the landing point. Two
            // points are the minimum, so the ordinary arrow→landing double click
            // still produces the legacy two-vertex leader; the terminal text
            // step completes the capture (Enter submits the text).
            Self::MLeader => PointArity::AtLeast(2),
            // LINE is a continuous chain: the first pick starts it and every
            // further pick extends it until Enter (or Close). Two points are the
            // minimum, so a two-point capture still commits exactly one LINE and
            // the existing single-segment path is preserved.
            Self::Line => PointArity::AtLeast(2),
            Self::Freehand => PointArity::AtLeast(2),
            Self::PositionCamera => PointArity::Exact(2),
            Self::Walk | Self::LookAround => PointArity::Exact(1),
            Self::Spline => PointArity::AtLeast(4),
            Self::Wipeout => PointArity::AtLeast(3),
            // HATCHPICK is the bare HATCH command's *Pick points* capture: one
            // internal point is the minimum and every further point adds its own
            // boundary region to the same fill, finished with Enter (Esc cancels).
            // The payload (`DrawIntent::HatchPoints`) already carries N seeds.
            Self::HatchPick => PointArity::AtLeast(1),
            // DIMBASELINE/DIMCONTINUE: the base **pick** consumes the first
            // capture step (it is stored as a point too), so the minimum is the
            // pick plus **one measured point** — a base pick alone must never be
            // confirmable. More points are accepted; Enter finishes the capture.
            Self::DimBaseline | Self::DimContinue => PointArity::AtLeast(2),
            // Start, a point on the arc, end; two axis endpoints plus the
            // other-axis distance; base, reference, target; or the two dimension
            // origins plus the dimension-line location.
            Self::Arc
            // ARC2POINT: start, end, bulge point — three picks like ARC.
            | Self::Arc2Point
            | Self::Ellipse
            | Self::Scale
            | Self::DimLinear
            | Self::DimAligned
            // DIMROTATED: the same three picks, with the angle from the session
            // parameter channel instead of the location pick.
            | Self::DimRotated
            // CIRCLE 3P: three points on the circle (the circumcircle is the
            // same construction ARC uses).
            | Self::Circle3P
            // DIMANGULAR: two entity picks plus the dimension-arc location. That
            // is the **shorter** of its two forms and therefore the static
            // minimum; the three-point form (vertex, two side points and the same
            // location) takes one more capture, declared by
            // [`Self::extended_point_count`] and resolved by the capture state
            // machine once the first step is a point rather than a line pick.
            | Self::DimAngular => PointArity::Exact(3),
            // ALIGN: the first source point, its destination, then the second
            // source point and its destination (ADR 0016 decision F). STRETCH: the
            // two opposite corners of the crossing window, then the base point and
            // the displacement point (ADR 0016 decision E).
            Self::Align | Self::Stretch => PointArity::Exact(4),
            // 3DALIGN: three source/destination point pairs, interleaved in
            // AutoCAD's source-then-destination order exactly like ALIGN.
            Self::Align3D => PointArity::Exact(6),
            // One side/distance point, one point placement, the ARRAYPOLAR
            // centre, the single arc/circle pick of DIMCENTER, or TEXT's single
            // insertion point (its text is a typed string, not a point).
            Self::Offset
            | Self::Point
            | Self::ArrayPolar
            | Self::DimCenter
            | Self::Text
            // TEXTEDIT's single captured step is its entity pick.
            | Self::TextEdit
            // COPYBASE/CUTBASE capture their one base point; PASTECLIP and
            // PASTEBLOCK capture their one insertion point.
            | Self::CopyBase
            | Self::CutBase
            | Self::PasteClip
            | Self::PasteBlock
            // HATCHPOINT/BOUNDARY capture the one internal point the boundary is
            // discovered from.
            | Self::HatchPoint
            | Self::Boundary
            // INSERT captures its one insertion point; the block name is the
            // terminal typed text, not a point. BLOCK captures its one base
            // point; the block name is the terminal typed text.
            | Self::InsertBlock
            | Self::BlockDefine => PointArity::Exact(1),
            // CHAMFEREDGE/FILLETEDGE accept **one or more** edge picks in one
            // capture: the first pick names the edge seed on the selected exact
            // solid, every further pick adds another seed (in pick order) and
            // Enter applies the whole set. The minimum is one, so a single-pick
            // capture still commits exactly the same single-edge command.
            Self::ChamferEdge | Self::FilletEdge => PointArity::AtLeast(1),
            // PRESSPULL keeps its one pixel pick hit point (the kernel's face
            // selector seed).
            Self::PressPull => PointArity::Exact(1),
            // EXTRUDE is the zero-point pre-selection shape: the selected closed
            // profile is the input and the distance is the typed channel.
            // FOLLOWME is the same shape with no parameter at all: the selected
            // profile and path are the whole input.
            Self::Extrude
            | Self::Revolve
            | Self::FollowMe
            | Self::WeldSymbol
            | Self::DatumPlane
            | Self::DatumAxis
            | Self::DraftCheck
            | Self::Thicken
            | Self::Sweep
            | Self::Loft => PointArity::Exact(0),
            // ARRAYRECT captures no points: it is defined entirely by the session
            // typed parameters plus the selection snapshot, so its complement is
            // the zero-point exact arity (ready as soon as the selection is
            // non-empty). HATCH has the same pre-selection shape: its boundary is
            // the selected entities and the parameters are the typed channel, so
            // it captures no points either. DIVIDE/LENGTHEN are the same shape: the
            // one selected curve is the input and their settings are the typed
            // channel, so they never capture a point. SCALETEXT is the same
            // zero-point pre-selection shape.
            Self::ArrayRect
            | Self::Hatch
            | Self::Divide
            | Self::Lengthen
            | Self::ScaleText => PointArity::Exact(0),
            // RECTANGROTATED/PIE/SLICE take three free points: a corner and the
            // two construction points (edge end + width point / centre + arc +
            // end), or the three points that define the cutting plane.
            Self::RectangRotated | Self::Pie | Self::Slice => PointArity::Exact(3),
            // Two endpoints, centre+radius point, two opposite rectangle
            // corners, a move/copy delta, target+boundary, or a rotate angle /
            // mirror axis.
            Self::Circle
            | Self::Rectang
            | Self::Polygon
            | Self::PolygonCircumscribed
            | Self::Move
            | Self::Trim
            | Self::Copy
            | Self::Extend
            | Self::Rotate
            | Self::Mirror
            | Self::Chamfer
            | Self::Fillet
            // DIMRADIUS/DIMDIAMETER: the entity pick plus the dimension-line
            // location.
            | Self::DimRadius
            | Self::DimDiameter
            // DIMORDINATE: the feature point and the leader endpoint.
            | Self::DimOrdinate
            // MTEXT: the two opposite corners of the wrap rectangle; its text is
            // the terminal typed step, not a point.
            | Self::MText
            // BREAK: the second break point (the first click is the entity pick
            // and the first break point in one step). BREAKATPOINT: the entity
            // pick and then the break point.
            | Self::Break
            | Self::BreakAtPoint
            // XLINE/RAY: the base point and the through point (the direction).
            | Self::XLine
            | Self::Ray
            // CIRCLE 2P: the two diameter endpoints. CIRCLE D: the centre and the
            // diameter point.
            | Self::Circle2P
            | Self::CircleDiameter
            | Self::CircleTtr => PointArity::Exact(2),
        }
    }

    /// Minimum number of points this operation needs to be defined.
    ///
    /// For a fixed-arity (`Exact`) kind this is the exact complement; for an
    /// open-ended (`AtLeast`) kind (PLINE, SPLINE) it is the minimum needed to
    /// confirm, with more points still accepted.
    pub fn required_points(self) -> usize {
        self.arity().minimum()
    }

    /// Whether this operation needs a non-empty selection before it can run.
    ///
    /// MOVE transforms existing entities, COPY duplicates them, and
    /// ROTATE/SCALE/MIRROR transform (or mirror) them; all refuse to run with no
    /// selection rather than acting on nothing. OFFSET needs exactly one selected
    /// source (enforced by the command layer). HATCH fills the selected boundary
    /// entities, so it too needs a non-empty selection before it can run.
    pub fn requires_selection(self) -> bool {
        matches!(
            self,
            Self::Move
                | Self::Copy
                | Self::Rotate
                | Self::Scale
                | Self::Mirror
                | Self::Offset
                | Self::ArrayRect
                | Self::ArrayPolar
                | Self::Align
                | Self::Align3D
                | Self::Hatch
                // DIVIDE/LENGTHEN act on the pre-selected curve, so an empty
                // selection must never be confirmable (the command requires
                // exactly one ref and refuses by name).
                | Self::Divide
                | Self::Lengthen
                // SCALETEXT rewrites the glyph height of the **selected** text
                // entities, so an empty selection must never be confirmable.
                | Self::ScaleText
                // BLOCK defines its members from the **selected** entities, so
                // an empty selection must never be confirmable.
                | Self::BlockDefine
                // COPYBASE/CUTBASE capture the **selection** into the clipboard
                // (a selection-less capture would be an empty success), so they
                // need one before they are ready. PASTECLIP/PASTEBLOCK take their
                // input from the clipboard, not the selection, so they
                // deliberately do not.
                | Self::CopyBase
                | Self::CutBase
                // CHAMFEREDGE cuts an edge of, and PRESSPULL moves a face of, the
                // **selected** exact solid, so an empty selection must never be
                // confirmable.
                | Self::ChamferEdge
                | Self::FilletEdge
                | Self::PressPull
                // SLICE cuts the **selected** exact solid; an empty selection
                // must never be confirmable.
                | Self::Slice
                // EXTRUDE reads the selected closed profile and FOLLOWME reads
                // the profile **and** the path, so an empty selection must never
                // be confirmable.
                | Self::Extrude
                | Self::Revolve
                | Self::FollowMe
                | Self::WeldSymbol
                | Self::DraftCheck
                | Self::Thicken
                | Self::Sweep
                | Self::Loft
        )
    }

    /// How many **leading** capture steps pick an existing entity rather than a
    /// free point.
    ///
    /// TRIM/EXTEND and CHAMFER/FILLET pick an entity at **every** step, so this is
    /// the whole complement. DIMRADIUS/DIMDIAMETER/DIMCENTER pick one entity first
    /// and (for the radial pair) then take a free location point, so this is `1`.
    /// Every other kind captures free points only (`0`).
    ///
    /// The capture state machine reads this to route each step: a click is an
    /// entity pick while `points.len() < picked_step_count()`, and a free point
    /// after it — except for [`Self::repeats_entity_picks`] kinds
    /// (`CHAMFEREDGE`/`FILLETEDGE`), where **every** step is an entity pick and
    /// this count is the one-pick minimum. It replaces the old "all steps are
    /// picks" boolean, which could not express a mixed capture. A kind with a
    /// [`Self::has_mixed_first_step`] step
    /// is routed by its **live plan** instead (the first capture chooses the
    /// form), so for DIMANGULAR this count is the two-line reading, not a rule
    /// that the first step must be a pick.
    pub fn picked_step_count(self) -> usize {
        match self {
            Self::Trim | Self::Extend | Self::Chamfer | Self::Fillet => self.required_points(),
            // DIMBASELINE/DIMCONTINUE pick the base dimension they extend (ADR
            // 0017 decision C, P5f) before any free point.
            Self::DimRadius
            | Self::DimDiameter
            | Self::DimCenter
            | Self::DimBaseline
            | Self::DimContinue => 1,
            // BREAK's first click is the entity pick **and** the first break
            // point; the second click is a free point. BREAKATPOINT's first click
            // is only the entity pick; the second is the break point.
            Self::Break | Self::BreakAtPoint => 1,
            // TEXTEDIT picks the text entity it will edit as its only step.
            Self::TextEdit => 1,
            // CHAMFEREDGE/FILLETEDGE pick edge seeds on the selected solid; the
            // first pick is the minimum and every further pick repeats as an
            // entity pick ([`Self::repeats_entity_picks`]). PRESSPULL keeps its
            // one face step (the pick resolves a seed point, not an identity).
            Self::ChamferEdge | Self::FilletEdge | Self::PressPull => 1,
            // DIMANGULAR's first step is the **mixed** line-pick-or-vertex step
            // ([`Self::has_mixed_first_step`]) and its second is the second line;
            // both count here so a two-line capture has two resolved refs. The
            // three-point form resolves no ref at all, which is why the live
            // capture plan — not this static count — is what readiness checks.
            Self::DimAngular => 2,
            // CIRCLE TTR picks two tangent objects before the typed radius.
            Self::CircleTtr => 2,
            _ => 0,
        }
    }

    /// Whether **every** capture step is an entity pick that repeats after the
    /// first one (`CHAMFEREDGE` / `FILLETEDGE` multi-edge runs, Round 61).
    ///
    /// These kinds' minimum is one pick ([`Self::picked_step_count`] is `1`) and
    /// their arity is open-ended ([`Self::arity`] is `AtLeast(1)`), but unlike
    /// every other open-ended kind a later step is **not** a free point: the user
    /// keeps clicking edges on the selected body and each click stores both the
    /// pixel hit point (the kernel edge seed) and the resolved body ref. Enter
    /// finishes the capture and the whole ordered seed list is applied as one
    /// transaction. The capture plan reads this predicate instead of deriving the
    /// step from the point count.
    pub fn repeats_entity_picks(self) -> bool {
        matches!(self, Self::ChamferEdge | Self::FilletEdge)
    }

    /// Whether the kind's capture starts with a **mixed** step: a line pick *or*
    /// a free point ([`CaptureStep::PickOrPoint`]).
    ///
    /// Only DIMANGULAR has one today, because only its first prompt is a real
    /// choice in AutoCAD ("select a line **or** specify a vertex"). The step's
    /// transition rules (which form the first capture selects, and the named
    /// refusal for a mixed sequence) live on the capture state machine.
    pub fn has_mixed_first_step(self) -> bool {
        matches!(self, Self::DimAngular)
    }
}
