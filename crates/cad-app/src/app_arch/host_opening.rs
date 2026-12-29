
impl Application {
    /// `DOOR` / `WINDOW`: cut one hosted opening into the selected wall.
    /// `OPENING`: dispatch by the selected host's BIM category (wall, floor or
    /// roof) and the payload's explicit host form.
    pub(crate) fn host_opening(
        &mut self,
        session: &SessionState,
        command: &Command,
        kind: OpeningKind,
    ) -> CadResult<CommandOutcome> {
        if kind == OpeningKind::Opening {
            return self.host_any_opening(session, command);
        }
        self.host_wall_opening(session, command, kind)
    }

    /// `OPENING`: host-category routing for the wall / floor / roof forms.
    fn host_any_opening(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "opening.selection",
                format!(
                    "select exactly one wall, floor or roof body to host the opening; {} row(s) \
                     are selected",
                    refs.len()
                ),
            ));
        }
        let host_id = refs[0].entity;
        let host_kind = self.opening_host_kind(command, host_id)?;
        match (host_kind, &command.payload) {
            (OpeningHostKind::Wall, CommandPayload::None)
            | (OpeningHostKind::Wall, CommandPayload::Architecture(ArchCommand::Opening(_))) => {
                self.host_wall_opening(session, command, OpeningKind::Opening)
            }
            (OpeningHostKind::Floor, CommandPayload::None) => {
                self.host_slab_opening(session, command, host_id, SlabOpeningHost::Floor, None)
            }
            (
                OpeningHostKind::Floor,
                CommandPayload::Architecture(ArchCommand::FloorOpening(input)),
            ) => self.host_slab_opening(
                session,
                command,
                host_id,
                SlabOpeningHost::Floor,
                Some(input),
            ),
            (OpeningHostKind::Roof, CommandPayload::None) => {
                self.host_slab_opening(session, command, host_id, SlabOpeningHost::Roof, None)
            }
            (
                OpeningHostKind::Roof,
                CommandPayload::Architecture(ArchCommand::RoofOpening(input)),
            ) => self.host_slab_opening(
                session,
                command,
                host_id,
                SlabOpeningHost::Roof,
                Some(input),
            ),
            (host_kind, _) => Err(self.opening_payload_mismatch(host_kind, &command.payload)),
        }
    }

    /// The selected `OPENING` host's BIM category, with named refusals.
    fn opening_host_kind(
        &self,
        command: &Command,
        host_id: EntityId,
    ) -> CadResult<OpeningHostKind> {
        let drawing = self.drawing(command.document)?;
        let entity = drawing.entity(host_id).ok_or_else(|| {
            invalid(
                "opening.host",
                format!("entity {} no longer exists", host_id.0),
            )
        })?;
        if !matches!(&entity.geometry, SemanticGeometry::Body3d(_)) {
            return Err(invalid(
                "opening.host",
                "the selected entity is not a 3D body",
            ));
        }
        let element = drawing.bim_element(host_id).ok_or_else(|| {
            invalid(
                "opening.host",
                "the selected body carries no BIM identity; host the opening in a wall, floor or \
                 roof",
            )
        })?;
        match element.category.as_deref() {
            Some("wall") => Ok(OpeningHostKind::Wall),
            Some("floor") => Ok(OpeningHostKind::Floor),
            Some("roof") => Ok(OpeningHostKind::Roof),
            other => Err(invalid(
                "opening.host",
                format!(
                    "the selected element is a {:?}, not a wall, floor or roof",
                    other.unwrap_or("non-BIM element")
                ),
            )),
        }
    }

    /// The named refusal when `OPENING` carries a payload for another host
    /// kind (or a non-opening payload); never reinterpreted.
    fn opening_payload_mismatch(
        &self,
        host: OpeningHostKind,
        payload: &CommandPayload,
    ) -> CadError {
        let hint = match host {
            OpeningHostKind::Wall => "use OPENING <offset> <width> <height> <sill> for a wall",
            OpeningHostKind::Floor => "use OPENING FLOOR <x> <y> <width> <depth> for a floor",
            OpeningHostKind::Roof => "use OPENING ROOF <x> <y> <width> <depth> for a roof",
        };
        let detail = match payload {
            CommandPayload::Architecture(ArchCommand::Opening(_)) => {
                format!(
                    "the wall-shaped OPENING payload needs a wall host, but the selected host is \
                     a {}; {hint}",
                    host.label()
                )
            }
            CommandPayload::Architecture(ArchCommand::FloorOpening(_)) => {
                format!(
                    "OPENING FLOOR needs a floor host, but the selected host is a {}; {hint}",
                    host.label()
                )
            }
            CommandPayload::Architecture(ArchCommand::RoofOpening(_)) => {
                format!(
                    "OPENING ROOF needs a roof host, but the selected host is a {}; {hint}",
                    host.label()
                )
            }
            _ => format!(
                "OPENING takes <offset> <width> <height> <sill>, OPENING FLOOR <x> <y> <width> \
                 <depth> or OPENING ROOF <x> <y> <width> <depth>; {hint}"
            ),
        };
        invalid("opening.payload", detail)
    }

    /// `DOOR` / `WINDOW` / wall-hosted `OPENING`: cut one opening into the wall.
    fn host_wall_opening(
        &mut self,
        session: &SessionState,
        command: &Command,
        kind: OpeningKind,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                &format!("{}.selection", kind.label()),
                format!(
                    "select exactly one wall body to host the opening; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?;
        let host = read_host(drawing, refs[0].entity, kind)?;
        let length =
            ((host.end.x - host.start.x).powi(2) + (host.end.y - host.start.y).powi(2)).sqrt();
        let input = hosted_input(kind, &command.payload);
        let (width, height, sill) = match input {
            Some(input) => (input.width, input.height, input.sill),
            None if matches!(command.payload, CommandPayload::None) => kind.defaults(),
            None => {
                return Err(invalid(
                    &format!("{}.payload", kind.label()),
                    format!(
                        "{} takes <offset> <width> <height>{}",
                        kind.label().to_ascii_uppercase(),
                        if kind.takes_sill() { " <sill>" } else { "" }
                    ),
                ))
            }
        };
        let width = validate_length(
            &format!("{}.width", kind.label()),
            "the opening width",
            width,
        )?;
        let height = validate_length(
            &format!("{}.height", kind.label()),
            "the opening height",
            height,
        )?;
        if width >= length {
            return Err(invalid(
                &format!("{}.width", kind.label()),
                format!("the opening width {width} does not fit a wall {length} long"),
            ));
        }
        if !sill.is_finite() || sill < 0.0 || sill + height > host.height + 1e-9 {
            return Err(invalid(
                &format!("{}.sill", kind.label()),
                format!(
                    "the opening spans sill {sill}..{}, outside the wall's 0..{}",
                    sill + height,
                    host.height
                ),
            ));
        }
        // The offset is measured from the wall start to the opening centre.
        let Some(offset) = (match input {
            Some(input) => Some(input.offset),
            None if matches!(command.payload, CommandPayload::None) => Some(length * 0.5),
            None => None,
        }) else {
            return Err(invalid(
                &format!("{}.payload", kind.label()),
                "the opening offset is missing",
            ));
        };
        if !offset.is_finite() || offset < width * 0.5 || offset > length - width * 0.5 {
            return Err(invalid(
                &format!("{}.offset", kind.label()),
                format!("the opening centre {offset} is outside the wall's usable 0..{length}"),
            ));
        }
        let dx = (host.end.x - host.start.x) / length;
        let dy = (host.end.y - host.start.y) / length;
        let (nx, ny) = (-dy, dx);
        let centre = Point3 {
            x: host.start.x + dx * offset,
            y: host.start.y + dy * offset,
            z: host.base + sill,
        };
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(format!(
                "{}.kernel_busy: a solid boolean is running; wait for it to settle",
                kind.label()
            )));
        }
        let Some(wall_brep) = host.body.exact_brep().cloned() else {
            return Err(invalid(
                &format!("{}.host", kind.label()),
                "the selected wall has no exact B-rep to cut",
            ));
        };
        // The cutter is a box through the full thickness (with a margin so the
        // cut is never a coincident-face boolean), spanning the opening.
        let cutter_curves = opening_footprint(
            centre,
            dx,
            dy,
            nx,
            ny,
            width * 0.5,
            host.thickness * 0.5 + OPENING_MARGIN,
        );
        let cutter = self.exact_solid(
            session,
            command,
            &cutter_curves,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            height,
            kind.label(),
        )?;
        let Some(cutter_brep) = cutter.exact_brep().cloned() else {
            return Err(CadError::Invariant(format!(
                "{}.unexpected_missing_brep: the cutter came back without exact geometry",
                kind.label()
            )));
        };
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    left: &wall_brep,
                    right: &cutter_brep,
                },
            },
            &|| false,
        )?;
        let cut_brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(format!(
                    "{}.unexpected_mass: the modeler answered a subtract with mass properties",
                    kind.label()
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
        let wall_after =
            crate::app_drawing::solids::solid_body(cut_brep, self.solid_tessellator.as_deref())?;
        // The leaf panel: a thin box in the opening, offset from the wall centre.
        // `OPENING` has no leaf, so it skips the panel body entirely and marks
        // the cut with a closed boundary outline on the wall's near face.
        let panel = if kind.has_leaf() {
            let panel_curves = opening_footprint(
                centre,
                dx,
                dy,
                nx,
                ny,
                width * 0.5 - PANEL_INSET,
                PANEL_HALF_THICKNESS,
            );
            Some(self.exact_solid(
                session,
                command,
                &panel_curves,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                height,
                kind.label(),
            )?)
        } else {
            None
        };
        let name = auto_name(drawing, kind.category(), kind.label_upper());
        let mut psets = vec![
            super::pset(
                "Opening Data",
                vec![
                    real_property("Width", width),
                    real_property("Height", height),
                    real_property("Sill", sill),
                    real_property("Offset", offset),
                    text_property("HostId", host.id.0.to_string()),
                ],
            ),
            super::pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                    text_property("Host", format!("{}", host.id.0)),
                ],
            ),
        ];
        if let Some(level) = host.level.clone() {
            psets.push(level);
        }
        let element = native_element(kind.category(), &name, psets);
        let mut candidate = drawing.clone();
        let transaction = crate::app_drawing::next_transaction_id();
        let mut wall_after_entity = host.entity.clone();
        wall_after_entity.geometry = SemanticGeometry::Body3d(Box::new(wall_after));
        let panel_id = candidate.allocate_entity_id();
        let (inserted_geometry, inserted_type_key) = match panel {
            Some(panel) => (
                SemanticGeometry::Body3d(Box::new(panel)),
                crate::app_drawing::solids::SOLID_TYPE_KEY.to_string(),
            ),
            None => {
                let marker = opening_boundary_marker(
                    centre,
                    dx,
                    dy,
                    nx,
                    ny,
                    width,
                    height,
                    -host.thickness * 0.5,
                );
                let type_key = crate::app_drawing::class_name(&marker).to_string();
                (marker, type_key)
            }
        };
        let panel_entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(panel_id.0),
                type_key: inserted_type_key,
                revision: Revision(0),
                source_handle: None,
            },
            id: panel_id,
            layer: host.entity.layer,
            space: host.entity.space.clone(),
            geometry: inserted_geometry,
            draw_order: host.entity.draw_order.saturating_add(1),
        };
        let change_set = candidate.apply_entity_changes_with_bim(
            kind.label(),
            transaction,
            vec![
                (host.id, Some(wall_after_entity.clone())),
                (panel_id, Some(panel_entity.clone())),
            ],
            &[(panel_id, Some(element.clone()))],
        )?;
        let stored_wall = candidate
            .entity(host.id)
            .cloned()
            .unwrap_or(wall_after_entity.clone());
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: kind.label().to_string(),
                patches: vec![
                    drawing_patch(host.id, Some(host.entity.clone()), Some(stored_wall)),
                    drawing_patch(panel_id, None, Some(panel_entity)),
                ],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            vec![cad_db::BimPatch {
                id: panel_id,
                before: None,
                after: Some(element),
            }],
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(host.id.0), ObjectId(panel_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(panel_id.0)),
                code: format!("{}.created", kind.label()),
                message: format!(
                    "{}: cut a {width} x {height} opening at offset {offset} into wall {} and \
                     inserted `{name}`",
                    kind.label().to_ascii_uppercase(),
                    host.id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// The BIM category of a selected `OPENING` host body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpeningHostKind {
    Wall,
    Floor,
    Roof,
}

impl OpeningHostKind {
    fn label(self) -> &'static str {
        match self {
            OpeningHostKind::Wall => "wall",
            OpeningHostKind::Floor => "floor",
            OpeningHostKind::Roof => "roof",
        }
    }
}

impl OpeningKind {
    fn label_upper(self) -> &'static str {
        match self {
            OpeningKind::Door => "Door",
            OpeningKind::Window => "Window",
            OpeningKind::Opening => "Opening",
        }
    }
}
