//! Typed Measurements dimensions for LINE and RECTANG.
//!
//! The pure capture never sees session parameters; this module owns the small
//! composition step that turns a validated `ToolParameter` into the endpoint or
//! second corner the confirm will commit. Split out of `session_state.rs` to keep
//! that module inside the code-size gate.
use super::*;

impl SessionState {
    /// The endpoint a typed LINE length/direction selects, or `None` when the
    /// capture keeps the cursor-defined one.
    ///
    /// `LineLength` is the unset sentinel at `0`; `LineAngle` is only consulted
    /// with a positive length, and `0` there means "keep the cursor direction"
    /// (a 0° direction cannot be forced through this channel yet).
    pub(super) fn typed_line_end(&self, start: Point3, cursor: Option<Point3>) -> Option<Point3> {
        let length = self.tool_parameter(ToolParameter::LineLength).number()?;
        if !length.is_finite() || length <= 0.0 {
            return None;
        }
        let angle = self
            .tool_parameter(ToolParameter::LineAngle)
            .number()
            .unwrap_or(0.0);
        let (dx, dy) = if angle.is_finite() && angle != 0.0 {
            let radians = angle.to_radians();
            (radians.cos(), radians.sin())
        } else {
            let end = cursor?;
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let distance = dx.hypot(dy);
            if !distance.is_finite() || distance <= f64::EPSILON {
                return None;
            }
            (dx / distance, dy / distance)
        };
        Some(Point3 {
            x: start.x + dx * length,
            y: start.y + dy * length,
            z: start.z,
        })
    }

    /// The second RECTANG corner a typed width/height selects, or `None` when
    /// neither extent is set (the capture keeps the cursor's corner).
    ///
    /// A positive typed extent keeps the cursor's **sign** on that axis, so
    /// dragging left or up still builds the rectangle in that quadrant; a
    /// negative extent is SketchUp's documented "opposite to the indicated
    /// direction" form and flips that sign. The other axis keeps the cursor's
    /// value verbatim. `0` is the unset sentinel.
    pub(super) fn typed_rect_corner(&self, corner1: Point3, cursor: Point3) -> Option<Point3> {
        let width_raw = self
            .tool_parameter(ToolParameter::RectWidth)
            .number()
            .unwrap_or(0.0);
        let height_raw = self
            .tool_parameter(ToolParameter::RectHeight)
            .number()
            .unwrap_or(0.0);
        let width_set = width_raw.is_finite() && width_raw != 0.0;
        let height_set = height_raw.is_finite() && height_raw != 0.0;
        if !width_set && !height_set {
            return None;
        }
        let signed_extent = |raw: f64, corner: f64, cursor: f64| {
            let cursor_sign = if cursor < corner { -1.0 } else { 1.0 };
            let typed_sign = if raw < 0.0 { -1.0 } else { 1.0 };
            corner + cursor_sign * typed_sign * raw.abs()
        };
        let x = if width_set {
            signed_extent(width_raw, corner1.x, cursor.x)
        } else {
            cursor.x
        };
        let y = if height_set {
            signed_extent(height_raw, corner1.y, cursor.y)
        } else {
            cursor.y
        };
        Some(Point3 { x, y, z: cursor.z })
    }

    /// The edge point a typed CIRCLE radius selects, or `None` when the radius is
    /// unset (the capture keeps the cursor-defined edge).
    ///
    /// The direction is the cursor's, so the typed radius owns only the distance;
    /// a zero-length direction has no honest edge and leaves the capture raw (the
    /// command then refuses the degenerate circle).
    pub(super) fn typed_circle_edge(
        &self,
        center: Point3,
        cursor: Option<Point3>,
    ) -> Option<Point3> {
        let radius = self.tool_parameter(ToolParameter::CircleRadius).number()?;
        if !radius.is_finite() || radius <= 0.0 {
            return None;
        }
        // A full circle has no direction: the typed radius owns the distance and
        // any non-zero direction places the edge. A cursor still on the centre
        // therefore falls back to +X instead of refusing the one honest input.
        let edge = cursor?;
        let dx = edge.x - center.x;
        let dy = edge.y - center.y;
        let distance = dx.hypot(dy);
        let (ux, uy) = if distance.is_finite() && distance > f64::EPSILON {
            (dx / distance, dy / distance)
        } else {
            (1.0, 0.0)
        };
        Some(Point3 {
            x: center.x + ux * radius,
            y: center.y + uy * radius,
            z: center.z,
        })
    }

    /// Complete a one-point CIRCLE capture when a typed radius is set.
    ///
    /// A typed radius fully defines the circle once its centre is picked: there
    /// is no direction left to choose. This adds the radius endpoint (using the
    /// live cursor direction, or +X when the cursor is still on the centre) so
    /// the ordinary two-point validator and the typed-radius override both run.
    /// No-op for every other kind, for an unset radius, and when a second point
    /// is already captured.
    pub fn complete_typed_circle(&mut self) -> CadResult<()> {
        let radius = self
            .tool_parameter(ToolParameter::CircleRadius)
            .number()
            .unwrap_or(0.0);
        if !radius.is_finite() || radius <= 0.0 {
            return Ok(());
        }
        let center = match &self.tool {
            ToolState::Drawing(capture)
                if capture.tool.kind() == DrawToolKind::Circle
                    && capture.tool.points().len() == 1 =>
            {
                capture.tool.points()[0]
            }
            _ => return Ok(()),
        };
        let cursor = self.draw_preview().and_then(|preview| preview.cursor);
        let edge = self.typed_circle_edge(center, cursor).unwrap_or(Point3 {
            x: center.x + radius,
            y: center.y,
            z: center.z,
        });
        if let ToolState::Drawing(capture) = &mut self.tool {
            capture.tool.push_point(edge)?;
        }
        Ok(())
    }

    /// The preview cursor a typed ROTATE angle selects, or `None` when the angle
    /// is unset (the capture keeps the cursor-defined angle).
    ///
    /// The radius stays the cursor's distance from the base, so only the
    /// direction is replaced. A cursor on the base has no radius to rotate.
    pub(super) fn typed_rotate_cursor(
        &self,
        base: Point3,
        cursor: Option<Point3>,
    ) -> Option<Point3> {
        let degrees = self.tool_parameter(ToolParameter::RotateAngle).number()?;
        if !degrees.is_finite() || degrees == 0.0 {
            return None;
        }
        let cursor = cursor?;
        let dx = cursor.x - base.x;
        let dy = cursor.y - base.y;
        let radius = dx.hypot(dy);
        if !radius.is_finite() || radius <= f64::EPSILON {
            return None;
        }
        let radians = degrees.to_radians();
        Some(Point3 {
            x: base.x + radius * radians.cos(),
            y: base.y + radius * radians.sin(),
            z: base.z,
        })
    }

    /// The displacement a typed MOVE distance selects, or `None` when the distance
    /// is unset.
    ///
    /// The cursor's direction is kept; only the magnitude changes. A zero
    /// displacement has no direction to scale, so the capture keeps it (the
    /// command then refuses the no-op).
    pub(super) fn typed_move_delta(&self, delta: Point3) -> Option<Point3> {
        let distance = self.tool_parameter(ToolParameter::MoveDistance).number()?;
        if !distance.is_finite() || distance <= 0.0 {
            return None;
        }
        let magnitude = delta.x.hypot(delta.y).hypot(delta.z);
        if !magnitude.is_finite() || magnitude <= f64::EPSILON {
            return None;
        }
        let scale = distance / magnitude;
        Some(Point3 {
            x: delta.x * scale,
            y: delta.y * scale,
            z: delta.z * scale,
        })
    }
    /// Attach the session side count to both POLYGON previews and constrain the
    /// pending point entry (grid/ortho) so the rubber band matches the committed
    /// point; a pending entity pick stays raw.
    pub(super) fn annotate_draw_preview(&self, mut preview: DrawPreview) -> DrawPreview {
        preview.polygon_sides = matches!(
            preview.kind,
            DrawToolKind::Polygon | DrawToolKind::PolygonCircumscribed
        )
        .then_some(self.polygon_sides());
        let pending_pick = matches!(
            &self.tool,
            ToolState::Drawing(capture) if capture.tool.requires_entity_pick()
        );
        if !pending_pick {
            preview.cursor =
                self.constrained_cursor(preview.points.last().copied(), preview.cursor);
        }
        // A typed LINE length/direction owns the pending endpoint, so the rubber
        // band shows exactly the segment the confirm will create. The pure tool
        // never sees the session parameters; this is the one place that composes
        // them.
        if preview.kind == DrawToolKind::Line && preview.points.len() == 1 {
            if let Some(end) = self.typed_line_end(preview.points[0], preview.cursor) {
                preview.cursor = Some(end);
            }
        }
        if preview.kind == DrawToolKind::Move && preview.points.len() == 1 {
            if let Some(cursor) = preview.cursor {
                let delta = Point3 {
                    x: cursor.x - preview.points[0].x,
                    y: cursor.y - preview.points[0].y,
                    z: cursor.z - preview.points[0].z,
                };
                if let Some(typed) = self.typed_move_delta(delta) {
                    preview.cursor = Some(Point3 {
                        x: preview.points[0].x + typed.x,
                        y: preview.points[0].y + typed.y,
                        z: preview.points[0].z + typed.z,
                    });
                }
            }
        }
        if preview.kind == DrawToolKind::Scale && preview.points.len() >= 2 {
            if let Some(target) = self.typed_scale_target(preview.points[0], preview.points[1]) {
                preview.cursor = Some(target);
            }
        }
        if preview.kind == DrawToolKind::Rotate && preview.points.len() == 1 {
            if let Some(cursor) = self.typed_rotate_cursor(preview.points[0], preview.cursor) {
                preview.cursor = Some(cursor);
            }
        }
        if preview.kind == DrawToolKind::Circle && preview.points.len() == 1 {
            if let Some(edge) = self.typed_circle_edge(preview.points[0], preview.cursor) {
                preview.cursor = Some(edge);
            }
        }
        if preview.kind == DrawToolKind::Rectang && preview.points.len() == 1 {
            // A typed extent owns the matching axis; the other axis keeps the
            // cursor's own value. Before the pointer moves there is no second
            // corner to complete, so the raw cursor (or its absence) stays.
            if let Some(cursor) = preview.cursor {
                if let Some(corner) = self.typed_rect_corner(preview.points[0], cursor) {
                    preview.cursor = Some(corner);
                }
            }
        }
        preview
    }

    pub fn draw_intent(&self) -> CadResult<DrawIntent> {
        let (intent, command) = match &self.tool {
            ToolState::Drawing(capture) => (capture.tool.intent()?, capture.command),
            _ => return Err(CadError::InvalidInput("no drawing tool is active".into())),
        };
        // The typed dimensions are session state, so the pure capture hands back
        // the cursor-defined geometry and this layer replaces it. A positive LINE
        // length with neither an angle nor a cursor direction is refused by name
        // instead of silently solidifying a zero-length line.
        match intent {
            // The interactive bare `WALL` reuses the two-point LINE capture but
            // records `CommandId::Wall`, so its confirmed line becomes the wall
            // intent. The typed length/angle override is applied first, exactly
            // as it is for LINE, so the preview and the commit cannot disagree.
            DrawIntent::Line { start, end } => {
                let length = self
                    .tool_parameter(ToolParameter::LineLength)
                    .number()
                    .unwrap_or(0.0);
                let end = if !length.is_finite() || length <= 0.0 {
                    end
                } else {
                    let Some(typed) = self.typed_line_end(start, Some(end)) else {
                        return Err(CadError::InvalidInput(
                            "line.direction: a typed LINE length needs a non-zero direction (move the cursor or set lineAngle)"
                                .into(),
                        ));
                    };
                    typed
                };
                if command == CommandId::Wall {
                    Ok(DrawIntent::Wall { start, end })
                } else {
                    Ok(DrawIntent::Line { start, end })
                }
            }
            DrawIntent::Scale { base, factor } => {
                let typed = self
                    .tool_parameter(ToolParameter::ScaleFactor)
                    .number()
                    .unwrap_or(0.0);
                if !typed.is_finite() || typed <= 0.0 {
                    return Ok(DrawIntent::Scale { base, factor });
                }
                Ok(DrawIntent::Scale {
                    base,
                    factor: typed,
                })
            }
            DrawIntent::Move { delta } => {
                let typed = self.typed_move_delta(delta).unwrap_or(delta);
                // The MOVE array suffix (`3x`/`3*`/`3/`) rides the two session
                // parameters; `0` keeps the ordinary in-place move.
                let count = self
                    .tool_parameter(ToolParameter::MoveArrayCount)
                    .number()
                    .unwrap_or(0.0);
                if count.is_finite() && count >= 1.0 {
                    let mode = self
                        .tool_parameter(ToolParameter::MoveArrayMode)
                        .number()
                        .unwrap_or(0.0);
                    Ok(DrawIntent::MoveArray {
                        delta: typed,
                        count: count.round() as u32,
                        mode: u8::from(mode >= 0.5),
                    })
                } else {
                    Ok(DrawIntent::Move { delta: typed })
                }
            }
            DrawIntent::Rotate { base, angle } => {
                let degrees = self
                    .tool_parameter(ToolParameter::RotateAngle)
                    .number()
                    .unwrap_or(0.0);
                if !degrees.is_finite() || degrees == 0.0 {
                    return Ok(DrawIntent::Rotate { base, angle });
                }
                Ok(DrawIntent::Rotate {
                    base,
                    angle: degrees.to_radians(),
                })
            }
            DrawIntent::Circle { center, edge } => {
                let Some(typed) = self.typed_circle_edge(center, Some(edge)) else {
                    return Ok(DrawIntent::Circle { center, edge });
                };
                Ok(DrawIntent::Circle {
                    center,
                    edge: typed,
                })
            }
            DrawIntent::Rect { corner1, corner2 } => {
                let Some(typed) = self.typed_rect_corner(corner1, corner2) else {
                    return Ok(DrawIntent::Rect { corner1, corner2 });
                };
                Ok(DrawIntent::Rect {
                    corner1,
                    corner2: typed,
                })
            }
            other => Ok(other),
        }
    }

    /// The target point a typed SCALE factor selects, or `None` when the factor
    /// is unset.
    ///
    /// The capture's second point is the reference vector from the base; the typed
    /// factor scales that vector. A zero reference has no direction to scale.
    pub(super) fn typed_scale_target(&self, base: Point3, reference: Point3) -> Option<Point3> {
        let factor = self.tool_parameter(ToolParameter::ScaleFactor).number()?;
        if !factor.is_finite() || factor <= 0.0 {
            return None;
        }
        let dx = reference.x - base.x;
        let dy = reference.y - base.y;
        let dz = reference.z - base.z;
        if dx.hypot(dy).hypot(dz) <= f64::EPSILON {
            return None;
        }
        Some(Point3 {
            x: base.x + dx * factor,
            y: base.y + dy * factor,
            z: base.z + dz * factor,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect_session(width: f64, height: f64) -> SessionState {
        let mut session = SessionState::new(DocumentId(1), AppMode::Work);
        session.force_tool_parameter(ToolParameter::RectWidth, ToolValue::Number(width));
        session.force_tool_parameter(ToolParameter::RectHeight, ToolValue::Number(height));
        session
    }

    #[test]
    fn a_negative_rect_extent_applies_the_opposite_direction() {
        let corner = Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let cursor = Point3 {
            x: 5.0,
            y: 5.0,
            z: 0.0,
        };
        let typed = |width, height| {
            rect_session(width, height)
                .typed_rect_corner(corner, cursor)
                .expect("a set extent composes")
        };
        // Positive extents follow the cursor; negative ones flip that axis.
        let positive = typed(2.0, 1.0);
        assert_eq!((positive.x, positive.y), (2.0, 1.0));
        let negative_width = typed(-2.0, 1.0);
        assert_eq!((negative_width.x, negative_width.y), (-2.0, 1.0));
        let negative_height = typed(2.0, -1.0);
        assert_eq!((negative_height.x, negative_height.y), (2.0, -1.0));
        // A negative typed value flips the **cursor's** sign too: dragging left
        // with a positive width builds right, and a negative width builds left.
        let left = Point3 {
            x: -5.0,
            y: 5.0,
            z: 0.0,
        };
        let left_positive = rect_session(2.0, 1.0)
            .typed_rect_corner(corner, left)
            .expect("composes");
        assert_eq!((left_positive.x, left_positive.y), (-2.0, 1.0));
        let left_negative = rect_session(-2.0, 1.0)
            .typed_rect_corner(corner, left)
            .expect("composes");
        assert_eq!((left_negative.x, left_negative.y), (2.0, 1.0));
        // Both extents unset leaves the capture to the cursor.
        assert!(rect_session(0.0, 0.0)
            .typed_rect_corner(corner, cursor)
            .is_none());
    }
}
