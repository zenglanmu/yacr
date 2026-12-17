#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Insert an ARC into model space.
    ///
    /// The click-capture payload `Points([start, through, end])` (the UI path)
    /// builds the circumcircle through three points; the circumcircle is a
    /// work-plane `+Z` construction and collinear, coincident or non-finite points
    /// are an explicit refusal that creates nothing. More than three picks is
    /// refused (`arc.payload_length`): the construction is exactly three, and a
    /// longer list used to be silently truncated into a different arc.
    ///
    /// The programmatic payload `Geometry(SemanticGeometry::Arc { center, normal,
    /// radius, start, sweep })` authors **any** arc of the modeled domain, because
    /// every AutoCAD construction collapses into that one stored tuple: three-point
    /// (`start`/`sweep` from the circumcircle), **Start-Center-End** (radius = the
    /// start↔centre distance, sweep from the two parameter angles),
    /// **Start-Center-Angle** (the sweep *is* the angle) and
    /// **Start-End-Angle/Direction** (a negative `sweep` is the clockwise
    /// direction) are all expressible as `center`/`radius`/`start`/`sweep`, and a
    /// tilted `normal` is stored verbatim. The database's validated write path owns
    /// the degenerate-frame refusals (non-finite or zero normal, non-positive
    /// radius, zero sweep), so the command adds no second rule for them.
    ///
    /// Deliberate gap: **`Continue` from the last arc** needs a stored "last arc"
    /// in the session, and this build has no such state (`SessionState` carries no
    /// previous-arc frame), so it cannot be requested and is not fabricated from the
    /// selection. The construction *methods* above exist as geometry, not as
    /// interactive keyword prompts: the capture state machine in `draw_tool` is
    /// fixed at three picks, and no payload field selects a different prompt order.
    pub(crate) fn create_arc(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let mut ucs_plane: Option<WorkPlane> = None;
        let geometry = match &command.payload {
            CommandPayload::Points(points) => {
                if points.len() > 3 {
                    return Err(CadError::InvalidInput(format!(
                        "arc.payload_length: the three-point construction takes exactly three \
                         picks (start, on-arc, end), got {}",
                        points.len()
                    )));
                }
                let plane = self.command_work_plane(command);
                let local = Self::ucs_local_points(&plane, points);
                let start = *local.first().ok_or_else(|| {
                    CadError::InvalidInput("CreateArc needs a start point".into())
                })?;
                let through = *local.get(1).ok_or_else(|| {
                    CadError::InvalidInput("CreateArc needs an on-arc point".into())
                })?;
                let end = *local
                    .get(2)
                    .ok_or_else(|| CadError::InvalidInput("CreateArc needs an end point".into()))?;
                let parameters = crate::draw_tool::arc_parameters(start, through, end)?;
                ucs_plane = Some(plane);
                SemanticGeometry::Arc {
                    center: parameters.center,
                    normal: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    radius: parameters.radius,
                    start: parameters.start,
                    sweep: parameters.sweep,
                }
            }
            CommandPayload::Geometry(geometry) => match geometry.as_ref() {
                SemanticGeometry::Arc {
                    center,
                    normal,
                    radius,
                    start,
                    sweep,
                } => SemanticGeometry::Arc {
                    center: *center,
                    normal: *normal,
                    radius: *radius,
                    start: *start,
                    sweep: *sweep,
                },
                other => {
                    return Err(CadError::InvalidInput(format!(
                        "CreateArc needs an Arc geometry, got {}",
                        geometry_kind(other)
                    )));
                }
            },
            _ => {
                return Err(CadError::InvalidInput(
                    "CreateArc needs a Points([start, through, end]) or Geometry payload".into(),
                ));
            }
        };
        let geometry = match ucs_plane {
            Some(plane) => Self::ucs_world_geometry(&plane, geometry)?,
            None => geometry,
        };
        self.commit_new_entity(session, command, geometry, "create arc")
    }

    /// `ARC2POINT`: SketchUp's 2 Point Arc.
    ///
    /// Payload is `Points([start, end, bulge])`. The first two picks are the
    /// chord; the third sets the bulge as its **perpendicular distance** from the
    /// chord (the work-plane left normal, `+Z × chord`). The on-arc midpoint is
    /// `chord_midpoint + left_normal * sagitta`, then the same circumcircle
    /// construction [`Self::create_arc`] uses builds the stored `Arc`. A
    /// non-finite triple, a zero chord, a zero sagitta (the third pick on the
    /// chord) or a degenerate circumcircle is refused by name before any write.
    pub(crate) fn create_arc_2point(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(
                "ARC2POINT needs a Points([start, end, bulge]) payload".into(),
            ));
        };
        if points.len() != 3 {
            return Err(CadError::InvalidInput(format!(
                "arc2point.degenerate: ARC2POINT takes exactly three picks (start, end, bulge), \
                 got {}",
                points.len()
            )));
        }
        let plane = self.command_work_plane(command);
        let local = Self::ucs_local_points(&plane, points);
        let start = local[0];
        let end = local[1];
        let bulge = local[2];
        if !is_finite_point(start) || !is_finite_point(end) || !is_finite_point(bulge) {
            return Err(CadError::InvalidInput(
                "arc2point.degenerate: the three picks must be finite".into(),
            ));
        }
        let chord_x = end.x - start.x;
        let chord_y = end.y - start.y;
        let chord_z = end.z - start.z;
        let chord = (chord_x * chord_x + chord_y * chord_y + chord_z * chord_z).sqrt();
        if !chord.is_finite() || chord <= 1e-9 {
            return Err(CadError::InvalidInput(
                "arc2point.degenerate: the two endpoints must be distinct".into(),
            ));
        }
        // Work-plane left normal: +Z × chord direction, so a bulge above the
        // chord bows the arc that way.
        let unit_x = chord_x / chord;
        let unit_y = chord_y / chord;
        let perp_x = -unit_y;
        let perp_y = unit_x;
        let mid = Point3 {
            x: (start.x + end.x) / 2.0,
            y: (start.y + end.y) / 2.0,
            z: (start.z + end.z) / 2.0,
        };
        let sagitta = (bulge.x - mid.x) * perp_x + (bulge.y - mid.y) * perp_y;
        if !sagitta.is_finite() || sagitta.abs() <= 1e-9 {
            return Err(CadError::InvalidInput(
                "arc2point.degenerate: the third pick lies on the chord, so the arc has no bulge"
                    .into(),
            ));
        }
        let through = Point3 {
            x: mid.x + perp_x * sagitta,
            y: mid.y + perp_y * sagitta,
            z: mid.z,
        };
        // The same circumcircle source ARC uses, so the two tools cannot disagree
        // about the arc through the same start, midpoint and end.
        let parameters = crate::draw_tool::arc_parameters(start, through, end)
            .map_err(|error| CadError::InvalidInput(format!("arc2point.degenerate: {error}")))?;
        let geometry = SemanticGeometry::Arc {
            center: parameters.center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: parameters.radius,
            start: parameters.start,
            sweep: parameters.sweep,
        };
        let geometry = Self::ucs_world_geometry(&plane, geometry)?;
        self.commit_new_entity(session, command, geometry, "create 2 point arc")
    }

    /// Insert an LWPOLYLINE through the payload points into model space.
    ///
    /// The click-capture payload `Points(points)` authors an **open, straight-segment**
    /// polyline (one zero bulge per vertex, `closed == false`): fewer than two
    /// points, any non-finite point, or fewer than two **distinct** vertices (for
    /// example all points identical) is an explicit refusal that creates nothing.
    ///
    /// The programmatic payload `Geometry(SemanticGeometry::Polyline { points,
    /// bulges, closed })` authors the **full modeled polyline**: arc segments with
    /// the stored bulges and a closed ring, through
    /// [`authored_polyline_geometry`] — the single validation point, which documents
    /// every normalisation and every `pline.<reason>` refusal. So PLINE now covers
    /// AutoCAD's straight segments, its `Arc` segment mode (stored as bulge, exactly
    /// as the domain and the DXF round trip model it) and its `Close` option.
    ///
    /// `Width` is the **uniform** polyline width (`0` = hairline). The click
    /// capture reads it from the `polylineWidth` tool parameter (default `0`);
    /// the programmatic payload carries it as `SemanticGeometry::Polyline::width`.
    /// Per-vertex start/end taper is not modeled and is never invented from a
    /// single number. **`Undo` of the last vertex** remains a step of the
    /// interactive capture state machine (`draw_tool`), not a command payload,
    /// so it neither exists nor can be requested here.
    pub(crate) fn create_polyline(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let geometry = match &command.payload {
            CommandPayload::Points(points) => {
                polyline_geometry(points.clone(), polyline_width_from_session(session)?)?
            }
            CommandPayload::Geometry(geometry) => match geometry.as_ref() {
                SemanticGeometry::Polyline {
                    points,
                    bulges,
                    closed,
                    width,
                } => authored_polyline_geometry(points.clone(), bulges.clone(), *closed, *width)?,
                other => {
                    return Err(CadError::InvalidInput(format!(
                        "CreatePolyline needs a Polyline geometry, got {}",
                        geometry_kind(other)
                    )));
                }
            },
            _ => {
                return Err(CadError::InvalidInput(
                    "CreatePolyline needs a Points or Geometry(Polyline) payload".into(),
                ));
            }
        };
        self.commit_new_entity(session, command, geometry, "create polyline")
    }

    /// Insert an axis-aligned rectangle as a **closed** four-vertex LWPOLYLINE.
    ///
    /// Payload choice: `Points([corner1, corner2])` — the two opposite corners the
    /// user clicked, in click order. This is the same shape LINE/PLINE use, and it
    /// is the *input* the capture produced, not an output geometry: RECTANG means
    /// "two corners", so a `Geometry(SemanticGeometry::Polyline)` arm would have to
    /// accept exactly one canonical closed four-vertex straight polyline and
    /// re-derive the two corners from it, adding a second source of truth for a
    /// caller who already holds the finished polyline and does not need a rectangle
    /// command at all. Like `CreateCircle` (also `Points`-only) the payload is the
    /// construction input, so only the `Points` arm is accepted; anything else is an
    /// explicit refusal that changes nothing.
    ///
    /// The geometry is built by [`rectangle_geometry`], the single
    /// construction/validation point, and committed through the shared
    /// [`Self::commit_new_entity`] funnel so the rectangle is one entity, one
    /// transaction and one undo step, with the active-layer check (a missing layer
    /// is refused there) intact. More than two corners is refused
    /// (`rectangle.payload_length`) instead of being silently truncated.
    ///
    /// Deliberate gaps, refused by absence rather than by a fabricated shape:
    /// **`Fillet`** and **`Chamfer`** would need per-corner radii/distances,
    /// **`Rotation`** an angle, and **`Area`/`Dimensions`** a size, and the payload
    /// is the two clicked corners — there is no payload field, session parameter or
    /// typed channel that carries any of them (the session tool-parameter store has
    /// no RECTANG entry), so none can be requested. They are also not silently
    /// approximated: a rotated or filleted rectangle must be authored as a closed
    /// polyline with the matching vertices/bulges (PLINE), where the model can
    /// represent it. `Width` is not part of the RECTANG capture: author a closed
    /// PLINE with the `polylineWidth` parameter to get a wide rectangle outline.
    pub(crate) fn create_rectangle(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(
                "CreateRectangle needs a Points([corner1, corner2]) payload".into(),
            ));
        };
        let corner1 = *points.first().ok_or_else(|| {
            CadError::InvalidInput("CreateRectangle needs a first corner point".into())
        })?;
        let corner2 = *points.get(1).ok_or_else(|| {
            CadError::InvalidInput("CreateRectangle needs a second corner point".into())
        })?;
        if points.len() > 2 {
            return Err(CadError::InvalidInput(format!(
                "rectangle.payload_length: RECTANG takes exactly two opposite corners, got {}",
                points.len()
            )));
        }
        let plane = self.command_work_plane(command);
        let local = Self::ucs_local_points(&plane, &[corner1, corner2]);
        let geometry = rectangle_geometry(local[0], local[1])?;
        let geometry = Self::ucs_world_geometry(&plane, geometry)?;
        self.commit_new_entity(session, command, geometry, "create rectangle")
    }

    /// Insert a closed regular POLYGON inscribed in the circle through the two
    /// picks, as one entity.
    ///
    /// Payload choice: `Points([center, radius_point])` — the centre and a point
    /// on the circumscribed circle, exactly as clicked (the construction input,
    /// like `CreateCircle`/`CreateRectangle`). The **side count** is the session
    /// sysvar ([`SessionState::polygon_sides`], ADR 0015 decision C), read here
    /// rather than carried on the payload, so the session is the single authority
    /// for the count and the payload stays the raw click pair.
    ///
    /// The geometry is built by [`crate::draw_tool::polygon_vertices`] — the
    /// single construction/validation point shared with the preview — which
    /// places the first vertex on the centre→radius ray and steps the rest by
    /// `2π/n` about `+Z`, and refuses a non-finite, zero-radius, non-coplanar or
    /// out-of-range input. The polygon is committed through the shared
    /// [`Self::commit_new_entity`] funnel, so it is one entity, one transaction
    /// and one undo step, with the active-layer check intact. More than two picks is
    /// refused (`polygon.payload_length`) instead of being silently truncated.
    ///
    /// Deliberate gaps, refused by absence rather than by a fabricated ring:
    /// AutoCAD's **`Edge`** method takes the two endpoints of one edge, which is
    /// indistinguishable from the inscribed construction's centre + radius point on
    /// a two-pick payload — selecting it needs a mode field that neither the payload
    /// nor the session carries, so the ring it would produce cannot be requested
    /// (and must not be guessed). A **numeric radius** rotating the ring by the snap
    /// rotation angle has no channel either: a typed radius is not a point, and the
    /// session tool-parameter store's only POLYGON entry is the side count. The
    /// circumscribed sibling is its own selector
    /// ([`Self::create_polygon_circumscribed`]).
    pub(crate) fn create_polygon(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(
                "CreatePolygon needs a Points([center, radius_point]) payload".into(),
            ));
        };
        let center = *points
            .first()
            .ok_or_else(|| CadError::InvalidInput("CreatePolygon needs a center point".into()))?;
        let radius_point = *points
            .get(1)
            .ok_or_else(|| CadError::InvalidInput("CreatePolygon needs a radius point".into()))?;
        if points.len() > 2 {
            return Err(CadError::InvalidInput(format!(
                "polygon.payload_length: the inscribed construction takes exactly two picks \
                 (centre and radius point), got {}",
                points.len()
            )));
        }
        let plane = self.command_work_plane(command);
        let local = Self::ucs_local_points(&plane, &[center, radius_point]);
        let vertices =
            crate::draw_tool::polygon_vertices(local[0], local[1], session.polygon_sides())?;
        let geometry = SemanticGeometry::Polyline {
            bulges: vec![0.0; vertices.len()],
            points: vertices,
            closed: true,
            width: 0.0,
        };
        let geometry = Self::ucs_world_geometry(&plane, geometry)?;
        self.commit_new_entity(session, command, geometry, "create polygon")
    }

    /// Place one or more POINTs into model space on the session's active layer.
    ///
    /// Payload choice: `Points(positions)` — the construction input, exactly as
    /// clicked (like `CreateCircle`/`CreateRectangle`/`CreatePolygon`). A
    /// **single** pick is the ordinary POINT; a list of several picks is AutoCAD's
    /// **`Multiple`** placement and stores one `AcDbPoint` per position in the
    /// **same** transaction and the **same** undo step, so the whole run is
    /// all-or-nothing (one non-finite position refuses the batch and writes
    /// nothing). The interactive capture is still one pick per command
    /// (`DrawToolKind::Point`'s fixed arity lives in `draw_tool`, outside this
    /// handler); the repeated-placement contract is the payload's.
    ///
    /// Stable refusals that change nothing: `point.payload_length` for an empty
    /// list, `point.invalid_point` for a non-finite position, and the shared
    /// funnel's active-layer check. A `Geometry` payload is refused: POINT's payload
    /// is the raw click(s), never a second source of truth.
    ///
    /// A point has **no** coplanarity constraint — it is trivially coplanar on the
    /// `+Z` plane through itself — so the ADR's "non-coplanar `+Z`" refusal is
    /// vacuous here rather than a fabricated constraint.
    pub(crate) fn create_point(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(
                "CreatePoint needs a Points([position, ...]) payload".into(),
            ));
        };
        if points.is_empty() {
            return Err(CadError::InvalidInput(
                "point.payload_length: CreatePoint needs at least one position".into(),
            ));
        }
        if !points.iter().all(|position| is_finite_point(*position)) {
            return Err(CadError::InvalidInput(
                "point.invalid_point: every CreatePoint position must be finite".into(),
            ));
        }
        let geometries = points
            .iter()
            .map(|position| SemanticGeometry::Point(*position))
            .collect();
        self.commit_new_entities(session, command, geometries, "create point")
    }
}
