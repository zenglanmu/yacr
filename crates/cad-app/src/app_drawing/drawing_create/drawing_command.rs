#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Dispatch the four drawing/edit commands.
    pub(crate) fn drawing_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match command.id {
            CommandId::CreateLine => self.create_line(session, command),
            CommandId::CreateXLine => self.create_xline(session, command),
            CommandId::CreateRay => self.create_ray(session, command),
            CommandId::CreateCircle => self.create_circle(session, command),
            CommandId::CreateCircle2P => self.create_circle_2p(session, command),
            CommandId::CreateCircle3P => self.create_circle_3p(session, command),
            CommandId::CreateCircleDiameter => self.create_circle_diameter(session, command),
            CommandId::CreateArc => self.create_arc(session, command),
            CommandId::CreateArc2Point => self.create_arc_2point(session, command),
            CommandId::CreatePolyline => self.create_polyline(session, command),
            CommandId::Wipeout => self.create_wipeout(session, command),
            CommandId::CreateRectangle => self.create_rectangle(session, command),
            CommandId::CreateEllipse => self.create_ellipse(session, command),
            CommandId::CreatePolygon => self.create_polygon(session, command),
            CommandId::CreatePolygonCircumscribed => {
                self.create_polygon_circumscribed(session, command)
            }
            CommandId::CreatePoint => self.create_point(session, command),
            CommandId::CreateSpline => self.create_spline(session, command),
            CommandId::CreateText => self.create_text(session, command),
            CommandId::CreateMText => self.create_mtext(session, command),
            CommandId::CreateShape => self.create_shape(session, command),
            CommandId::MLeader => self.create_mleader(session, command),
            CommandId::TextEdit => self.edit_text(command),
            CommandId::InsertBlock => self.insert_block(session, command),
            CommandId::MakeUnique => self.make_unique(session, command),
            CommandId::InsertComponent => self.insert_component(session, command),
            CommandId::ReplaceComponent => self.replace_component(session, command),
            CommandId::ComponentPattern => self.component_pattern(session, command),
            CommandId::MirrorComponent => self.mirror_components(session, command),
            CommandId::Mate => self.apply_mate(session, command),
            CommandId::DelMate => self.delete_mates(session, command),
            CommandId::MateFlip => self.flip_last_mate(session, command),
            CommandId::DatumPlane => self.datum_plane(session, command),
            CommandId::DatumAxis => self.datum_axis(session, command),
            CommandId::Wall => self.build_wall(session, command),
            CommandId::Level => self.build_level(session, command),
            CommandId::LevelEdit => self.edit_level(session, command),
            CommandId::GridLine => self.build_grid(session, command),
            CommandId::Room => {
                self.build_region(session, command, crate::app_arch::RegionKind::Room)
            }
            CommandId::BimArea => {
                self.build_region(session, command, crate::app_arch::RegionKind::BimArea)
            }
            CommandId::BimSpace => {
                self.build_region(session, command, crate::app_arch::RegionKind::BimSpace)
            }
            CommandId::Door => {
                self.host_opening(session, command, crate::app_arch::OpeningKind::Door)
            }
            CommandId::Window => {
                self.host_opening(session, command, crate::app_arch::OpeningKind::Window)
            }
            CommandId::Opening => {
                self.host_opening(session, command, crate::app_arch::OpeningKind::Opening)
            }
            CommandId::Floor => self.build_slab(session, command, crate::app_arch::SlabKind::Floor),
            CommandId::Roof => self.build_slab(session, command, crate::app_arch::SlabKind::Roof),
            CommandId::Ceiling => {
                self.build_slab(session, command, crate::app_arch::SlabKind::Ceiling)
            }
            CommandId::Beam => {
                self.build_member(session, command, crate::app_arch::MemberKind::Beam)
            }
            CommandId::Brace => {
                self.build_member(session, command, crate::app_arch::MemberKind::Brace)
            }
            CommandId::Column => self.build_column(session, command),
            CommandId::Stair => self.build_stair(session, command),
            CommandId::Ramp => self.build_ramp(session, command),
            CommandId::Footing => self.build_footing(session, command),
            CommandId::Duct => self.build_mep_run(session, command, crate::app_arch::MepKind::Duct),
            CommandId::CableTray => {
                self.build_mep_run(session, command, crate::app_arch::MepKind::CableTray)
            }
            CommandId::Pipe => self.build_mep_run(session, command, crate::app_arch::MepKind::Pipe),
            CommandId::Conduit => {
                self.build_mep_run(session, command, crate::app_arch::MepKind::Conduit)
            }
            CommandId::MakeDrawing => self.make_drawing(session, command),
            CommandId::Make2D => self.make_2d(session, command),
            CommandId::NewSheet => self.new_sheet(session, command),
            CommandId::SheetFormat => self.sheet_format(session, command),
            CommandId::DrawTitle => self.draw_title(session, command),
            CommandId::DrawDim => self.draw_dim(session, command),
            CommandId::DrawModelItems => self.draw_model_items(session, command),
            CommandId::DrawSmartDim => self.draw_smart_dim(session, command),
            CommandId::DrawBom => self.draw_bom(session, command),
            CommandId::WeldCutList => self.weld_cut_list(session, command),
            CommandId::SheetList => self.sheet_list(session, command),
            CommandId::MatList => self.material_list(session, command),
            CommandId::BimTable => self.bim_table(session, command),
            CommandId::Revision => self.revision(session, command),
            CommandId::RevisionTable => self.revision_table(session, command),
            CommandId::FeatureEdit => self.feature_edit(session, command),
            CommandId::FeatureDelete => self.feature_delete(session, command),
            CommandId::FeatureReorder => self.feature_reorder(session, command),
            CommandId::Rollback => self.feature_rollback(session, command),
            CommandId::RollForward => self.feature_rollforward(session, command),
            CommandId::FeatureSuppress => self.feature_suppress(session, command, true),
            CommandId::FeatureUnsuppress => self.feature_suppress(session, command, false),
            CommandId::DrawView => self.draw_view(session, command),
            CommandId::SectionView => self.section_view(session, command),
            CommandId::DetailView => self.detail_view(session, command),
            CommandId::DrawNote => self.draw_note(session, command),
            CommandId::Balloon => self.draw_balloon(session, command),
            CommandId::BalloonStack => self.draw_balloon_stack(session, command),
            CommandId::DatumFeature => self.draw_datum_feature(session, command),
            CommandId::GeomTol => self.draw_geom_tol(session, command),
            CommandId::SurfaceFinish => self.draw_surface_finish(session, command),
            CommandId::HoleCallout => self.draw_hole_callout(session, command),
            CommandId::BomSet => self.bom_set(session, command),
            CommandId::BomDelete => self.bom_delete(session, command),
            CommandId::BomClear => self.bom_clear(session, command),
            CommandId::BomRenumber => self.bom_renumber(session, command),
            CommandId::BomInsert => self.bom_insert(session, command),
            CommandId::BomCopy => self.bom_copy(session, command),
            CommandId::BomMoveUp => self.bom_move(session, command, true),
            CommandId::BomMoveDown => self.bom_move(session, command, false),
            CommandId::BomSort => self.bom_sort(session, command),
            CommandId::BomTemplate => self.bom_template(session, command),
            CommandId::BomColumn => self.bom_column(session, command),
            CommandId::BomRollup => self.bom_rollup(session, command),
            CommandId::StructuralMember => self.structural_member(session, command),
            CommandId::EndCap => self.end_cap(session, command),
            CommandId::Gusset => self.gusset(session, command),
            CommandId::WeldBead => self.weld_bead(session, command),
            CommandId::WeldProfile => self.weld_profile(session, command),
            CommandId::BomDerived => self.bom_derived(session, command),
            CommandId::EndTrim => self.end_trim(session, command),
            CommandId::WeldSymbol => self.weld_symbol(session, command),
            CommandId::BomTemplateSave
            | CommandId::BomTemplateApply
            | CommandId::BomTemplateDelete => self.bom_template_preset(session, command),
            CommandId::DefineBlock => self.define_block(session, command),
            CommandId::DimLinear => self.dim_linear(session, command),
            CommandId::DimAligned => self.dim_aligned(session, command),
            CommandId::DimRotated => self.dim_rotated(session, command),
            CommandId::DimSpace => self.dim_space(session, command),
            // The 2026-11-07 dimension-editing batch.
            CommandId::DimTextEdit => self.dim_text_edit(session, command),
            CommandId::DimEdit => self.dim_edit(session, command),
            CommandId::DimOverride => self.dim_override(session, command),
            CommandId::QDim => self.qdim(session, command),
            CommandId::DimJogLine => self.dim_jogline(command),
            CommandId::DimBreak => self.dim_break(command),
            CommandId::DimRadius => self.dim_radius(session, command),
            CommandId::DimDiameter => self.dim_diameter(session, command),
            CommandId::DimCenter => self.dim_center(session, command),
            CommandId::DimAngular => self.dim_angular(session, command),
            CommandId::DimOrdinate => self.dim_ordinate(session, command),
            CommandId::DimBaseline => self.dim_baseline(session, command),
            CommandId::DimContinue => self.dim_continue(session, command),
            CommandId::Hatch => self.create_hatch(session, command),
            CommandId::HatchPoint => self.create_hatch_point(session, command),
            CommandId::Boundary => self.create_boundary(session, command),
            CommandId::HatchGenerateBoundary => self.hatch_generate_boundary(session, command),
            CommandId::HatchToBack => self.hatch_to_back(session, command),
            CommandId::Gradient => self.create_gradient(session, command),
            CommandId::HatchEdit => self.hatch_edit(session, command),
            CommandId::MoveEntities => self.move_entities(command),
            CommandId::MoveArray => self.move_array(session, command),
            CommandId::TrimEntity => self.trim_entity(command),
            CommandId::ExtendEntity => self.extend_entity(command),
            CommandId::Break => self.break_curve(command),
            CommandId::Divide => self.divide_curve(session, command),
            CommandId::MeasurePoints => self.measure_points(session, command),
            CommandId::Lengthen => self.lengthen_curve(session, command),
            CommandId::ScaleText => self.scale_text(session, command),
            CommandId::Torient => self.torient(session, command),
            CommandId::TCase => self.tcase(session, command),
            CommandId::Txt2MText => self.txt2mtext(session, command),
            CommandId::TextToFront => self.text_to_front(session, command),
            // The 2026-11-07 2D text batch.
            CommandId::JustifyText => self.justify_text(session, command),
            CommandId::TextScale => self.text_scale(session, command),
            CommandId::TextAlignEdges => self.text_align(session, command),
            CommandId::TextCount => self.text_count(session, command),
            CommandId::TextCircle => self.text_circle(session, command),
            CommandId::TextMask => self.text_mask(session, command),
            CommandId::TextUnmask => self.text_unmask(session, command),
            CommandId::ChamferLines => self.chamfer_lines(session, command),
            CommandId::FilletLines => self.fillet_lines(session, command),
            CommandId::ChamferPolyline => self.chamfer_polyline(session, command),
            CommandId::FilletPolyline => self.fillet_polyline(session, command),
            CommandId::RevisionCloud => self.revision_cloud(session, command),
            CommandId::Pedit => self.pedit(session, command),
            CommandId::Reverse => self.reverse_entities(session, command),
            CommandId::Oops => self.oops_restore(session, command),
            CommandId::Overkill => self.overkill(session, command),
            CommandId::BreakAtPoint => self.break_at_point(command),
            CommandId::ArrayRectangular => self.array_rect(session, command),
            CommandId::ArrayPolar => self.array_polar(session, command),
            CommandId::ArrayPath => self.array_path(session, command),
            CommandId::AlignEntities => self.align_entities(session, command),
            CommandId::StretchEntities => self.stretch_entities(session, command),
            CommandId::EraseEntities => self.erase_entities(session, command),
            CommandId::Join => self.join_entities(session, command),
            CommandId::ExplodeEntities => self.explode_entities(session, command),
            CommandId::CopyEntities => self.copy_entities(command),
            CommandId::RotateEntities => self.rotate_entities(command),
            CommandId::ScaleEntities => self.scale_entities(command),
            CommandId::ScaleAxes => self.scale_axes(session, command),
            CommandId::MirrorEntities => self.mirror_entities(command),
            CommandId::CopyToClipboard => self.copy_to_clipboard(session, command),
            CommandId::CutToClipboard => self.cut_to_clipboard(session, command),
            CommandId::PasteFromClipboard => self.paste_from_clipboard(session, command),
            CommandId::CopyToClipboardBase => self.copy_to_clipboard_base(session, command),
            CommandId::CutToClipboardBase => self.cut_to_clipboard_base(session, command),
            CommandId::PasteOriginalCoordinates => {
                self.paste_original_coordinates(session, command)
            }
            CommandId::PasteBlock => self.paste_block(session, command),
            CommandId::OffsetEntity => self.offset_entity(command),
            // The 2026-11-07 draw/modify batch.
            CommandId::Donut => self.donut(session, command),
            CommandId::Slot => self.slot(session, command),
            CommandId::SketchFillet => self.sketch_fillet(session, command),
            CommandId::SketchChamfer => self.sketch_chamfer(session, command),
            CommandId::Solid => self.solid(session, command),
            CommandId::Helix => self.helix(session, command),
            CommandId::Mline => self.mline(session, command),
            CommandId::MlStyle => self.mlstyle(session, command),
            CommandId::Trex => self.trex(session, command),
            CommandId::Extrim => self.extrim(session, command),
            CommandId::Mpedit => self.mpedit(session, command),
            CommandId::DrawOrder => self.draw_order(session, command),
            CommandId::SetActiveLayer => self.set_active_layer(session, command),
            CommandId::SetEntityProperty => self.set_entity_property(session, command),
            CommandId::Param => self.param_command(session, command),
            CommandId::MatchProp => self.match_prop(session, command),
            CommandId::GripStretch => self.grip_stretch(command),
            _ => Err(CadError::InvalidInput(
                "not a drawing/edit command".to_string(),
            )),
        }
    }

    /// Set the session's active drawing layer (session state only).
    ///
    /// The layer need not exist yet: the *create* commands are the point where a
    /// missing layer becomes an explicit `InvalidInput`, so a UI may set a
    /// preference before the table is fully known. This command performs no
    /// database write and records no history.
    ///
    /// # A locked, frozen or off layer cannot be made current
    ///
    /// One rule, one site: [`Self::ensure_layer_can_be_current`], consulted before
    /// the session is touched. The refusal travels the ordinary command error path
    /// with a stable reason code and a sentence naming the layer:
    ///
    /// * `layer.current_locked` — a locked layer is **read-only** in this build:
    ///   every entity write on it is already refused by `cad_db::drawing::lock`
    ///   (`layer.locked`), so a locked current layer could never receive the
    ///   geometry this session setting exists to place. (This closes the explicit
    ///   gap that module's docs recorded.)
    /// * `layer.current_frozen` — a frozen layer is invisible
    ///   (`Layer::visible == !(off || frozen)`), while the shared create funnel
    ///   does **not** look at visibility, so a frozen current layer would happily
    ///   store geometry the user can neither see nor pick;
    /// * `layer.current_off` — the same invisible-geometry argument applies to an
    ///   off layer. AutoCAD lets an off layer be current (it does not turn it on
    ///   either), but this build has no "turn it on" side effect and no visibility
    ///   check on creation, so copying that would silently hide what the user just
    ///   drew. **This is this build's documented rule, not a claim about
    ///   AutoCAD.**
    ///
    /// The flags are checked locked → frozen → off, so a layer carrying several of
    /// them always reports the same first reason. A refusal changes **nothing**:
    /// no session write, no revision bump, no history entry. Layer-table writes
    /// stay allowed: a layer can still be locked, frozen or turned off while it is
    /// **not** current, and the success path (session-only, one
    /// `drawing.active_layer` diagnostic) is unchanged.
    ///
    /// # The complementary half
    ///
    /// The mirror-image hole — *turning the current layer off or freezing it after
    /// it became current* — is closed by
    /// `app_drawing::layer_edit`'s `ensure_current_layer_stays_visible`
    /// (`layer.current_off` / `layer.current_frozen`), so the two refusals together
    /// mean the current layer is never invisible: not on the way in, and not
    /// afterwards. Locking the current layer stays allowed there (locking is a
    /// write permission, not visibility) and so is clearing those flags.
    pub(crate) fn set_active_layer(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ActiveLayer(layer) = command.payload else {
            return Err(CadError::InvalidInput(
                "SetActiveLayer needs an ActiveLayer(LayerId) payload".into(),
            ));
        };
        self.ensure_layer_can_be_current(command.document, layer)?;
        session.active_layer = layer;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.active_layer".into(),
                message: format!("活动图层：{}", layer.0),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// The one current-layer rule: refuse a **locked**, **frozen** or **off**
    /// layer as the session's active layer.
    ///
    /// Reads the drawing's own stored attributes
    /// ([`DrawingDatabase::layer_attributes`], `Default` — on, thawed, unlocked —
    /// for a layer with no attribute row) and names the layer row in the refusal.
    /// A layer id with no row at all therefore resolves to `Default` and is
    /// allowed, which is the pre-existing "the layer need not exist yet"
    /// allowance: the *create* funnel is what reports the missing layer.
    ///
    /// Nothing is resolved here: the panel and the layer-table commands own the
    /// exact-then-unique-case-insensitive name resolver (`resolve_layer` in
    /// `app_drawing::layer_edit` / `cad_ui_core`'s session equivalent), and this
    /// rule only ever sees their [`LayerId`] output, so there is no second
    /// resolution and no second rule.
    ///
    /// A document that is not open has no layer table to consult, so nothing is
    /// refused here; the panel session refuses that case with
    /// `layer.no_document` before it dispatches.
    pub(crate) fn ensure_layer_can_be_current(
        &self,
        document: DocumentId,
        layer: LayerId,
    ) -> CadResult<()> {
        let Some(document) = self.workspace.documents.get(&document) else {
            return Ok(());
        };
        let drawing = document.drawing.as_ref();
        let attributes = drawing.layer_attributes(layer);
        let (code, state, remedy) = if attributes.locked {
            (
                "layer.current_locked",
                "is locked",
                "unlock it before making it the current layer",
            )
        } else if attributes.frozen {
            (
                "layer.current_frozen",
                "is frozen",
                "thaw it before making it the current layer",
            )
        } else if attributes.off {
            (
                "layer.current_off",
                "is off",
                "turn it on before making it the current layer",
            )
        } else {
            return Ok(());
        };
        let name = drawing
            .layer(layer)
            .map(|row| row.name.as_str())
            .unwrap_or("<unknown>");
        Err(CadError::InvalidInput(format!(
            "{code}: layer '{name}' ({}) {state}; {remedy}",
            layer.0
        )))
    }

    /// Insert a LINE into model space on the session's active layer.
    ///
    /// Accepts either `Points([start, end])` (the UI path) or a fully formed
    /// `Geometry(SemanticGeometry::Line { .. })` (the programmatic path). The
    /// geometry is validated by the database before it is committed, so a
    /// non-finite or degenerate line is refused with no state change.
    pub(crate) fn create_line(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        // A LINE capture longer than one segment (or closed back to its first
        // point) travels on this same command as `Points([p0, p1, ...])`; the
        // chain path creates one LINE entity per consecutive pair.
        if matches!(&command.payload, CommandPayload::Points(points) if points.len() > 2) {
            return self.create_line_chain(session, command);
        }
        let geometry = match &command.payload {
            CommandPayload::Points(points) => {
                let start = *points.first().ok_or_else(|| {
                    CadError::InvalidInput("CreateLine needs a start point".into())
                })?;
                let end = *points.get(1).ok_or_else(|| {
                    CadError::InvalidInput("CreateLine needs an end point".into())
                })?;
                SemanticGeometry::Line { start, end }
            }
            CommandPayload::Geometry(geometry) => match geometry.as_ref() {
                SemanticGeometry::Line { start, end } => SemanticGeometry::Line {
                    start: *start,
                    end: *end,
                },
                other => {
                    return Err(CadError::InvalidInput(format!(
                        "CreateLine needs a Line geometry, got {}",
                        geometry_kind(other)
                    )));
                }
            },
            _ => {
                return Err(CadError::InvalidInput(
                    "CreateLine needs a Points([start, end]) or Geometry payload".into(),
                ));
            }
        };
        let mut outcome = self.commit_new_entity(session, command, geometry, "create line")?;
        // Concept-domain SketchUp behaviour: an edge drawn across a mesh face
        // splits that face into two source faces. The split is its own
        // transaction (undo removes the split before the line) and the line row
        // stays drawn; every other domain keeps the plain LINE.
        if let Some(object) = outcome.objects.first() {
            let line = self
                .workspace
                .documents
                .get(&command.document)
                .and_then(|document| document.drawing.entity(EntityId(object.0)))
                .and_then(|entity| match &entity.geometry {
                    SemanticGeometry::Line { start, end } => Some((*start, *end)),
                    _ => None,
                });
            if let Some((start, end)) = line {
                let line_id = EntityId(object.0);
                // Sticky topology first: crossed LINE halves and mesh feature
                // edges split at the intersection, so the face pass below sees
                // the new boundary vertices.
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
                // A line that did not split a body or a crossed edge may still
                // close a coplanar LINE loop; that loop becomes one open face
                // row. The behaviours never stack on one line.
                if !sticky_done && !split_done {
                    if let Some(face) = self.create_face_for_line(session, command, line_id)? {
                        outcome.diagnostics.extend(face.diagnostics);
                    }
                }
            }
        }
        Ok(outcome)
    }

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
