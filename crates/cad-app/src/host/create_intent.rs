impl HostController {
    pub(super) fn create_intent_payload(
        &self,
        intent: DrawIntent,
        selection: &[SelectionRef],
    ) -> CadResult<(crate::CommandId, crate::CommandPayload)> {
        Ok(match intent {
            DrawIntent::Line { start, end } => (
                crate::CommandId::CreateLine,
                crate::CommandPayload::Points(vec![start, end]),
            ),
            // A continuous LINE chain travels as `Points` on the same LINE
            // command; the handler creates one LINE entity per consecutive pair
            // in one transaction. A closed chain already repeats its first point
            // as the last entry.
            DrawIntent::LineChain { points } => (
                crate::CommandId::CreateLine,
                crate::CommandPayload::Points(points),
            ),
            // The interactive bare `WALL`: the two captured points are the
            // baseline and the command supplies its declared default
            // thickness/height, exactly like the selected-LINE form.
            DrawIntent::Wall { start, end } => (
                crate::CommandId::Wall,
                crate::CommandPayload::Architecture(crate::ArchCommand::Wall(
                    crate::app_arch::default_wall_input(start, end),
                )),
            ),
            // XLINE/RAY: the two captured points (base, through) travel on the
            // dedicated payload; the clip box, span and finite-segment reduction
            // are the command layer's, so the payload never carries a length.
            DrawIntent::XLine { base, through } => (
                crate::CommandId::CreateXLine,
                crate::CommandPayload::XLine { base, through },
            ),
            DrawIntent::Ray { base, through } => (
                crate::CommandId::CreateRay,
                crate::CommandPayload::Ray { base, through },
            ),
            DrawIntent::Circle { center, edge } => (
                crate::CommandId::CreateCircle,
                crate::CommandPayload::Points(vec![center, edge]),
            ),
            // The three CIRCLE construction options travel as `Points` (the same
            // construction-input shape CreateCircle reads); the handler derives the
            // midpoint/circumcentre/half-distance radius, so the payload carries
            // exactly the clicks and nothing derived.
            DrawIntent::Circle2P { first, second } => (
                crate::CommandId::CreateCircle2P,
                crate::CommandPayload::Points(vec![first, second]),
            ),
            DrawIntent::Circle3P {
                first,
                second,
                third,
            } => (
                crate::CommandId::CreateCircle3P,
                crate::CommandPayload::Points(vec![first, second, third]),
            ),
            DrawIntent::CircleDiameter { center, diameter } => (
                crate::CommandId::CreateCircleDiameter,
                crate::CommandPayload::Points(vec![center, diameter]),
            ),
            // CIRCLE TTR: read the two picked LINE entities from the document,
            // solve the tangent centre at the session's typed radius, and commit
            // an ordinary CIRCLE. Only two `+Z` LINEs are implemented; every other
            // pair is refused by name before anything is written.
            DrawIntent::CircleTtr {
                first,
                second,
                first_pick,
                second_pick,
            } => {
                let drawing = self
                    .drawing()
                    .ok_or_else(|| CadError::InvalidInput("circle.ttr: no document".into()))?;
                let line = |reference: &cad_domain::SelectionRef| {
                    let entity = drawing.entity(reference.entity).ok_or_else(|| {
                        CadError::InvalidInput(
                            "circle.ttr.unsupported_pair: the picked object is not a LINE".into(),
                        )
                    })?;
                    match &entity.geometry {
                        cad_domain::SemanticGeometry::Line { start, end } => Ok((*start, *end)),
                        _ => Err(CadError::InvalidInput(
                            "circle.ttr.unsupported_pair: only two LINE objects are implemented"
                                .into(),
                        )),
                    }
                };
                let first_line = line(&first)?;
                let second_line = line(&second)?;
                let radius = self
                    .session
                    .tool_parameter(crate::ToolParameter::CircleRadius)
                    .number()
                    .unwrap_or(0.0);
                let center = tangent_circle_center(
                    first_line,
                    second_line,
                    first_pick,
                    second_pick,
                    radius,
                )?;
                (
                    crate::CommandId::CreateCircle,
                    crate::CommandPayload::Points(vec![
                        center,
                        cad_domain::Point3 {
                            x: center.x + radius,
                            y: center.y,
                            z: center.z,
                        },
                    ]),
                )
            }
            DrawIntent::Arc { points } => (
                crate::CommandId::CreateArc,
                crate::CommandPayload::Points(points.to_vec()),
            ),
            DrawIntent::Arc2Point { start, end, bulge } => (
                crate::CommandId::CreateArc2Point,
                crate::CommandPayload::Points(vec![start, end, bulge]),
            ),
            // PLINE: the captured vertices travel as `Points` (the payload the
            // create path already reads), so the handler builds the
            // `SemanticGeometry::Polyline` from exactly the points the user saw.
            DrawIntent::Polyline { points } => (
                crate::CommandId::CreatePolyline,
                crate::CommandPayload::Points(points),
            ),
            // FREEHAND: the sampled stroke travels as `Points` to the existing
            // `SKETCH` write (one open polyline, one transaction/undo step).
            DrawIntent::Freehand { points } => (
                crate::CommandId::Sketch,
                crate::CommandPayload::Points(points),
            ),
            // POSITION CAMERA: the two captured points are the whole input.
            DrawIntent::PositionCamera { eye, target } => (
                crate::CommandId::PositionCamera,
                crate::CommandPayload::PositionCamera { eye, target },
            ),
            // WALK / LOOK AROUND: one captured point each.
            DrawIntent::Walk { destination } => (
                crate::CommandId::Walk,
                crate::CommandPayload::Walk(crate::WalkCommand::To(destination)),
            ),
            DrawIntent::LookAround { target } => (
                crate::CommandId::LookAround,
                crate::CommandPayload::LookAround(crate::LookAroundCommand::At(target)),
            ),
            // WIPEOUT: every captured boundary vertex travels as `Points` (the
            // closed implicit ring). The plane/duplicate/area validation and the
            // `AcDbWipeout` mask construction are the command layer's, so the
            // payload carries exactly the clicks and nothing derived.
            DrawIntent::Wipeout { points } => (
                crate::CommandId::Wipeout,
                crate::CommandPayload::Points(points),
            ),
            // RECTANG: the two captured corners travel in click order as `Points`
            // (the payload the create path already reads); the handler canonicalises
            // the winding and builds the closed four-vertex polyline.
            DrawIntent::Rect { corner1, corner2 } => (
                crate::CommandId::CreateRectangle,
                crate::CommandPayload::Points(vec![corner1, corner2]),
            ),
            // ELLIPSE: the three captured axis-endpoint picks travel in click
            // order as `Points`; the handler builds the ellipse frame.
            DrawIntent::Ellipse { p1, p2, p3 } => (
                crate::CommandId::CreateEllipse,
                crate::CommandPayload::Points(vec![p1, p2, p3]),
            ),
            // POLYGON: the centre and radius point travel as `Points` (the
            // construction input the create path already reads); the side count
            // is the session sysvar the handler reads, so it never rides the
            // payload.
            DrawIntent::Polygon {
                center,
                radius_point,
            } => (
                crate::CommandId::CreatePolygon,
                crate::CommandPayload::Points(vec![center, radius_point]),
            ),
            // POLYGON CIRCUMSCRIBED: the centre and the **tangent-circle** point
            // travel as `Points` (the construction input the create path reads);
            // the side count is the session sysvar the handler reads, so it never
            // rides the payload. The vertex radius and the half-step rotation are
            // derived by the command layer.
            DrawIntent::PolygonCircumscribed {
                center,
                radius_point,
            } => (
                crate::CommandId::CreatePolygonCircumscribed,
                crate::CommandPayload::Points(vec![center, radius_point]),
            ),
            // POINT: the single captured position travels as `Points`.
            DrawIntent::Point { position } => (
                crate::CommandId::CreatePoint,
                crate::CommandPayload::Points(vec![position]),
            ),
            // SPLINE: the captured fit points travel as `Points`; the handler runs
            // the interpolation and stores one Spline entity.
            DrawIntent::Spline { fit_points } => (
                crate::CommandId::CreateSpline,
                crate::CommandPayload::Points(fit_points),
            ),
            // INSERT: the captured insertion point and the block name travel on
            // the payload; the command resolves the name against the drawing's
            // block metadata and composes the base-point transform. No block-table
            // write and no selection are involved.
            DrawIntent::InsertBlock { insertion, name } => (
                crate::CommandId::InsertBlock,
                crate::CommandPayload::InsertBlock {
                    insertion,
                    name,
                    scale: [1.0, 1.0, 1.0],
                    rotation_deg: 0.0,
                },
            ),
            // TEXT: the insertion point and the terminal text travel on the
            // payload; the height is the session typed channel
            // (`ToolParameter::TextHeight`), read here so the intent never carries
            // a session value of its own. The text was validated at capture time
            // (non-empty, at most `MAX_TOOL_TEXT_CHARS` characters) and is
            // re-validated by the command.
            DrawIntent::Text { position, text } => (
                crate::CommandId::CreateText,
                crate::CommandPayload::Text {
                    position,
                    text,
                    height: self
                        .session
                        .tool_parameter(crate::ToolParameter::TextHeight)
                        .number()
                        .unwrap_or(crate::draw_tool::TEXT_DEFAULT_HEIGHT),
                },
            ),
            // MTEXT: the two captured corners and the terminal text. This is the
            // only place the payload's **two-corner model** is applied: the wrap
            // width is `|opposite.x − first.x|` (finite, `> 0`, refused by name
            // otherwise), and the height, rotation and attachment come from the
            // session typed channel — the same `textHeight` TEXT uses, plus
            // `textRotation` (degrees → radians, converted once here) and
            // `mtextAttachment` (AutoCAD code `1..=9` → the domain alignment
            // pair). The payload's documented defaults are therefore reproduced
            // exactly when the parameters are untouched: `0` rad, Left/Top.
            // Nothing is fabricated: a degenerate or non-plan pair, an
            // unrepresentable rotation or an attachment code outside the closed
            // set is an explicit refusal that opens no transaction.
            DrawIntent::MText {
                first,
                opposite,
                text,
            } => {
                let width = mtext_wrap_width(first, opposite)?;
                let (h_align, v_align) = crate::app_drawing::mtext_attachment_align(&self.session)?;
                (
                    crate::CommandId::CreateMText,
                    crate::CommandPayload::MText {
                        position: first,
                        width: Some(width),
                        text,
                        height: self
                            .session
                            .tool_parameter(crate::ToolParameter::TextHeight)
                            .number()
                            .unwrap_or(crate::draw_tool::TEXT_DEFAULT_HEIGHT),
                        // The domain stores radians; the channel carries degrees.
                        rotation: crate::app_drawing::text_rotation_radians(&self.session)?,
                        h_align,
                        v_align,
                    },
                )
            }
            // TEXTEDIT: the pick resolved at capture time plus the replacement
            // text. The command re-reads the entity at apply time (never a stale
            // retarget) and preserves every field but the string.
            DrawIntent::TextEdit { target, text } => (
                crate::CommandId::TextEdit,
                crate::CommandPayload::TextEdit { target, text },
            ),
            // MLEADER: the captured arrow, the optional bends and the landing
            // point (the last captured point) plus the terminal text. The style
            // values are resolved by the command from the drawing's
            // `MLeaderStyle` table, so nothing style-shaped travels here; the
            // creation options (`STYLE`/`DOGLEG`/`DOGLEGANGLE`/`ATTACH`/
            // `TEXTANGLE`/`PATHTYPE`) are typed-line only, so the interactive
            // path keeps the session style (its path type decides LINE/SPLINE)
            // and the derived defaults. The legacy two-point capture maps to
            // `bends: None` (not `Some(empty)`): that keeps the old two-vertex
            // geometry and the old `mleader.spline_two_vertices` wording, while
            // any intermediate point rides as a typed bend.
            DrawIntent::MLeader {
                arrow,
                bends,
                landing,
                text,
            } => (
                crate::CommandId::MLeader,
                crate::CommandPayload::MLeader {
                    arrow,
                    landing,
                    bends: if bends.is_empty() { None } else { Some(bends) },
                    text,
                    style_name: None,
                    dogleg_length: None,
                    dogleg_angle: None,
                    attachment: None,
                    text_angle: None,
                    path_type: None,
                    // The interactive tool captures points and text only, so the
                    // content kind is the text-driven default (MText / none).
                    content: None,
                },
            ),
            // EXTRUDE: the selection snapshot is the profile; the signed distance
            // is the session typed channel read by the command layer.
            DrawIntent::Extrude => (
                crate::CommandId::Extended(crate::ExtendedCommandId::Extrude),
                crate::CommandPayload::ProfileRefs(selection.to_vec()),
            ),
            DrawIntent::Revolve => (
                crate::CommandId::Extended(crate::ExtendedCommandId::Revolve),
                crate::CommandPayload::ProfileRefs(selection.to_vec()),
            ),
            // WELDSYMBOL: the app reads the selected weld bead and the typed
            // kind/length/angle parameters; no payload fields travel.
            DrawIntent::WeldSymbol => (crate::CommandId::WeldSymbol, crate::CommandPayload::None),
            // DATUMPLANE: axis/offset come from the session typed channel and the
            // name is generated by the command layer.
            DrawIntent::DatumPlane => (crate::CommandId::DatumPlane, crate::CommandPayload::None),
            DrawIntent::DatumAxis => (crate::CommandId::DatumAxis, crate::CommandPayload::None),
            DrawIntent::DraftCheck => (crate::CommandId::DraftCheck, crate::CommandPayload::None),
            DrawIntent::Thicken => (
                crate::CommandId::Extended(crate::ExtendedCommandId::Thicken),
                crate::CommandPayload::None,
            ),
            DrawIntent::Sweep => (
                crate::CommandId::Extended(crate::ExtendedCommandId::Sweep),
                crate::CommandPayload::SweepProfile(selection.to_vec()),
            ),
            DrawIntent::Loft => (
                crate::CommandId::Extended(crate::ExtendedCommandId::Loft),
                crate::CommandPayload::ProfileRefs(selection.to_vec()),
            ),
            // FOLLOWME: the selection snapshot carries both the profile and the
            // path; the command partitions and validates it. There is no
            // parameter, so nothing else travels.
            DrawIntent::FollowMe => (
                crate::CommandId::Extended(crate::ExtendedCommandId::FollowMe),
                crate::CommandPayload::FollowMeProfile(selection.to_vec()),
            ),
            // RECTANGROTATED/PIE: the clicks are the whole input and travel as
            // `Points`, exactly as captured.
            DrawIntent::RectangRotated {
                corner,
                edge_end,
                width_point,
            } => (
                crate::CommandId::Extended(crate::ExtendedCommandId::RectangRotated),
                crate::CommandPayload::Points(vec![corner, edge_end, width_point]),
            ),
            DrawIntent::Pie { center, start, end } => (
                crate::CommandId::Extended(crate::ExtendedCommandId::Pie),
                crate::CommandPayload::Points(vec![center, start, end]),
            ),
            // SLICE: the three plane points travel exactly as captured; the
            // command derives the plane and replaces the selected solid.
            DrawIntent::Slice {
                first,
                second,
                third,
            } => (
                crate::CommandId::Extended(crate::ExtendedCommandId::Slice),
                crate::CommandPayload::Points(vec![first, second, third]),
            ),
            // SLICE plane options: canonicalise the chosen option (`XY`/`YZ`/
            // `ZX`/`Zaxis`/`View`) into the same three plane points the command
            // already consumes, so the half-space split, the `slice.*` refusals,
            // attributes, one transaction and undo/redo are the Round 58 path.
            // `View` resolves the current viewport camera's forward direction;
            // an absent/degenerate view refuses as `slice.view_unavailable`.
            DrawIntent::SlicePlane { plane, points } => {
                let view_forward = if plane == crate::SlicePlane::View {
                    self.application
                        .workspace
                        .viewports
                        .get(&self.viewport_id)
                        .and_then(|viewport| viewport.camera.view_basis().ok())
                        .map(|basis| basis.forward)
                } else {
                    None
                };
                let plane_points = crate::slice_plane_points(plane, &points, view_forward)?;
                (
                    crate::CommandId::Extended(crate::ExtendedCommandId::Slice),
                    crate::CommandPayload::Points(plane_points.to_vec()),
                )
            }
            // SLICE Object/Surface: re-resolve the picked reference against the
            // current document into `(origin, normal)` and canonicalise it into
            // the same three plane points the command already consumes. The
            // picked entity may have been erased or replaced between the pick
            // and the confirm, so the refusal happens here against the live
            // document, never trusting capture-time state.
            DrawIntent::SlicePick { plane, pick } => {
                let drawing = self.drawing().ok_or_else(|| {
                    CadError::InvalidInput(
                        "slice.pick_no_document: no document is open to resolve the picked \
                         cutting-plane object"
                            .into(),
                    )
                })?;
                let (origin, normal) =
                    crate::slice_plane_pick_frame(&drawing, self.document_id, plane, &pick)?;
                let plane_points = crate::slice_plane_pick_points(plane, origin, normal)?;
                (
                    crate::CommandId::Extended(crate::ExtendedCommandId::Slice),
                    crate::CommandPayload::Points(plane_points.to_vec()),
                )
            }
            // ARRAYRECT/ARRAYPOLAR: the selection snapshot travels as the refs;
            // the row/column/item parameters and the fill angle are the session
            // typed channel the command layer reads, so they never ride the
            // payload. ARRAYPOLAR additionally carries the one captured centre.
            DrawIntent::ArrayRect => (
                crate::CommandId::ArrayRectangular,
                crate::CommandPayload::ArrayRect {
                    refs: selection.to_vec(),
                },
            ),
            DrawIntent::ArrayPolar { center } => (
                crate::CommandId::ArrayPolar,
                crate::CommandPayload::ArrayPolar {
                    refs: selection.to_vec(),
                    center,
                },
            ),
            // HATCH: the selection snapshot is the boundary (the tool captures no
            // points); the pattern type/spacing/angle/double/style are the session
            // typed channel the command layer reads, so they never ride the
            // payload.
            DrawIntent::Hatch => (
                crate::CommandId::Hatch,
                crate::CommandPayload::Hatch {
                    refs: selection.to_vec(),
                },
            ),
            // HATCHPOINT: the one captured internal point travels on the payload;
            // the boundary discovery, islands and the same HATCH parameter channel
            // are the command layer's, so no selection is sent.
            DrawIntent::HatchPoint { seed } => (
                crate::CommandId::HatchPoint,
                crate::CommandPayload::HatchPoint { seed },
            ),
            // HATCH *Pick points*: the captured internal points travel on the
            // payload; the command discovers the boundary/island loops with the
            // HATCHPOINT pipeline and reads the same fill parameter channel, so no
            // selection is sent and the command id stays `Hatch`.
            DrawIntent::HatchPoints { seeds, options } => (
                crate::CommandId::Hatch,
                crate::CommandPayload::HatchPoints {
                    seeds,
                    // The capture's creation-time boundary options (boundary
                    // set / Remove / Add) set through the session option
                    // selectors from the real selection; default when unused.
                    options,
                },
            ),
            // BOUNDARY: the one captured internal point travels on the payload;
            // the shared boundary discovery, the island set and the loop-to-world
            // conversion are the command layer's, so no selection is sent.
            DrawIntent::Boundary { seed } => (
                crate::CommandId::Boundary,
                crate::CommandPayload::BoundaryPoint(crate::command_id::boundary::BoundaryInput {
                    seed,
                    // The interactive capture prompts no `-BOUNDARY` option: the
                    // documented default (whole drawing, island detection on) is the
                    // interactive behaviour, exactly like AutoCAD's initial values.
                    // Options ride the payload for programmatic callers.
                    options: crate::command_id::boundary::BoundaryOptions::default(),
                }),
            ),
            _ => {
                return Err(CadError::Invariant(
                    "draw intent routed to the wrong creation mapper".into(),
                ));
            }
        })
    }
}
