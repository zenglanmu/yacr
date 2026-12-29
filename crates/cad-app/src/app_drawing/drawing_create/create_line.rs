impl Application {

    /// Insert a continuous LINE chain into model space on the active layer.
    ///
    /// Payload is `Points([p0, p1, ...])` with at least two finite points. Every
    /// consecutive pair is one `SemanticGeometry::Line`; a closed chain already
    /// repeats its first point as the last entry. The whole batch is committed
    /// through [`Self::commit_new_entities`] (one transaction / one undo step,
    /// all-or-nothing). Each created segment then runs the same concept-domain
    /// face-split behaviour as [`Self::create_line`], one segment at a time.
    pub(crate) fn create_line_chain(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(
                "LINE chain needs a Points([start, end, ...]) payload".into(),
            ));
        };
        if points.len() < 2 {
            return Err(CadError::InvalidInput(
                "LINE chain needs at least two points".into(),
            ));
        }
        if points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite())
        {
            return Err(CadError::InvalidInput(
                "LINE chain points must all be finite".into(),
            ));
        }
        let geometries = points
            .windows(2)
            .map(|pair| SemanticGeometry::Line {
                start: pair[0],
                end: pair[1],
            })
            .collect::<Vec<_>>();
        let mut outcome =
            self.commit_new_entities(session, command, geometries, "create line chain")?;
        // Concept-domain SketchUp behaviour, one segment at a time: a segment
        // drawn across a mesh face splits it, and a segment that closes a
        // coplanar LINE loop creates the face row. This mirrors `create_line`
        // without inventing a second geometry path.
        let segments = outcome
            .objects
            .iter()
            .filter_map(|object| {
                let id = EntityId(object.0);
                let line = self
                    .workspace
                    .documents
                    .get(&command.document)
                    .and_then(|document| document.drawing.entity(id))
                    .and_then(|entity| match &entity.geometry {
                        SemanticGeometry::Line { start, end } => Some((*start, *end)),
                        _ => None,
                    });
                line.map(|segment| (id, segment.0, segment.1))
            })
            .collect::<Vec<_>>();
        for (line_id, start, end) in segments {
            let sticky = self.split_crossed_edges(command, line_id, start, end)?;
            let sticky_done = sticky.is_some();
            if let Some(sticky) = sticky {
                outcome.diagnostics.extend(sticky.diagnostics);
            }
            let split = self.split_mesh_face_by_line(command, start, end)?;
            let split_done = split.is_some();
            if let Some(split) = split {
                outcome.diagnostics.extend(split.diagnostics);
            }
            if !sticky_done && !split_done {
                if let Some(face) = self.create_face_for_line(session, command, line_id)? {
                    outcome.diagnostics.extend(face.diagnostics);
                }
            }
        }
        Ok(outcome)
    }

    /// Insert a CIRCLE with radius = |edge - center| into model space.
    ///
    /// A zero (or non-finite) radius is an explicit `InvalidInput` and leaves
    /// the database revision unchanged, never a degenerate circle.
    pub(crate) fn create_circle(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Points(points) = &command.payload else {
            return Err(CadError::InvalidInput(
                "CreateCircle needs a Points([center, edge]) payload".into(),
            ));
        };
        let plane = self.command_work_plane(command);
        let local = Self::ucs_local_points(&plane, points);
        let center = *local
            .first()
            .ok_or_else(|| CadError::InvalidInput("CreateCircle needs a center point".into()))?;
        let edge = *local
            .get(1)
            .ok_or_else(|| CadError::InvalidInput("CreateCircle needs an edge point".into()))?;
        let radius = distance(center, edge);
        if !radius.is_finite() || radius <= 0.0 {
            return Err(CadError::InvalidInput(
                "CreateCircle radius must be a positive finite distance".into(),
            ));
        }
        // SketchUp's circle has a side count. `0` keeps the analytic circle (the
        // renderer tessellates it); `3..=1024` stores a segmented closed polyline,
        // which is the representation SketchUp itself uses for a circle. The
        // channel is validated before it reaches here, so a positive value is
        // always a legal side count.
        let sides = session
            .tool_parameter(crate::ToolParameter::CircleSides)
            .number()
            .unwrap_or(0.0);
        if sides.is_finite() && sides >= 3.0 {
            let vertices = crate::draw_tool::polygon_vertices(center, edge, sides.round() as u32)?;
            let geometry = SemanticGeometry::Polyline {
                bulges: vec![0.0; vertices.len()],
                points: vertices,
                closed: true,
                width: 0.0,
            };
            let geometry = Self::ucs_world_geometry(&plane, geometry)?;
            return self.commit_new_entity(session, command, geometry, "create segmented circle");
        }
        let geometry = SemanticGeometry::Circle {
            center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        };
        // A tilted UCS maps the local +Z circle normal onto the plane normal.
        let geometry = Self::ucs_world_geometry(&plane, geometry)?;
        self.commit_new_entity(session, command, geometry, "create circle")
    }
}
