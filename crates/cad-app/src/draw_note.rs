
impl Application {
    /// `DRAWNOTE [BORDER [BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON]] x y
    /// [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] [JUSTIFY LEFT|CENTER|RIGHT]
    /// [PADDING <mm>] [TEXT] <text>`:
    /// write one paper TEXT annotation with an optional text height and an
    /// optional rotation (degrees, applied to the TEXT and the border), an
    /// optional horizontal alignment (stored on the TEXT `h_align` and used to
    /// place the border estimate), an optional border padding in millimetres
    /// (default 1.0), with a leader its LINE and V arrowhead, and with a
    /// border in the selected outline style around the estimated (unrotated)
    /// text box, rotated about the note origin when the angle is non-zero.
    /// The default/`BOX` style is the legacy four paper LINEs. The optional
    /// parse-time `TEXT` literal marker is already consumed: `input.text` is
    /// the literal text (which may start with `HEIGHT`, `ANGLE`, `JUSTIFY`,
    /// `PADDING` or `TEXT`).
    pub(crate) fn draw_note(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::DrawNote(input) => input.clone(),
            _ => return Err(invalid(
                "drawing.note_payload",
                "DRAWNOTE takes a DrawNote { x, y, leader, text, border, border_shape, height, \
                 angle, justify, padding } payload",
            )),
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWNOTE writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.note_position",
                "DRAWNOTE needs finite paper coordinates",
            ));
        }
        if let Some([tx, ty]) = input.leader {
            if !(tx.is_finite() && ty.is_finite()) {
                return Err(invalid(
                    "drawing.note_leader",
                    "DRAWNOTE leader coordinates must be finite",
                ));
            }
            let distance = (input.x - tx).hypot(input.y - ty);
            if distance <= NOTE_LEADER_MIN_DISTANCE {
                return Err(invalid(
                    "drawing.note_leader",
                    "the leader target must differ from the note position",
                ));
            }
        }
        let text = input.text.trim();
        if text.is_empty() {
            return Err(invalid(
                "drawing.note_empty",
                "DRAWNOTE needs non-empty annotation text",
            ));
        }
        if text.len() > NOTE_MAX_BYTES {
            return Err(invalid(
                "drawing.note_too_long",
                format!("a note is limited to {NOTE_MAX_BYTES} bytes"),
            ));
        }
        if text.chars().any(char::is_control) {
            return Err(invalid(
                "drawing.note_text",
                "a note cannot contain control characters or line breaks",
            ));
        }
        let height = input.height.unwrap_or(NOTE_HEIGHT);
        if !(height.is_finite() && height > 0.0 && height <= NOTE_MAX_HEIGHT) {
            return Err(invalid(
                "drawing.note_height",
                format!(
                    "DRAWNOTE HEIGHT must be finite, greater than 0 and at most 1000; got {height}"
                ),
            ));
        }
        let angle = input.angle.unwrap_or(0.0);
        if !angle.is_finite() {
            return Err(invalid(
                "drawing.note_angle",
                format!("DRAWNOTE ANGLE must be a finite number of degrees; got {angle}"),
            ));
        }
        let justify = input.justify.unwrap_or(TextAlignH::Left);
        let padding = input.padding.unwrap_or(NOTE_BORDER_PADDING);
        if !(padding.is_finite() && (0.0..=NOTE_MAX_PADDING).contains(&padding)) {
            return Err(invalid(
                "drawing.note_padding",
                format!(
                    "DRAWNOTE PADDING must be finite, at least 0 and at most 1000; got {padding}"
                ),
            ));
        }
        let rotation = if angle == 0.0 {
            0.0
        } else {
            angle.to_radians()
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if drawing.layout(layout).is_none() {
            return Err(invalid(
                "drawing.no_sheet",
                format!("layout {} does not exist", layout.0),
            ));
        }
        if drawing.layer(LayerId(0)).is_none() {
            return Err(invalid(
                "drawing.missing_layer",
                "DRAWNOTE writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities = Vec::new();
        let id = candidate.allocate_entity_id();
        entities.push(DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Paper(layout),
            geometry: SemanticGeometry::Text {
                text: text.to_string(),
                position: Point3 {
                    x: input.x,
                    y: input.y,
                    z: 0.0,
                },
                style: StyleId(0),
                height,
                rotation,
                font: None,
                h_align: justify,
                v_align: TextAlignV::Bottom,
                wrap_width: None,
                width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
                line_spacing: TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: NOTE_ORDER,
        });
        if let Some([tx, ty]) = input.leader {
            entities.push(paper_line(
                candidate.allocate_entity_id(),
                layout,
                (input.x, input.y),
                (tx, ty),
                NOTE_LEADER_ORDER,
            ));
            // `anchor` points from the target back toward the note. Both legs
            // leave the target at ±15° around that anchor, so their tips meet
            // on the target and the V opens toward the note.
            let distance = (input.x - tx).hypot(input.y - ty);
            let anchor = ((input.x - tx) / distance, (input.y - ty) / distance);
            let (sin, cos) = NOTE_ARROW_HALF_ANGLE.sin_cos();
            for (index, sign) in [1.0_f64, -1.0_f64].into_iter().enumerate() {
                let s = sign * sin;
                let vx = anchor.0 * cos - anchor.1 * s;
                let vy = anchor.0 * s + anchor.1 * cos;
                entities.push(paper_line(
                    candidate.allocate_entity_id(),
                    layout,
                    (tx, ty),
                    (tx + NOTE_ARROW_LENGTH * vx, ty + NOTE_ARROW_LENGTH * vy),
                    NOTE_ARROW_ORDER + index as i64,
                ));
            }
        }
        let border_shape = input.border_shape.unwrap_or(BorderShape::Box);
        if input.border {
            // The border is sized from the unrotated text box and rotated
            // about the note origin together with the TEXT when ANGLE is
            // non-zero; ANGLE 0 keeps the legacy axis-aligned corners exactly.
            // The horizontal estimate follows JUSTIFY: LEFT starts at x,
            // CENTER is centered on x and RIGHT ends at x.
            let width = text.chars().count() as f64 * height * NOTE_BORDER_WIDTH_FACTOR;
            let (left, right) = match justify {
                TextAlignH::Left => (input.x - padding, input.x + width + padding),
                TextAlignH::Center => (
                    input.x - width / 2.0 - padding,
                    input.x + width / 2.0 + padding,
                ),
                TextAlignH::Right => (input.x - width - padding, input.x + padding),
            };
            let bottom = input.y - padding;
            let top = input.y + height + padding;
            let origin = (input.x, input.y);
            match border_shape {
                BorderShape::Box => {
                    let corners = [(left, bottom), (right, bottom), (right, top), (left, top)];
                    let corners = if rotation == 0.0 {
                        corners
                    } else {
                        corners.map(|corner| rotate_point(corner, origin, rotation))
                    };
                    for (start, end) in [
                        (corners[0], corners[1]),
                        (corners[1], corners[2]),
                        (corners[2], corners[3]),
                        (corners[3], corners[0]),
                    ] {
                        entities.push(paper_line(
                            candidate.allocate_entity_id(),
                            layout,
                            start,
                            end,
                            NOTE_BORDER_ORDER,
                        ));
                    }
                }
                BorderShape::Circle => {
                    // Keep the ellipse bounding box equal to the border
                    // rectangle: the longer semi-axis is the major axis and
                    // the ratio stays in `(0, 1]`.
                    let box_width = right - left;
                    let box_height = top - bottom;
                    let (center, major_axis, ratio) = if box_width >= box_height {
                        (
                            ((left + right) / 2.0, (bottom + top) / 2.0),
                            (box_width / 2.0, 0.0),
                            box_height / box_width,
                        )
                    } else {
                        (
                            ((left + right) / 2.0, (bottom + top) / 2.0),
                            (0.0, box_height / 2.0),
                            box_width / box_height,
                        )
                    };
                    let center = rotate_point(center, origin, rotation);
                    let major_axis = rotate_vector(major_axis, rotation);
                    let id = candidate.allocate_entity_id();
                    entities.push(DbEntity {
                        object: cad_db::DbObject {
                            id: ObjectId(id.0),
                            type_key: "AcDbEllipse".into(),
                            revision: Revision(0),
                            source_handle: None,
                        },
                        id,
                        layer: LayerId(0),
                        space: SpaceId::Paper(layout),
                        geometry: SemanticGeometry::Ellipse {
                            center: Point3 {
                                x: center.0,
                                y: center.1,
                                z: 0.0,
                            },
                            normal: Point3 {
                                x: 0.0,
                                y: 0.0,
                                z: 1.0,
                            },
                            major_axis: Point3 {
                                x: major_axis.0,
                                y: major_axis.1,
                                z: 0.0,
                            },
                            ratio,
                            start: 0.0,
                            sweep: std::f64::consts::TAU,
                        },
                        draw_order: NOTE_BORDER_ORDER,
                    });
                }
                BorderShape::Triangle => {
                    let cx = (left + right) / 2.0;
                    let vertices = [(left, bottom), (right, bottom), (cx, top)];
                    push_polygon(
                        &mut entities,
                        &mut candidate,
                        layout,
                        &vertices,
                        origin,
                        rotation,
                    );
                }
                BorderShape::Diamond => {
                    let cx = (left + right) / 2.0;
                    let cy = (bottom + top) / 2.0;
                    let vertices = [(cx, top), (right, cy), (cx, bottom), (left, cy)];
                    push_polygon(
                        &mut entities,
                        &mut candidate,
                        layout,
                        &vertices,
                        origin,
                        rotation,
                    );
                }
                BorderShape::Hexagon => {
                    let w = right - left;
                    let cy = (bottom + top) / 2.0;
                    let vertices = [
                        (left + 0.25 * w, bottom),
                        (left + 0.75 * w, bottom),
                        (right, cy),
                        (left + 0.75 * w, top),
                        (left + 0.25 * w, top),
                        (left, cy),
                    ];
                    push_polygon(
                        &mut entities,
                        &mut candidate,
                        layout,
                        &vertices,
                        origin,
                        rotation,
                    );
                }
                BorderShape::Pentagon => {
                    let w = right - left;
                    let h = top - bottom;
                    let cx = (left + right) / 2.0;
                    let vertices = [
                        (cx, top),
                        (right, top - 0.25 * h),
                        (left + 0.8 * w, bottom),
                        (left + 0.2 * w, bottom),
                        (left, top - 0.25 * h),
                    ];
                    push_polygon(
                        &mut entities,
                        &mut candidate,
                        layout,
                        &vertices,
                        origin,
                        rotation,
                    );
                }
            }
        }
        let label = "drawnote";
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            label,
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[],
        )?;
        let patches = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, label, patches),
        )?;
        let objects: Vec<ObjectId> = entities
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        let leader_detail = match input.leader {
            Some([tx, ty]) => format!(" with a leader line and arrow to ({tx} , {ty})"),
            None => String::new(),
        };
        let border_detail = if !input.border {
            ""
        } else {
            match border_shape {
                BorderShape::Box => " with a rectangular border (4 paper lines)",
                BorderShape::Circle => " with a circular border (1 paper ellipse)",
                BorderShape::Triangle => " with a triangular border (3 paper lines)",
                BorderShape::Hexagon => " with a hexagonal border (6 paper lines)",
                BorderShape::Diamond => " with a diamond border (4 paper lines)",
                BorderShape::Pentagon => " with a pentagonal border (5 paper lines)",
            }
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.note_created".into(),
                message: format!(
                    "DRAWNOTE: wrote a {height} mm paper annotation at ({} , {}){leader_detail}{border_detail}; \
                     background masks, symbols and associative attachment are NOT IMPLEMENTED",
                    input.x, input.y,
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
