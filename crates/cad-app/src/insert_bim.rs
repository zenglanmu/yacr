impl Application {
    /// Insert an architecture element's rows in one revision and one undo step.
    ///
    /// Geometry and BIM identity commit together: the undo record carries both
    /// the entity patches and the paired `bim` patches, so undoing a `WALL`
    /// removes the body and its BIM block, and redo restores both.
    pub(crate) fn insert_with_bim(
        &mut self,
        session: &SessionState,
        command: &Command,
        entries: Vec<ArchitectureEntry>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        if entries.is_empty() {
            return Err(invalid(
                "arch.empty",
                format!("{label} has nothing to insert"),
            ));
        }
        let document_id = command.document;
        let layer = session.active_layer;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();
        if candidate.layer(layer).is_none() {
            return Err(invalid(
                "arch.layer_missing",
                format!("the active layer {} does not exist", layer.0),
            ));
        }
        let base_order = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let mut entities: Vec<DbEntity> = Vec::with_capacity(entries.len());
        let mut elements: Vec<Option<BimElement>> = Vec::with_capacity(entries.len());
        for (index, entry) in entries.into_iter().enumerate() {
            let id = candidate.allocate_entity_id();
            let type_key = entry
                .type_key
                .map(str::to_string)
                .unwrap_or_else(|| crate::app_drawing::class_name(&entry.geometry).to_string());
            entities.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(id.0),
                    type_key,
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer,
                space: SpaceId::Model,
                geometry: entry.geometry,
                draw_order: base_order + index as i64,
            });
            elements.push(entry.element);
        }
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let bim_changes: Vec<(EntityId, Option<BimElement>)> = entities
            .iter()
            .zip(elements.iter())
            .filter_map(|(entity, element)| {
                element
                    .as_ref()
                    .map(|element| (entity.id, Some(element.clone())))
            })
            .collect();
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            label,
            transaction,
            entity_changes,
            &bim_changes,
        )?;
        // Read the committed rows back for the undo record.
        let patches: Vec<cad_history::DrawingPatch> = entities
            .iter()
            .map(|entity| {
                let stored = candidate
                    .entity(entity.id)
                    .cloned()
                    .unwrap_or_else(|| entity.clone());
                drawing_patch(entity.id, None, Some(stored))
            })
            .collect();
        let bim_patches: Vec<BimPatch> = bim_changes
            .iter()
            .map(|(id, element)| BimPatch {
                id: *id,
                before: None,
                after: element.clone(),
            })
            .collect();
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            bim_patches,
        )?;
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: entities.first().map(|entity| ObjectId(entity.id.0)),
                code: "arch.created".into(),
                message: format!("{label}: inserted {} element(s)", entities.len()),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// The two endpoints of the one selected model-space LINE.
    ///
    /// The pre-selection commands (`WALL`/`GRIDLINE` with no payload) read the
    /// baseline the user already drew; anything other than exactly one LINE is a
    /// named refusal, never an inferred direction.
    pub(crate) fn selected_baseline(
        &self,
        session: &SessionState,
        marker: &str,
    ) -> CadResult<(Point3, Point3)> {
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                &format!("{marker}.selection"),
                format!(
                    "select exactly one LINE as the baseline; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let entity = self
            .drawing(refs[0].document)?
            .entity(refs[0].entity)
            .ok_or_else(|| {
                invalid(
                    &format!("{marker}.selection"),
                    format!("entity {} no longer exists", refs[0].entity.0),
                )
            })?;
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => Ok((*start, *end)),
            other => Err(invalid(
                &format!("{marker}.baseline"),
                format!(
                    "the baseline must be a LINE, got {}",
                    crate::app_drawing::class_name(other)
                ),
            )),
        }
    }

    /// Extrude one closed profile through the injected exact-solid modeler.
    fn exact_solid(
        &self,
        session: &SessionState,
        command: &Command,
        curves: &[BrepCurve],
        direction: Point3,
        distance: f64,
        marker: &str,
    ) -> CadResult<cad_domain::Body3d> {
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(format!(
                "{marker}.kernel_busy: a solid boolean is running; wait for it to settle"
            )));
        }
        if !(distance.is_finite() && distance > 0.0 && distance <= MAX_EXTRUDE_DISTANCE) {
            return Err(invalid(
                marker,
                format!("the extrusion distance {distance} is outside (0, {MAX_EXTRUDE_DISTANCE}]"),
            ));
        }
        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::ExtrudeProfile {
                profile: curves,
                direction,
                distance,
            },
        };
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;
        let brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(format!(
                    "{marker}.unexpected_mass: the modeler answered an extrusion with mass \
                     properties"
                )))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };
        crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())
    }

    /// `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`.
    pub(crate) fn build_wall(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        // The bare form is the ribbon/pre-selection path: one selected LINE is
        // the baseline and the declared default thickness/height are used. The
        // typed form is the exact one, so a caller that needs other dimensions
        // spells them instead of editing an invisible default.
        // The typed form has no z field: its baseline is the work plane. That is
        // what makes `WALL x1 y1 x2 y2 ...` usable inside an opened source plan,
        // where the work plane is the level's own plane. A caller that sets a
        // non-zero z explicitly keeps it.
        let work_plane_z = self
            .workspace
            .viewports
            .get(&command.viewport)
            .map_or(0.0, |viewport| viewport.work_plane.origin.z);
        let input =
            match &command.payload {
                CommandPayload::Architecture(ArchCommand::Wall(input)) => {
                    let mut input = input.clone();
                    if input.start.z == 0.0 && input.end.z == 0.0 {
                        input.start.z = work_plane_z;
                        input.end.z = work_plane_z;
                    }
                    input
                }
                CommandPayload::None => {
                    let refs = session.selection.refs();
                    if refs.is_empty() {
                        // No preselected baseline: start the same two-point capture
                        // LINE uses and let the user place the wall. The capture is
                        // recorded as `WALL`, so its confirmed line is projected to
                        // `DrawIntent::Wall`; a carrier without an exact-solid
                        // modeler is refused before the capture starts instead of
                        // letting the user pick two points into a dead end.
                        if !self.has_solid_modeler() {
                            return Err(CadError::Unsupported(
                                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
                            ));
                        }
                        session.begin_wall_capture()?;
                        return Ok(CommandOutcome {
                            objects: Vec::new(),
                            changes: None,
                            diagnostics: vec![Diagnostic {
                                object: None,
                                code: "wall.tool.started".into(),
                                message: "WALL: pick the wall baseline start and end points".into(),
                            }],
                            measurement: None,
                            point_report: None,
                        });
                    }
                    let (start, end) = self.selected_baseline(session, "wall")?;
                    default_wall_input(start, end)
                }
                _ => return Err(invalid(
                    "wall.payload",
                    "WALL takes <x1> <y1> <x2> <y2> <thickness> <height> [name] or a selected LINE",
                )),
            };
        for (label, point) in [("start", input.start), ("end", input.end)] {
            if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
                return Err(invalid(
                    "wall.point",
                    format!("the {label} point is not finite"),
                ));
            }
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let length = (dx * dx + dy * dy).sqrt();
        validate_length("wall.length", "the wall length", length)?;
        let thickness = validate_length("wall.thickness", "the wall thickness", input.thickness)?;
        let height = validate_length("wall.height", "the wall height", input.height)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("wall.name", name)?,
            None => auto_name(drawing, "wall", "Wall"),
        };
        let z = input.start.z;
        if !(z.is_finite() && z.abs() <= MAX_ELEMENT_EXTENT) {
            return Err(invalid(
                "wall.point",
                "the wall base elevation is out of range",
            ));
        }
        let curves = wall_footprint(input.start, input.end, thickness);
        let body = self.exact_solid(
            session,
            command,
            &curves,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            height,
            "wall",
        )?;
        let area = length * height;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Thickness", thickness),
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * thickness),
                    real_property("BaseOffset", z),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "wall"),
                    text_property("Name", &name),
                    real_property("StartX", input.start.x),
                    real_property("StartY", input.start.y),
                    real_property("EndX", input.end.x),
                    real_property("EndY", input.end.y),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, z) {
            psets.push(level);
        }
        let element = native_element("wall", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "wall",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "wall.created".into(),
            message: format!(
                "WALL: created `{name}` ({length} long, {thickness} thick, {height} high) with \
                 its BIM identity"
            ),
        }];
        Ok(outcome)
    }

    /// `LEVEL <elevation> [name]`: a named horizontal datum at `z = elevation`.
    pub(crate) fn build_level(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Level(input)) => input.clone(),
            // The bare form uses the session `ELEV` token (the same value new
            // geometry is created at), so the ribbon can place a level without a
            // second elevation input.
            CommandPayload::None => LevelInput {
                elevation: session.drafting_extras.elev(),
                name: None,
            },
            _ => {
                return Err(invalid(
                    "level.payload",
                    "LEVEL takes <elevation> [name] or no payload (session ELEV)",
                ))
            }
        };
        if !(input.elevation.is_finite() && input.elevation.abs() <= MAX_ELEMENT_EXTENT) {
            return Err(invalid(
                "level.elevation",
                "the elevation must be finite and within ±1000000",
            ));
        }
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("level.name", name)?,
            None => auto_name(drawing, "level", "Level"),
        };
        let z = input.elevation;
        // A 100-unit datum line through the origin, with its name at the end.
        let start = Point3 {
            x: -50.0,
            y: 0.0,
            z,
        };
        let end = Point3 { x: 50.0, y: 0.0, z };
        let element = native_element(
            "level",
            &name,
            vec![pset(
                "Level Data",
                vec![
                    real_property("Elevation", z),
                    text_property("Name", &name),
                    text_property("Category", "level"),
                ],
            )],
        );
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![
                ArchitectureEntry::new(SemanticGeometry::Line { start, end }).with_element(element),
                text_entry(Point3 { x: 52.0, y: 0.0, z }, format!("{name} @ {z}"), 2.5),
            ],
            "level",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "level.created".into(),
            message: format!("LEVEL: created `{name}` at elevation {z}"),
        }];
        Ok(outcome)
    }
}
