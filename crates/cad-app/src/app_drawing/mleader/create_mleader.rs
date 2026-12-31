#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Insert one multileader into model space on the active layer.
    ///
    /// Everything but the two points and the text comes from the drawing's
    /// `MLeaderStyle` row: dogleg length, landing gap, arrowhead size, text
    /// height, text style, vertical attachment, path type and content kind. The
    /// resolved snapshot is stored on the entity (P7b-1) — there is no second
    /// source, because the same resolution feeds both the definition and the
    /// export's style record.
    ///
    /// Refusals (named, nothing written, no transaction):
    ///
    /// * `mleader.payload` — a payload that is not `MLeader { .. }`;
    /// * `tool.text_too_long` — more than [`MAX_TOOL_TEXT_CHARS`] characters (an
    ///   empty text is *not* a refusal: it creates a content-less leader);
    /// * `mleader.style_missing` — the drawing has no `MLEADERSTYLE` with the
    ///   requested name (the typed `STYLE` selector) or the session's current one
    ///   (the builder pins `Standard`, so the latter is a corrupt-database case);
    /// * the option plan's refusals: `mleader.content_unsupported` (a style row
    ///   whose `170` is outside the four known kinds), `mleader.path_type`
    ///   (invisible path), `mleader.option_arrowhead_off`,
    ///   `mleader.option_max_points`, `mleader.style_invalid`;
    /// * the content refusals: `mleader.block_missing` (unknown block name),
    ///   `mleader.block_text_unexpected` (block content plus annotation text),
    ///   `mleader.tolerance_text_required` (an empty frame) and
    ///   `mleader.tolerance_height`;
    /// * the creation options' refusals: `mleader.option_dogleg` (a non-finite or
    ///   non-positive `dogleg_length`), `mleader.option_angle` (a non-finite
    ///   `dogleg_angle`), `mleader.option_attachment` (a horizontal code outside
    ///   `1..=3` or a vertical code outside `0..=10`);
    /// * every refusal [`MultiLeaderGeometry::created`] raises: non-finite or
    ///   non-`+Z`-coplanar points, a landing point no farther than the dogleg
    ///   length, or an unusable style size;
    /// * the multi-vertex (`bends`) refusals: `mleader.point_budget` (the
    ///   created line would fall outside 2..=64 vertices),
    ///   `mleader.points_not_finite` / `mleader.plane` (any typed bend), and
    ///   `mleader.leader_degenerate` (two consecutive path vertices coincide);
    /// * a missing active layer (the shared create funnel).
    pub(crate) fn create_mleader(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.create_mleader_with(session, command, None, None, None)
    }

    /// [`Self::create_mleader`] plus the legacy-leader creation options that
    /// `QLEADER`/`LEADER` add on top of the `MLEADER` payload.
    ///
    /// * `content` — the shared `CONTENT MTEXT|BLOCK <name>|TOLERANCE` request.
    ///   It is the same [`MLeaderContentSpec`] the `MLEADER` payload carries and
    ///   goes through [`Self::resolve_mleader_content`] unchanged, so block and
    ///   tolerance content follow exactly the same domain rules and DXF
    ///   round-trip; `None` keeps the payload's own content.
    /// * `arrowhead` — `QLEADER ARROW ON|OFF`; it becomes the created line's own
    ///   arrowhead override (size `0` plus bit `16` for `OFF`) and the style-row
    ///   arrowhead-off refusal is skipped only when it is explicitly `OFF`.
    /// * `max_points` — `QLEADER MAXPOINTS <n>`: the typed request is checked
    ///   against [`MAX_CREATED_LEADER_POINTS`] **before** any work, so a higher
    ///   count is the named `mleader.option_max_points` refusal and `2` (the
    ///   creation's own count) is honored.
    pub(crate) fn create_mleader_with(
        &mut self,
        session: &SessionState,
        command: &Command,
        content_override: Option<MLeaderContentSpec>,
        arrowhead: Option<bool>,
        max_points: Option<u32>,
    ) -> CadResult<CommandOutcome> {
        if let Some(requested) = max_points {
            check_leader_points(usize::try_from(requested).unwrap_or(usize::MAX))?;
        }
        let CommandPayload::MLeader {
            arrow,
            landing,
            bends,
            text,
            style_name,
            dogleg_length,
            dogleg_angle,
            attachment,
            text_angle,
            path_type,
            content,
        } = &command.payload
        else {
            return Err(CadError::InvalidInput(
                "mleader.payload: CreateMLeader needs a MLeader { arrow, landing, text, \
                 bends, style_name, dogleg_length, dogleg_angle, attachment, text_angle, \
                 path_type, content } payload"
                    .into(),
            ));
        };
        // A block-content leader carries no annotation string: the text field is
        // only the MText value (or the tolerance frame). Refusing here keeps the
        // two from being silently dropped. The effective content is the caller's
        // override (the legacy `QLEADER`/`LEADER` `CONTENT`) when present.
        let effective_content = content_override.as_ref().or(content.as_ref());
        if matches!(effective_content, Some(MLeaderContentSpec::Block(_)))
            && !text.trim().is_empty()
        {
            return Err(CadError::InvalidInput(format!(
                "mleader.block_text_unexpected: CONTENT BLOCK creates a leader whose annotation \
                 is the inserted block, so it takes no annotation text (got {} character(s)); \
                 nothing was written",
                text.chars().count()
            )));
        }
        let characters = text.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(CadError::InvalidInput(format!(
                "tool.text_too_long: MLEADER allows at most {MAX_TOOL_TEXT_CHARS} characters, \
                 got {characters}"
            )));
        }
        let (row, resolution, resolved_style_name, style_requested) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let drawing = document.drawing.as_ref();
            // The typed `STYLE` selector wins over the session's current style;
            // an empty selector is treated as absent (the grammar cannot produce
            // one, a programmatic caller might).
            let style_requested = style_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty());
            let style_name_query =
                style_requested.unwrap_or_else(|| session.current_mleader_style_name().trim());
            let row = drawing
                .mleader_style_by_name(style_name_query)
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "mleader.style_missing: the drawing has no MLEADERSTYLE named \
                         '{style_name_query}'"
                    ))
                })?;
            // Store the row's own name, not the constant, so a source row with a
            // different case is not silently renamed on the entity (and in the
            // written MLEADERSTYLE record).
            let style_name = row.name.clone();
            let resolution = drawing
                .resolve_mleader_style(style_name_query)
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "mleader.style_missing: the MLEADERSTYLE '{style_name_query}' did not \
                         resolve"
                    ))
                })?;
            (
                row.clone(),
                resolution,
                style_name,
                style_requested.is_some(),
            )
        };
        let options = plan_leader_options_with_path(&row, &resolution, arrowhead, *path_type)?;
        // The definition is derived by the one `created` rule. The resolved style
        // path (with a typed `PATHTYPE LINE|SPLINE` override, when present) is the
        // style snapshot's effective path; the domain builder stores the per-line
        // override bit only for an explicit option, so a style-only creation keeps
        // the legacy bit-clear shape.
        let mut values = resolution.values.clone();
        values.path_type = options.path;
        let create_options = MLeaderCreateOptions {
            dogleg_length: *dogleg_length,
            dogleg_angle: *dogleg_angle,
            attachment_point: attachment.map(|pair| pair.point),
            left_attachment: attachment.map(|pair| pair.left),
            text_angle: *text_angle,
            arrowhead,
            path_type: *path_type,
        };
        // The legacy leader's `CONTENT` is the same typed spec `MLEADER` carries;
        // it wins over the payload's own field (which is always `None` for
        // `QLEADER`/`LEADER`) and goes through exactly one resolution.
        let create_content =
            self.resolve_mleader_content(effective_content, text, &command.document)?;
        // The captured run: the arrow, the optional typed bends and the landing
        // point. With no bends this is exactly the legacy `[arrow, landing]`
        // pair, so `created_with_vertices` derives the same two-vertex line.
        let mut leader_points: Vec<Point3> =
            Vec::with_capacity(2 + bends.as_ref().map_or(0, |points| points.len()));
        leader_points.push(*arrow);
        if let Some(points) = bends.as_deref() {
            leader_points.extend_from_slice(points);
        }
        leader_points.push(*landing);
        let geometry = MultiLeaderGeometry::created_with_vertices(
            values,
            resolved_style_name.clone(),
            resolution.left_attachment,
            &leader_points,
            create_content,
            create_options,
        )?;
        // The entity content kind (`172`) overrides the style kind (`170`) only
        // when it actually differs, so a content-less or block/tolerance leader
        // under an MText style (and the reverse) reloads as what was created.
        let content_mask = if created_content_code(geometry.content().kind()) != row.content_type {
            MASK_CONTENT_TYPE
        } else {
            0
        };
        let geometry = with_created_adjustments(geometry, options.path, content_mask)?;
        let content = geometry.content().kind();
        // The actual created vertex count (`bends.len() + 2`). The legacy
        // two-coordinate form has exactly two; the typed `PATH` option adds one
        // per extra supplied point.
        let vertex_count = geometry
            .lines()
            .first()
            .map(|line| line.points.len())
            .unwrap_or(0);
        let options_row = create_options_report(create_options, &geometry);
        let mut outcome = self.commit_new_entity(
            session,
            command,
            SemanticGeometry::MultiLeader(Box::new(geometry)),
            "create mleader",
        )?;
        outcome
            .diagnostics
            .push(options_report(options, content, vertex_count));
        if let Some(row) = options_row {
            outcome.diagnostics.push(row);
        }
        if style_requested {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "mleader.style_selected".into(),
                message: format!(
                    "MLEADER: the typed STYLE selector resolved the MLEADERSTYLE \
                     '{resolved_style_name}'; every style-derived value (dogleg length, landing \
                     gap, arrowhead and text height, text style, path type, text angle type) is \
                     that row's resolved snapshot"
                ),
            });
        }
        if content == MLeaderContentKind::Block {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "mleader.content_block".into(),
                message: format!(
                    "MLEADER: the annotation is an inserted block (content kind Block, entity \
                     172 = 1, override mask 0x{content_mask:X} against the style's kind {}) — \
                     the block is stored in CONTEXT_DATA 341/15/16/46 and entity 344/10/43/176, \
                     so a reload resolves the same block and placement",
                    row.content_type
                ),
            });
        }
        if content == MLeaderContentKind::Tolerance {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "mleader.content_tolerance".into(),
                message: format!(
                    "MLEADER: the annotation is a feature-control frame (content kind Tolerance, \
                     entity 172 = 3, override mask 0x{content_mask:X} against the style's kind \
                     {}); the frame string and cell height are stored in the CONTEXT_DATA text \
                     fields because DXF has no separate tolerance payload",
                    row.content_type
                ),
            });
        }
        if content == MLeaderContentKind::None {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "mleader.content_none".into(),
                message: format!(
                    "MLEADER: created without annotation text (a real content-less leader): \
                     content kind None (entity 172 = 0, override mask 0x{content_mask:X} against \
                     the style's kind {}), so the entity carries the arrow, the leader line and \
                     the dogleg and no text",
                    row.content_type
                ),
            });
        }
        if options.path == MLeaderPathType::Spline && vertex_count == 2 {
            // The legacy two-coordinate line keeps its exact diagnostics; a
            // `PATH` line that supplied exactly two points gets the same code
            // with the updated note that more points are now a typed option.
            let message = if bends.is_some() {
                "MLEADER: the leader path type is spline (the MLEADERSTYLE path type or the \
                 typed PATHTYPE option) and it is stored as such, but the typed PATH option \
                 supplied only 2 points (the captured arrow and the landing point), so the \
                 created line has 2 vertices and the drawn spline is the straight degree-1 run \
                 between them; a bending spline needs three or more vertices — add points to \
                 `PATH <count> <x1> <y1> ...` or use MLEADEREDIT PATHTYPE/ADD on an existing \
                 leader"
                    .to_string()
            } else {
                format!(
                    "MLEADER: the leader path type is spline (the MLEADERSTYLE path type or the \
                     typed PATHTYPE option) and it is stored as such, but a created leader has \
                     only {MAX_CREATED_LEADER_POINTS} vertices (the captured arrow and the style \
                     dogleg start), so the drawn spline is the straight degree-1 run between \
                     them; a bending spline needs three or more vertices, and the typed line has \
                     exactly two coordinates (more leader vertices/line overrides come from \
                     MLEADEREDIT PATHTYPE/ADD, the supported path)"
                )
            };
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "mleader.spline_two_vertices".into(),
                message,
            });
        }
        if vertex_count > 2 {
            // The one positive multi-vertex note: the stored vertex count and
            // the display rule that will use it. The derived definition is the
            // one `MultiLeaderGeometry::new` builder, so this only reports it.
            let shape = if options.path == MLeaderPathType::Spline {
                let degree = 3.min(vertex_count.saturating_sub(1).max(1));
                format!("a degree-{degree} B-spline through all {vertex_count} control points")
            } else {
                format!("a polyline through all {vertex_count} vertices")
            };
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "mleader.vertices".into(),
                message: format!(
                    "MLEADER: the created leader line has {vertex_count} vertices (the captured \
                     arrow, {} typed bend(s) and the derived dogleg start), stored verbatim in \
                     LEADER_LINE, and the {} path ({}) draws {shape}",
                    vertex_count - 2,
                    options.path.token(),
                    shape
                ),
            });
        }
        Ok(outcome)
    }
}
/// The report row for the creation options that were actually applied.
///
/// Every explicit option lands in a stored field the exporter writes verbatim, so
/// this row names the value and the group it went to; no option is applied
/// silently. `None` when the payload asked for none.
pub(crate) fn create_options_report(
    options: MLeaderCreateOptions,
    geometry: &MultiLeaderGeometry,
) -> Option<Diagnostic> {
    let mut rows: Vec<String> = Vec::new();
    if options.dogleg_length.is_some() {
        let root = geometry.roots().first();
        rows.push(format!(
            "dogleg length {} (LEADER 40)",
            root.map(|root| root.dogleg_length).unwrap_or(f64::NAN)
        ));
    }
    if options.dogleg_angle.is_some() {
        let vector = geometry
            .roots()
            .first()
            .map(|root| root.dogleg_vector)
            .unwrap_or(cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            });
        rows.push(format!(
            "dogleg direction {}° (LEADER 11: {}, {})",
            vector.y.atan2(vector.x).to_degrees(),
            vector.x,
            vector.y
        ));
    }
    if options.left_attachment.is_some() || options.attachment_point.is_some() {
        let text = geometry.text();
        rows.push(format!(
            "text attachment pair {} / {} (entity 179/173, CONTEXT_DATA 171/174)",
            text.attachment_point, text.left_attachment
        ));
    }
    if options.text_angle.is_some() {
        let mode = geometry.style().text_angle_type;
        rows.push(format!(
            "text angle type {} (entity 174 = {}, style 175 mirror, mask 0x{:X})",
            mode.token(),
            mode.dxf(),
            geometry.override_mask() & MASK_TEXT_ANGLE
        ));
    }
    if options.path_type.is_some() {
        let line = geometry.lines().first();
        rows.push(format!(
            "leader path type {} (line LEADER_LINE 170 = {}, override bit 1 = {})",
            options
                .path_type
                .map(|path| path.token())
                .unwrap_or("INVISIBLE"),
            line.map(|line| line.path_type.dxf()).unwrap_or(0),
            line.map(|line| line.override_flags & cad_domain::MLeaderLine::PATH_TYPE != 0)
                .unwrap_or(false)
        ));
    }
    if options.arrowhead.is_some() {
        let line = geometry.lines().first();
        rows.push(format!(
            "arrowhead {} (line LEADER_LINE 40 = {}, override bit 16 = {})",
            if options.arrowhead == Some(false) {
                "off"
            } else {
                "on"
            },
            line.map(|line| line.arrowhead_size).unwrap_or(f64::NAN),
            line.map(|line| line.override_flags & cad_domain::MLeaderLine::ARROWHEAD_SIZE != 0)
                .unwrap_or(false)
        ));
    }
    if rows.is_empty() {
        return None;
    }
    Some(Diagnostic {
        object: None,
        code: "mleader.options_applied".into(),
        message: format!(
            "MLEADER: the typed creation option(s) replaced the resolved style values: {}. Every \
             one of them is stored on the entity in the group named above and written verbatim, so \
             it round-trips",
            rows.join("; ")
        ),
    })
}
/// Re-stamp the derived definition's leader path type and add the entity's
/// content-type override bit.
///
/// Both adjustments are properties `created_with_options` cannot decide alone:
/// the path type comes from the style plan (a spline style is stored, but the
/// derived definition is straight) and the content bit needs the **stored** style
/// row's content kind, which the command closes over. Everything else is the one
/// derivation, and the rebuild goes through [`MultiLeaderGeometry::new`] — the
/// same single display builder every other writer uses.
///
/// The derived display is rebuilt even when only the mask changes, so a stored
/// display can never disagree with the definition.
pub(crate) fn with_created_adjustments(
    geometry: MultiLeaderGeometry,
    path: MLeaderPathType,
    extra_mask: u32,
) -> CadResult<MultiLeaderGeometry> {
    let mask = geometry.override_mask() | extra_mask;
    if path == MLeaderPathType::StraightLineSegments && mask == geometry.override_mask() {
        return Ok(geometry);
    }
    let mut parts = MultiLeaderParts {
        style: geometry.style().clone(),
        style_name: geometry.style_name().to_string(),
        override_mask: mask,
        content: geometry.content().clone(),
        text: geometry.text().clone(),
        roots: geometry.roots().to_vec(),
        lines: geometry.lines().to_vec(),
        reserved: geometry.reserved().clone(),
        plane: geometry.plane(),
    };
    parts.style.path_type = path;
    for line in &mut parts.lines {
        line.path_type = path;
    }
    MultiLeaderGeometry::new(parts)
}
/// The DXF `172` code of a created content kind, to compare with the style's
/// `170` value.
pub(crate) fn created_content_code(content: MLeaderContentKind) -> i16 {
    content.dxf()
}
