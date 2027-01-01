#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the tool-preview overlay for an in-progress measurement.
///
/// The preview is pure: it only reads the captured points and the live cursor.
/// It never commits anything to the database.
///
/// `snap_hints` gates the axis-aligned point crosses only. They are the current
/// cursor/snap markers, so a host that turned `view.overlays.snapHints` off
/// still gets the rubber-band chain, just without the crosses.
pub fn preview_overlay(
    measurement: Option<&MeasurementPreview>,
    document: DocumentId,
    snap_hints: bool,
    options: &PreviewOptions,
) -> VisualOverlay {
    let mut out = VisualOverlay::default();
    if let Some(preview) = measurement {
        out.merge(measurement_preview_overlay(
            preview, document, snap_hints, options,
        ));
    }
    out
}
/// Build the live draw/edit preview: a rubber-band chain for line/move/trim and
/// a circle for the circle tool.
///
/// Presentation only; the committed operation is the exact intent from the draw
/// tool's own state machine and never this overlay.
pub fn draw_preview_overlay(
    preview: &DrawPreview,
    document: DocumentId,
    snap_hints: bool,
    options: &PreviewOptions,
) -> VisualOverlay {
    let mut out = VisualOverlay::default();
    let mut order = options.draw_order;
    let geometry: Option<Vec<Point3>> = match preview.kind {
        DrawToolKind::Circle => circle_points(&preview.points, preview.cursor),
        // CIRCLE 2P: the two picks are diameter endpoints, so the live ring is
        // centred on their midpoint with half their distance as the radius (the
        // same construction the commit uses). CIRCLE D: the first pick is the
        // centre and the second (or the cursor) the diameter point, so the ring
        // radius is half that distance. Both fall back to the chain while the pair
        // is degenerate, never a fabricated circle.
        DrawToolKind::Circle2P => {
            circle_two_point_points(&preview.points, preview.cursor).or_else(|| {
                let chain = preview_chain(&preview.points, preview.cursor);
                (chain.len() >= 2).then_some(chain)
            })
        }
        // CIRCLE 3P: the circumcircle of the captured points plus the live cursor,
        // built by the **same** `arc_parameters` helper the commit uses (so the
        // preview ring and the stored circle cannot disagree). Falls back to the
        // chain while the triple is incomplete, collinear or coincident.
        DrawToolKind::Circle3P => {
            circle_three_point_points(&preview.points, preview.cursor).or_else(|| {
                let chain = preview_chain(&preview.points, preview.cursor);
                (chain.len() >= 2).then_some(chain)
            })
        }
        DrawToolKind::CircleDiameter => {
            circle_diameter_points(&preview.points, preview.cursor).or_else(|| {
                let chain = preview_chain(&preview.points, preview.cursor);
                (chain.len() >= 2).then_some(chain)
            })
        }
        DrawToolKind::Arc => arc_points(&preview.points, preview.cursor).or_else(|| {
            let chain = preview_chain(&preview.points, preview.cursor);
            (chain.len() >= 2).then_some(chain)
        }),
        // ARC2POINT: the first two picks are the chord and the live cursor is the
        // bulge point; the preview synthesises the same on-arc midpoint the
        // commit uses, then draws the shared arc tessellation.
        DrawToolKind::Arc2Point => {
            arc_two_point_points(&preview.points, preview.cursor).or_else(|| {
                let chain = preview_chain(&preview.points, preview.cursor);
                (chain.len() >= 2).then_some(chain)
            })
        }
        // RECTANG: the live rectangle outline between the captured first corner
        // and the cursor (the second corner). Uses the same `DrawPreview` points +
        // cursor plumbing as the chain and circle previews, so no new overlay
        // channel is introduced; it falls back to the rubber-band chain while the
        // span is degenerate.
        DrawToolKind::Rectang => rectangle_points(&preview.points, preview.cursor).or_else(|| {
            let chain = preview_chain(&preview.points, preview.cursor);
            (chain.len() >= 2).then_some(chain)
        }),
        // ELLIPSE: a bounded chord tessellation of the exact ellipse the commit
        // stores, between the captured axis-endpoint picks and the live cursor.
        // The preview is an **approximation** (the stored entity is exact); it
        // falls back to the rubber-band chain while the capture cannot define an
        // ellipse (fewer than two picks, coincident endpoints, or the third pick
        // on the first axis), never a fabricated full ellipse.
        DrawToolKind::Ellipse => ellipse_points(&preview.points, preview.cursor).or_else(|| {
            let chain = preview_chain(&preview.points, preview.cursor);
            (chain.len() >= 2).then_some(chain)
        }),
        // POLYGON: the closed `n`-vertex outline (n = the current session side
        // count carried on the preview) between the captured centre and the live
        // cursor as the radius point. It falls back to the rubber-band chain
        // while the radius is degenerate or the side count is unknown, so a
        // nonsense ring is never fabricated.
        DrawToolKind::Polygon => {
            polygon_points(&preview.points, preview.cursor, preview.polygon_sides).or_else(|| {
                let chain = preview_chain(&preview.points, preview.cursor);
                (chain.len() >= 2).then_some(chain)
            })
        }
        DrawToolKind::Wipeout => {
            wipeout_points(&preview.points, preview.cursor).or_else(|| {
                let chain = preview_chain(&preview.points, preview.cursor);
                (chain.len() >= 2).then_some(chain)
            })
        }
        // POLYGON CIRCUMSCRIBED: the closed `n`-vertex outline of the **tangent**
        // variant — the same `circumscribed_polygon_vertices` the commit uses,
        // with the preview's session side count and the live cursor as the
        // tangent-circle point. Falls back to the chain while the picks are
        // incomplete or the construction refuses.
        DrawToolKind::PolygonCircumscribed => {
            circumscribed_polygon_points(
                &preview.points,
                preview.cursor,
                preview.polygon_sides,
            )
            .or_else(|| {
                let chain = preview_chain(&preview.points, preview.cursor);
                (chain.len() >= 2).then_some(chain)
            })
        }
        // SPLINE: a bounded chord approximation of the exact interpolated curve
        // the commit stores, through the captured fit points plus the live cursor.
        // It falls back to the rubber-band chain while fewer than four fit points
        // are known or the interpolation refuses (a degenerate chord, a
        // near-coincident cursor, a non-coplanar set), never a fabricated curve.
        DrawToolKind::Spline => spline_points(&preview.points, preview.cursor).or_else(|| {
            let chain = preview_chain(&preview.points, preview.cursor);
            (chain.len() >= 2).then_some(chain)
        }),
        // POINT: a single placement; the live preview is the existing
        // cursor/chain (no new overlay channel). TEXT captures its single
        // insertion point the same way (the typed text is a prompt, not a
        // geometry preview), so it also uses the cursor/chain.
        DrawToolKind::Point
        | DrawToolKind::Text
        // MTEXT captures the two opposite corners of its wrap rectangle; its live
        // preview is the existing cursor/chain rubber band (the typed text is a
        // prompt, and the width/layout is derived at commit, so no fabricated
        // wrapped text box is drawn here).
        | DrawToolKind::MText
        // MLEADER captures the arrow position and the landing point; its live
        // preview is the existing cursor/chain (the typed text is a prompt, not a
        // geometry preview, and the dogleg is derived at commit from the style
        // table, so no style-dependent outline is fabricated here).
        | DrawToolKind::MLeader
        // TEXTEDIT's step is an entity pick; its only live affordance is the
        // host's capture tint plus the cursor/chain, never a fabricated geometry.
        | DrawToolKind::TextEdit
        | DrawToolKind::Line
        // CIRCLE TTR picks two entities; its live affordance is the capture
        // highlight, so the overlay is the same cursor/chain rubber band.
        | DrawToolKind::CircleTtr
        // XLINE/RAY capture two free points (base, through); the live preview is
        // the existing rubber-band chain through them and the cursor. The finite
        // clipped segment is produced at commit, never fabricated here.
        | DrawToolKind::XLine
        | DrawToolKind::Ray
        | DrawToolKind::Polyline
        // FREEHAND: sampled stroke + cursor; CAMERA/WALK/LOOK AROUND: point chains.
        | DrawToolKind::Freehand
        | DrawToolKind::PositionCamera
        | DrawToolKind::Walk
        | DrawToolKind::LookAround
        | DrawToolKind::Move
        | DrawToolKind::Trim
        // BREAK's first click is an entity pick and its second is a free point;
        // the live preview is the existing cursor/chain rubber band (no new
        // overlay channel).
        | DrawToolKind::Break
        // BREAKATPOINT: the entity pick then a free break point — same rubber band.
        | DrawToolKind::BreakAtPoint
        | DrawToolKind::Copy
        | DrawToolKind::Extend
        | DrawToolKind::Rotate
        | DrawToolKind::Scale
        | DrawToolKind::Mirror
        | DrawToolKind::Offset
        // CHAMFER/FILLET are entity picks with two raw pick points; the live
        // preview is the existing cursor/chain (no new overlay channel).
        | DrawToolKind::Chamfer
        | DrawToolKind::Fillet
        // ARRAYPOLAR captures one point (the centre); the live cursor is the
        // existing chain. ARRAYRECT/HATCH/DIVIDE/LENGTHEN capture no points at
        // all: the selection plus the session parameters define the result, so
        // no cursor geometry is fabricated for them.
        | DrawToolKind::ArrayRect
        | DrawToolKind::ArrayPolar
        | DrawToolKind::Hatch
        | DrawToolKind::Divide
        | DrawToolKind::Lengthen
        // SCALETEXT is the same zero-point pre-selection shape: the selected text
        // entities and the factor define the result, so no cursor geometry is
        // fabricated.
        | DrawToolKind::ScaleText
        // HATCHPOINT captures one internal point; its live preview is the existing
        // cursor/chain. The boundary is discovered from the database at commit, so
        // no candidate ring is fabricated here.
        | DrawToolKind::HatchPoint
        // HATCH pick points captures the same internal point(s); the boundary is
        // discovered at commit, so the live preview stays the cursor/chain and no
        // candidate ring is fabricated here.
        | DrawToolKind::HatchPick
        // BOUNDARY has the same one-internal-point shape: the live preview is the
        // existing cursor/chain; the discovered loops are built at commit, so no
        // candidate polyline is fabricated here.
        | DrawToolKind::Boundary
        // SLICE captures three plane points; the live preview is the cursor/chain.
        | DrawToolKind::Slice
        | DrawToolKind::ChamferEdge
        | DrawToolKind::FilletEdge
        | DrawToolKind::PressPull
        | DrawToolKind::Extrude
        | DrawToolKind::Revolve
        // FOLLOWME is the same zero-point pre-selection shape.
        | DrawToolKind::FollowMe
        // WELDSYMBOL is the same zero-point pre-selection shape.
        | DrawToolKind::WeldSymbol
        // DATUMPLANE/DATUMAXIS are the same zero-point shape (no cursor geometry).
        | DrawToolKind::DatumPlane
        | DrawToolKind::DatumAxis
        | DrawToolKind::DraftCheck
        | DrawToolKind::Thicken
        | DrawToolKind::Sweep
        | DrawToolKind::Loft
        // RECTANGROTATED/PIE preview as the same rubber-band chain.
        | DrawToolKind::RectangRotated | DrawToolKind::Pie
        // ALIGN captures four free points (two source/destination pairs); STRETCH
        // captures four free points (two window corners plus a base and a
        // displacement point). Both use the existing cursor/chain preview (no new
        // overlay channel).
        | DrawToolKind::Align
        // 3DALIGN's six free points use the same cursor/chain preview: the
        // 3D frame construction and every refusal belong to the command layer.
        | DrawToolKind::Align3D
        | DrawToolKind::Stretch
        // DIMLINEAR/DIMALIGNED capture three free points (two origins plus the
        // dimension-line location); the live preview is the existing cursor/chain
        // (no new overlay channel — the visible dimension affordance is the
        // command's, not a preview overlay).
        | DrawToolKind::DimLinear
        | DrawToolKind::DimAligned
        // DIMROTATED captures the same three free points; the angle is a session
        // parameter, so the live preview is the existing cursor/chain.
        | DrawToolKind::DimRotated
        // DIMRADIUS/DIMDIAMETER capture an entity pick plus a location point;
        // DIMCENTER captures one entity pick. Their live preview is the existing
        // cursor/chain (no new overlay channel; the picked entity is shown by the
        // host's capture tint, and the dimension affordance is the command's).
        | DrawToolKind::DimRadius
        | DrawToolKind::DimDiameter
        | DrawToolKind::DimCenter
        // DIMANGULAR captures two line picks plus the arc location; DIMORDINATE
        // captures the feature point and the leader endpoint. Both use the
        // existing cursor/chain preview (no new overlay channel; the picked lines
        // are shown by the host's capture tint).
        | DrawToolKind::DimAngular
        | DrawToolKind::DimOrdinate
        // DIMBASELINE/DIMCONTINUE pick a base dimension and then capture an
        // open-ended run of free points; the live preview is the existing
        // cursor/chain (the stacking normal and the chain geometry belong to the
        // command, not to a preview overlay).
        | DrawToolKind::DimBaseline
        | DrawToolKind::DimContinue
        // COPYBASE/CUTBASE capture one base point over a selection, and PASTECLIP
        // captures one insertion point over the clipboard. All three use the
        // existing cursor/chain preview (the translation and the fresh ids are the
        // command's, never a fabricated rubber-band geometry).
        | DrawToolKind::CopyBase
        | DrawToolKind::CutBase
        | DrawToolKind::PasteClip
        // PASTEBLOCK captures one insertion point over the clipboard; it uses the
        // same cursor/chain preview (the block definition is built at commit).
        | DrawToolKind::PasteBlock
        // INSERT captures its one insertion point; the block name is the terminal
        // typed text, so its live preview is the existing cursor/chain. BLOCK is
        // the same one-point shape: the selection becomes the members at commit,
        // so no fabricated block preview is drawn here.
        | DrawToolKind::InsertBlock
        | DrawToolKind::BlockDefine => {
            let chain = preview_chain(&preview.points, preview.cursor);
            (chain.len() >= 2).then_some(chain)
        }
    };
    if let Some(points) = geometry {
        if let Some(batch) =
            chain_batch(&points, DRAW_PREVIEW_COLOR, document, order, "draw.preview")
        {
            out.batches.push(batch);
            order += 1;
        }
    }
    if snap_hints {
        if let Some(batch) = marker_batch(
            &preview.points,
            options.marker_size,
            DRAW_PREVIEW_COLOR,
            document,
            order,
            "draw.preview",
        ) {
            out.batches.push(batch);
        }
    }
    out
}
/// The arc for an arc-tool preview: once two points are captured the live cursor
/// supplies the third (on-arc) point; a third captured point replaces it.
///
/// Returns `None` (so the caller falls back to the rubber-band chain) while fewer
/// than three points are known or when the three are collinear.
/// The `ARC2POINT` preview: start, end and the bulge cursor.
///
/// The first two picks are the chord; the cursor's perpendicular distance from
/// the chord is the sagitta, so the on-arc midpoint is the chord midpoint offset
/// by that distance along the work-plane left normal. The shared [`arc_points`]
/// tessellation then draws it. `None` while the pair/cursor is missing, the chord
/// is degenerate or the bulge is on the chord, so the caller falls back to the
/// rubber-band chain.
pub(crate) fn arc_two_point_points(
    points: &[Point3],
    cursor: Option<Point3>,
) -> Option<Vec<Point3>> {
    let start = *points.first()?;
    let end = *points.get(1)?;
    let bulge = cursor?;
    let chord_x = end.x - start.x;
    let chord_y = end.y - start.y;
    let chord = chord_x.hypot(chord_y);
    if !chord.is_finite() || chord <= 1e-9 {
        return None;
    }
    let unit_x = chord_x / chord;
    let unit_y = chord_y / chord;
    let perp_x = -unit_y;
    let perp_y = unit_x;
    let mid_x = (start.x + end.x) / 2.0;
    let mid_y = (start.y + end.y) / 2.0;
    let sagitta = (bulge.x - mid_x) * perp_x + (bulge.y - mid_y) * perp_y;
    if !sagitta.is_finite() || sagitta.abs() <= 1e-9 {
        return None;
    }
    let through = Point3 {
        x: mid_x + perp_x * sagitta,
        y: mid_y + perp_y * sagitta,
        z: (start.z + end.z) / 2.0,
    };
    arc_points(&[start, through, end], None)
}

pub(crate) fn arc_points(points: &[Point3], cursor: Option<Point3>) -> Option<Vec<Point3>> {
    let (start, through, end) = match points {
        [a, b, c, ..] => (*a, *b, *c),
        [a, b] => (*a, *b, cursor?),
        _ => return None,
    };
    let parameters = crate::draw_tool::arc_parameters(start, through, end).ok()?;
    let sweep = parameters.sweep.abs();
    let segments = ((64.0 * sweep / std::f64::consts::TAU).ceil() as usize).clamp(8, 128);
    let mut out = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let angle = parameters.start + parameters.sweep * (i as f64) / (segments as f64);
        let (sin, cos) = angle.sin_cos();
        out.push(Point3 {
            x: parameters.center.x + parameters.radius * cos,
            y: parameters.center.y + parameters.radius * sin,
            z: parameters.center.z,
        });
    }
    Some(out)
}
/// The circle for a circle-tool preview: centre + edge point (the live cursor
/// fills the edge while only the centre is captured).
pub(crate) fn circle_points(points: &[Point3], cursor: Option<Point3>) -> Option<Vec<Point3>> {
    let center = *points.first()?;
    let edge = points.get(1).copied().or(cursor)?;
    let radius = (edge.x - center.x).hypot(edge.y - center.y);
    circle_ring_points(center, radius)
}
/// The `CIRCLE 2P` preview ring: the two picks are the opposite ends of a
/// diameter, so the centre is their midpoint and the radius is half the span.
///
/// Uses the same midpoint/half-distance rule as `create_circle_2p`; `None` while
/// fewer than two points are known or the pair is coincident/non-finite, so the
/// caller can fall back to the rubber-band chain.
pub(crate) fn circle_two_point_points(
    points: &[Point3],
    cursor: Option<Point3>,
) -> Option<Vec<Point3>> {
    let first = *points.first()?;
    let second = points.get(1).copied().or(cursor)?;
    let center = Point3 {
        x: (first.x + second.x) / 2.0,
        y: (first.y + second.y) / 2.0,
        z: (first.z + second.z) / 2.0,
    };
    let radius = (second.x - first.x)
        .hypot(second.y - first.y)
        .hypot(second.z - first.z)
        / 2.0;
    circle_ring_points(center, radius)
}
/// The `CIRCLE D` preview ring: the first pick is the centre and the second (or
/// the live cursor) the diameter point, so the radius is **half** that distance
/// (AutoCAD's Diameter option, exactly what `create_circle_diameter` stores).
pub(crate) fn circle_diameter_points(
    points: &[Point3],
    cursor: Option<Point3>,
) -> Option<Vec<Point3>> {
    let center = *points.first()?;
    let diameter = points.get(1).copied().or(cursor)?;
    let radius = (diameter.x - center.x)
        .hypot(diameter.y - center.y)
        .hypot(diameter.z - center.z)
        / 2.0;
    circle_ring_points(center, radius)
}
/// The `CIRCLE 3P` preview ring: the circumcircle through the captured points
/// plus the live cursor, computed by the **same** pure helper the ARC command
/// uses ([`crate::draw_tool::arc_parameters`]).
///
/// `None` while fewer than two points are known or the helper refuses (a
/// non-coplanar, coincident or collinear triple), so the preview never fabricates
/// a circumcircle.
pub(crate) fn circle_three_point_points(
    points: &[Point3],
    cursor: Option<Point3>,
) -> Option<Vec<Point3>> {
    let (first, second, third) = match points {
        [a, b, c, ..] => (*a, *b, *c),
        [a, b] => (*a, *b, cursor?),
        _ => return None,
    };
    let parameters = crate::draw_tool::arc_parameters(first, second, third).ok()?;
    circle_ring_points(parameters.center, parameters.radius)
}
/// A closed 64-segment ring used by every CIRCLE preview variant.
pub(crate) fn circle_ring_points(center: Point3, radius: f64) -> Option<Vec<Point3>> {
    if !radius.is_finite() || radius < 1e-12 {
        return None;
    }
    let segments = 64usize;
    let mut out = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = std::f64::consts::TAU * (i as f64) / (segments as f64);
        let (sin, cos) = t.sin_cos();
        out.push(Point3 {
            x: center.x + radius * cos,
            y: center.y + radius * sin,
            z: center.z,
        });
    }
    Some(out)
}
