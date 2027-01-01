// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
//! Point-captured intents for [`DrawTool`].
//!
//! Split out of `draw_tool/mod.rs`. Every arm here reads the capture's points
//! exactly as clicked; the session-owned values (side counts, distances, text
//! height) stay on the typed channel read by the command layer. The zero-point
//! kinds return in [`super::intent_zero_point`] before this mapping runs, so the
//! defensive fallback is unreachable for a complete capture.

use super::*;

impl DrawTool {
    /// The intent for a point-captured kind (the zero-point kinds already ran).
    pub(super) fn points_intent(&self) -> CadResult<DrawIntent> {
        let a = self.points[0];
        // One-point tools (OFFSET, ARRAYPOLAR) never index a second point;
        // `unwrap_or(a)` is a harmless placeholder only ever used when a kind's arm
        // does not read `b`.
        let b = self.points.get(1).copied().unwrap_or(a);
        Ok(match self.kind {
            DrawToolKind::Line => {
                if self.points.len() == 2 && !self.line_closed() {
                    DrawIntent::Line { start: a, end: b }
                } else {
                    let mut points = self.points.clone();
                    if self.line_closed() {
                        // The capture stores the first point once; the closing
                        // segment is the one that returns to it.
                        points.push(points[0]);
                    }
                    DrawIntent::LineChain { points }
                }
            }
            // XLINE/RAY: the base point and the through point exactly as clicked.
            // The clip box, span and finite-segment reduction live in the command
            // layer, so the capture never invents a length.
            DrawToolKind::XLine => DrawIntent::XLine {
                base: a,
                through: b,
            },
            DrawToolKind::Ray => DrawIntent::Ray {
                base: a,
                through: b,
            },
            DrawToolKind::Circle => DrawIntent::Circle { center: a, edge: b },
            // CIRCLE 2P: the two diameter endpoints exactly as clicked; the
            // midpoint/radius construction is the command layer's.
            DrawToolKind::Circle2P => DrawIntent::Circle2P {
                first: a,
                second: b,
            },
            // CIRCLE 3P: the three clicked points; the circumcircle comes from the
            // shared `arc_parameters` helper in the command layer.
            DrawToolKind::Circle3P => DrawIntent::Circle3P {
                first: a,
                second: b,
                third: self.points[2],
            },
            // CIRCLE D: the centre and the diameter point exactly as clicked; the
            // half-distance radius is the command layer's.
            DrawToolKind::CircleDiameter => DrawIntent::CircleDiameter {
                center: a,
                diameter: b,
            },
            // CIRCLE TTR: the two resolved entity refs and their raw clicks.
            DrawToolKind::CircleTtr => DrawIntent::CircleTtr {
                first: self.picks.first().cloned().ok_or_else(|| {
                    CadError::InvalidInput("circle.ttr: the first tangent object is missing".into())
                })?,
                second: self.picks.get(1).cloned().ok_or_else(|| {
                    CadError::InvalidInput(
                        "circle.ttr: the second tangent object is missing".into(),
                    )
                })?,
                first_pick: a,
                second_pick: b,
            },
            DrawToolKind::Arc => DrawIntent::Arc {
                points: [a, b, self.points[2]],
            },
            DrawToolKind::Arc2Point => DrawIntent::Arc2Point {
                start: a,
                end: b,
                bulge: self.points[2],
            },
            // PLINE: every captured vertex, in order. The open-ended capture is
            // refused above while below the minimum, so `points` has at least
            // the two vertices the command layer requires.
            DrawToolKind::Polyline => DrawIntent::Polyline {
                points: self.points.clone(),
            },
            // FREEHAND: the sampled hand path, in order, committed through the
            // existing `SKETCH` write. The open-ended capture is refused above
            // while below the two-point minimum, so the command always receives
            // a real stroke.
            DrawToolKind::Freehand => DrawIntent::Freehand {
                points: self.points.clone(),
            },
            // POSITION CAMERA: the eye and the point it looks at, exactly as
            // clicked; the handler builds the camera frame.
            DrawToolKind::PositionCamera => DrawIntent::PositionCamera { eye: a, target: b },
            DrawToolKind::Walk => DrawIntent::Walk { destination: a },
            DrawToolKind::LookAround => DrawIntent::LookAround { target: a },
            // WIPEOUT: every captured boundary vertex, in order. The open-ended
            // capture is refused above while below the three-point minimum, so the
            // command layer always receives a real ring; the plane/duplicate/area
            // refusals and the `AcDbWipeout` stamp are the command's.
            DrawToolKind::Wipeout => DrawIntent::Wipeout {
                points: self.points.clone(),
            },
            // HATCH pick points: every captured internal point, in pick order,
            // plus the capture's creation-time boundary options. The boundary
            // discovery and every refusal belong to the command layer.
            DrawToolKind::HatchPick => DrawIntent::HatchPoints {
                seeds: self.points.clone(),
                options: self.hatch_options.clone(),
            },
            // RECTANG: the two captured corners exactly as clicked. The
            // geometry-side refusal (non-finite, degenerate, non-coplanar) and
            // the canonical vertex ordering live in the command layer, so the
            // edit tool's capture never invents or reorders a corner.
            DrawToolKind::Rectang => DrawIntent::Rect {
                corner1: a,
                corner2: b,
            },
            // ELLIPSE: the three captured picks exactly as clicked, in order. The
            // geometry-side construction, axis swap and degeneracy refusals live
            // in the command layer, so the tool never invents a centre or ratio.
            DrawToolKind::Ellipse => DrawIntent::Ellipse {
                p1: a,
                p2: b,
                p3: self.points[2],
            },
            // POLYGON: the centre and radius point exactly as clicked; the side
            // count is the session sysvar read by the command layer, so the
            // capture never invents a vertex count.
            DrawToolKind::Polygon => DrawIntent::Polygon {
                center: a,
                radius_point: b,
            },
            // POLYGON CIRCUMSCRIBED: the centre and the tangent-circle point
            // exactly as clicked. The vertex radius `R = r / cos(π/n)`, the
            // half-step rotation and every refusal live in the command layer, so
            // the capture never invents a vertex or a radius.
            DrawToolKind::PolygonCircumscribed => DrawIntent::PolygonCircumscribed {
                center: a,
                radius_point: b,
            },
            // POINT: the single captured click. A single point has no coplanarity
            // constraint, so the intent carries no plane.
            DrawToolKind::Point => DrawIntent::Point { position: a },
            // TEXT: the single captured insertion point plus the submitted text.
            // The height is the session typed channel read by the command layer,
            // and the text presence was enforced above.
            DrawToolKind::Text => DrawIntent::Text {
                position: a,
                text: self.text.clone().ok_or_else(|| {
                    CadError::InvalidInput(
                        "tool.text_required: TEXT needs its text before commit".into(),
                    )
                })?,
            },
            // INSERT: the one captured insertion point plus the block name from the
            // terminal text channel. Point-then-name: presence was enforced above,
            // so `unwrap_or_default()` can never silently stand in for a missing
            // name (the command re-validates an empty name as a named refusal).
            DrawToolKind::InsertBlock => DrawIntent::InsertBlock {
                insertion: a,
                name: self.text.clone().unwrap_or_default(),
            },
            // MLEADER: every captured point in order (first = arrow, last =
            // landing, the points between = bends) plus the submitted text. The
            // open-ended capture guarantees at least two points; an empty bends
            // list is the legacy two-click leader, and every style value is
            // resolved by the command layer from the drawing's `MLeaderStyle`
            // table, so nothing style-shaped rides the intent.
            DrawToolKind::MLeader => DrawIntent::MLeader {
                arrow: a,
                bends: if self.points.len() > 2 {
                    self.points[1..self.points.len() - 1].to_vec()
                } else {
                    Vec::new()
                },
                landing: self.points.last().copied().unwrap_or(b),
                text: self.text.clone().ok_or_else(|| {
                    CadError::InvalidInput(
                        "tool.text_required: MLEADER needs its text before commit".into(),
                    )
                })?,
            },
            // MTEXT: the two captured corners plus the submitted text. The wrap
            // width is derived by the host from the opposite corner (the intent
            // carries the raw clicks); the height, rotation and attachment are the
            // documented defaults resolved by the caller, never captured here.
            DrawToolKind::MText => DrawIntent::MText {
                first: a,
                opposite: b,
                text: self.text.clone().ok_or_else(|| {
                    CadError::InvalidInput(
                        "tool.text_required: MTEXT needs its text before commit".into(),
                    )
                })?,
            },
            // TEXTEDIT: the ref resolved at pick time plus the replacement text.
            // The command re-reads the entity at apply time, so a stale pick is
            // refused there instead of being silently retargeted.
            DrawToolKind::TextEdit => DrawIntent::TextEdit {
                target: self.picks[0].clone(),
                text: self.text.clone().ok_or_else(|| {
                    CadError::InvalidInput(
                        "tool.text_required: TEXTEDIT needs its replacement text before commit"
                            .into(),
                    )
                })?,
            },
            // SPLINE: every captured fit point, in order. The open-ended capture is
            // refused above while below the four-point minimum, so the command
            // layer always receives at least four fit points.
            DrawToolKind::Spline => DrawIntent::Spline {
                fit_points: self.points.clone(),
            },
            DrawToolKind::Move => DrawIntent::Move {
                delta: Point3 {
                    x: b.x - a.x,
                    y: b.y - a.y,
                    z: b.z - a.z,
                },
            },
            DrawToolKind::Copy => DrawIntent::Copy {
                delta: Point3 {
                    x: b.x - a.x,
                    y: b.y - a.y,
                    z: b.z - a.z,
                },
            },
            DrawToolKind::Trim => DrawIntent::Trim {
                target: self.picks[0].clone(),
                boundary: self.picks[1].clone(),
                pick_point: a,
            },
            DrawToolKind::Extend => DrawIntent::Extend {
                target: self.picks[0].clone(),
                boundary: self.picks[1].clone(),
                pick_point: a,
            },
            // BREAK: with the plain two-click form the first click resolved the
            // target **and** is the first break point. With the `F` override the
            // first click only resolved the target and `points[1]`/`points[2]`
            // are the two break points.
            DrawToolKind::Break => {
                let (first, second) = if self.point_target == Some(3) {
                    (self.points[1], self.points[2])
                } else {
                    (a, b)
                };
                DrawIntent::Break {
                    target: self.picks[0].clone(),
                    first,
                    second,
                }
            }
            // BREAKATPOINT: first click = target, second = projected break point.
            DrawToolKind::BreakAtPoint => DrawIntent::BreakAtPoint {
                target: self.picks[0].clone(),
                point: b,
            },
            // ROTATE: the absolute direction angle from `base` to the second
            // point, measured about +Z from the +X axis. A zero-length direction
            // (or one differing only in Z) has no defined angle, so it is refused
            // rather than silently becoming a 0° no-op.
            DrawToolKind::Rotate => {
                if (b.x - a.x).hypot(b.y - a.y) <= MIN_DIRECTION_EXTENT {
                    return Err(CadError::InvalidInput(
                        "rotate direction point must differ from the base".into(),
                    ));
                }
                let angle = (b.y - a.y).atan2(b.x - a.x);
                if !angle.is_finite() {
                    return Err(CadError::InvalidInput(
                        "rotate direction must define a finite angle".into(),
                    ));
                }
                DrawIntent::Rotate { base: a, angle }
            }
            // SCALE: factor = |target − base| / |reference − base|; a degenerate
            // reference (== base) is an explicit refusal, never an infinite scale.
            DrawToolKind::Scale => {
                let reference = distance(a, b);
                if !reference.is_finite() || reference <= 0.0 {
                    return Err(CadError::InvalidInput(
                        "scale reference point must differ from the base".into(),
                    ));
                }
                let target = distance(a, self.points[2]);
                let factor = target / reference;
                if !factor.is_finite() || factor <= 0.0 {
                    return Err(CadError::InvalidInput(
                        "scale factor must be positive and finite".into(),
                    ));
                }
                DrawIntent::Scale { base: a, factor }
            }
            // MIRROR: the axis is the line through the two points; an axis of zero
            // length is refused rather than reflecting across a made-up line.
            DrawToolKind::Mirror => {
                if (b.x - a.x).hypot(b.y - a.y) <= MIN_DIRECTION_EXTENT {
                    return Err(CadError::InvalidInput(
                        "mirror axis needs two distinct points".into(),
                    ));
                }
                DrawIntent::Mirror { p1: a, p2: b }
            }
            // OFFSET: the single captured point is the side/distance point; the
            // source is the session selection, resolved by the command layer.
            DrawToolKind::Offset => DrawIntent::Offset { side_point: a },
            // COPYBASE/CUTBASE: the single captured point is the clipboard base
            // point; the source is the selection snapshot taken at tool start and
            // the selected entities are resolved by the command layer. Which of the
            // two commands runs (and therefore whether the captured refs are also
            // deleted) is decided by the host from the active `CommandId`, so the
            // intent carries only the point the user clicked.
            DrawToolKind::CopyBase | DrawToolKind::CutBase => DrawIntent::CopyBase { base: a },
            // PASTECLIP: the single captured point is the insertion point; the
            // clipboard is the input and the translation + fresh ids are the
            // command layer's.
            DrawToolKind::PasteClip => DrawIntent::PasteClip { insertion: a },
            // PASTEBLOCK: the single captured point is the insertion point; the
            // clipboard becomes the new auto-named block definition and the
            // reference transform is the command layer's.
            DrawToolKind::PasteBlock => DrawIntent::PasteBlock { insertion: a },
            // CHAMFER/FILLET: the two resolved refs and the two raw pick points,
            // in pick order. The distances/radius are the session typed channel,
            // read by the command layer, so the intent stays the pure description
            // of what the user clicked.
            DrawToolKind::Chamfer => DrawIntent::Chamfer {
                first: self.picks[0].clone(),
                second: self.picks[1].clone(),
                pick_first: a,
                pick_second: b,
            },
            DrawToolKind::Fillet => DrawIntent::Fillet {
                first: self.picks[0].clone(),
                second: self.picks[1].clone(),
                pick_first: a,
                pick_second: b,
            },
            // CHAMFEREDGE: the selected body (resolved at pick time) and every
            // pixel pick hit point in capture order, one kernel nearest-edge
            // seed per click. A single click is the one-seed list (the old
            // one-edge run). The distances are the session typed channel.
            DrawToolKind::ChamferEdge => DrawIntent::ChamferEdge {
                body: self.picks[0].clone(),
                seeds: self.points.clone(),
            },
            // FILLETEDGE: the same body+seeds shape; the kernel resolves each
            // edge from its seed, in order, and the radius is the session typed
            // channel.
            DrawToolKind::FilletEdge => DrawIntent::FilletEdge {
                body: self.picks[0].clone(),
                seeds: self.points.clone(),
            },
            // PRESSPULL: the same body+seed shape; the kernel resolves the face
            // from the seed and the signed distance is the session typed channel.
            DrawToolKind::PressPull => DrawIntent::PressPull {
                body: self.picks[0].clone(),
                seed: a,
            },
            // RECTANGROTATED/PIE: three free clicks, in capture order.
            DrawToolKind::RectangRotated => DrawIntent::RectangRotated {
                corner: self.points[0],
                edge_end: self.points[1],
                width_point: self.points[2],
            },
            DrawToolKind::Pie => DrawIntent::Pie {
                center: self.points[0],
                start: self.points[1],
                end: self.points[2],
            },
            // SLICE: the three free plane points, exactly as clicked. A chosen
            // non-default plane option (`XY`/`YZ`/`ZX`/`Zaxis`/`View`) carries
            // the option and its captured points; the host canonicalises it into
            // the same three-point form, so the default intent stays byte-for-byte
            // the Round 58 shape.
            DrawToolKind::Slice => {
                if self.slice_plane == SlicePlane::ThreePoints {
                    DrawIntent::Slice {
                        first: self.points[0],
                        second: self.points[1],
                        third: self.points[2],
                    }
                } else if self.slice_plane.takes_pick() {
                    // `Object`/`Surface`: the picked planar object/face ref is
                    // the whole plane input; the captured click point is not
                    // read by the host (it resolves the plane from geometry).
                    DrawIntent::SlicePick {
                        plane: self.slice_plane,
                        pick: self.picks[0].clone(),
                    }
                } else {
                    DrawIntent::SlicePlane {
                        plane: self.slice_plane,
                        points: self.points.clone(),
                    }
                }
            }
            // ARRAYPOLAR: the single captured point is the array centre; the item
            // count, fill angle and rotate-items flag are the session typed channel,
            // read by the command layer.
            DrawToolKind::ArrayPolar => DrawIntent::ArrayPolar { center: a },
            // ALIGN: the captured pairs in AutoCAD's order (source1, dest1, then
            // optionally source2, dest2 and source3, dest3). The live point target
            // fixes how many pairs the capture took; `AlignScale` is the session
            // typed channel read by the command layer, so the intent stays the pure
            // description of what the user clicked and every degeneracy refusal
            // lives in the command layer.
            DrawToolKind::Align => match self.points.len() {
                2 => DrawIntent::Align(AlignPairSet::One {
                    source: self.points[0],
                    dest: self.points[1],
                }),
                4 => DrawIntent::Align(AlignPairSet::Two {
                    source1: self.points[0],
                    dest1: self.points[1],
                    source2: self.points[2],
                    dest2: self.points[3],
                }),
                6 => DrawIntent::Align(AlignPairSet::Three {
                    sources: [self.points[0], self.points[2], self.points[4]],
                    dests: [self.points[1], self.points[3], self.points[5]],
                }),
                // The point gate above only admits the three planned counts, so
                // this arm is unreachable; refuse rather than fabricate a pair.
                count => {
                    return Err(CadError::InvalidInput(format!(
                        "align capture has {count} point(s); ALIGN takes 2, 4 or 6"
                    )))
                }
            },
            // 3DALIGN: three source/destination point pairs captured in
            // AutoCAD's interleaved order (source1, dest1, source2, dest2,
            // source3, dest3). The command layer accepts the grouped
            // three-sources-then-three-destinations `Points` payload and owns
            // every 3D frame/degeneracy/congruence refusal.
            DrawToolKind::Align3D => DrawIntent::Align3D {
                sources: [self.points[0], self.points[2], self.points[4]],
                dests: [self.points[1], self.points[3], self.points[5]],
            },
            // STRETCH: the two window corners, the base point and the displacement
            // point, exactly as captured (the enclosure classification and the
            // effective translation live in the command layer, so the intent stays
            // the pure description of what the user clicked). A polygon/lasso
            // capture carries its closed ring instead of the two corners and the
            // same two displacement points; both end in the one crossing-window
            // planner.
            DrawToolKind::Stretch => {
                if self.window_mode.is_ring() {
                    let ring = self.window_ring.clone();
                    let base = self.points[0];
                    let delta = self.points[1];
                    DrawIntent::StretchPolygon { ring, base, delta }
                } else {
                    DrawIntent::Stretch {
                        rect: [self.points[0], self.points[1]],
                        base: self.points[2],
                        delta: self.points[3],
                    }
                }
            }
            // DIMLINEAR/DIMALIGNED: the two origins and the dimension-line
            // location exactly as clicked, in order. The horizontal/vertical
            // decision (DIMLINEAR), the definition construction and every refusal
            // live in the command layer, so the capture never invents a direction
            // or a measurement.
            DrawToolKind::DimLinear => DrawIntent::DimLinear {
                first: a,
                second: b,
                location: self.points[2],
            },
            DrawToolKind::DimAligned => DrawIntent::DimAligned {
                first: a,
                second: b,
                location: self.points[2],
            },
            // DIMRADIUS/DIMDIAMETER: the ref resolved at capture time for the
            // arc/circle pick plus the free location point. The definition
            // construction (group 10 centre vs opposite chord point), the
            // measurement and every refusal live in the command layer, so the
            // capture never invents a radius or a direction.
            DrawToolKind::DimRadius => DrawIntent::DimRadius {
                target: self.picks[0].clone(),
                location: b,
            },
            DrawToolKind::DimDiameter => DrawIntent::DimDiameter {
                target: self.picks[0].clone(),
                location: b,
            },
            // DIMCENTER: the ref resolved at capture time; the command layer reads
            // the resolved `DIMCEN` and produces plain geometry (or nothing).
            DrawToolKind::DimCenter => DrawIntent::DimCenter {
                target: self.picks[0].clone(),
            },
            // DIMANGULAR: two interchangeable forms, chosen by the first capture.
            // The two-line form carries the two refs resolved at capture time plus
            // the free dimension-arc location; the three-point form carries the
            // vertex, the two side points and the same location. The intersection,
            // the angle selection and every refusal live in the command layer, so
            // the capture never invents an intersection or an angle.
            DrawToolKind::DimAngular => match self.angular_form() {
                AngularForm::TwoLine => DrawIntent::DimAngular(AngularPicks::TwoLine {
                    first: self.picks[0].clone(),
                    second: self.picks[1].clone(),
                    location: self.points[2],
                }),
                AngularForm::ThreePoint => DrawIntent::DimAngular(AngularPicks::ThreePoint {
                    vertex: self.points[0],
                    first: self.points[1],
                    second: self.points[2],
                    location: self.points[3],
                }),
                // The gates above admit only a complete form; refuse rather than
                // index a point/ref that was never captured.
                AngularForm::Undecided => {
                    return Err(CadError::InvalidInput(format!(
                        "draw kind '{}' has no complete capture yet",
                        self.kind.key()
                    )))
                }
            },
            // DIMORDINATE: the feature point and the leader endpoint exactly as
            // clicked; the axis is derived by the command layer.
            DrawToolKind::DimOrdinate => DrawIntent::DimOrdinate {
                feature: a,
                leader: b,
            },
            // DIMBASELINE/DIMCONTINUE: the base ref resolved at capture time plus
            // every **measured** point — the capture point `points[0]` belongs to
            // the base pick, so it is not a row. The command re-reads the base and
            // owns the row/segment construction and every refusal.
            DrawToolKind::DimBaseline => DrawIntent::DimBaseline {
                base: self.picks[0].clone(),
                points: self.points[1..].to_vec(),
            },
            DrawToolKind::DimContinue => DrawIntent::DimContinue {
                base: self.picks[0].clone(),
                points: self.points[1..].to_vec(),
            },
            // DIMROTATED: three free points; the angle is the session parameter.
            DrawToolKind::DimRotated => DrawIntent::DimRotated {
                first: a,
                second: b,
                location: self.points[2],
            },
            // BOUNDARY: the one captured internal point; discovery and loop
            // conversion belong to the command layer.
            DrawToolKind::Boundary => DrawIntent::Boundary { seed: a },
            _ => {
                return Err(CadError::Invariant(
                    "draw tool intent has no mapping for this kind".into(),
                ))
            }
        })
    }
}
