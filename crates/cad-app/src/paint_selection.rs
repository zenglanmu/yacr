impl Application {
    /// `PAINT <name>`: assign one material to the current selection.
    pub(crate) fn paint_selection(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::PaintMaterial(name) = &command.payload else {
            return Err(invalid(
                "paint.requires_material",
                "PAINT takes the host-parsed material name (`PAINT <name>`)",
            ));
        };
        let name = name.trim();
        if name.is_empty() {
            return Err(invalid(
                "paint.requires_material",
                "PAINT needs a material name",
            ));
        }
        if name.chars().count() > cad_domain::material::MAX_MATERIAL_NAME_CHARS {
            return Err(invalid(
                "paint.requires_material",
                format!(
                    "`{name}` is longer than {} characters",
                    cad_domain::material::MAX_MATERIAL_NAME_CHARS
                ),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "paint.selection_required",
                "PAINT applies to the current selection; select at least one object",
            ));
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| invalid("paint.selection_changed", "document not open"))?;
        let drawing = document.drawing.as_ref();
        let painting = drawing.materials().clone();
        let before = painting.clone();

        // Resolve the material: the document row wins, then the built-in
        // palette. A built-in is copied into the document on first use so the
        // archive only stores what the drawing actually paints with.
        let mut next: MaterialDocument = painting;
        let seq = match next.resolve(name) {
            Some(row) => row.seq,
            None => {
                let (builtin_name, color, transparency) =
                    builtin_material(name).ok_or_else(|| {
                        invalid(
                            "paint.unknown_material",
                            format!(
                            "`{name}` is neither a document material nor a built-in palette name \
                             ({})",
                            builtin_names()
                        ),
                        )
                    })?;
                next.ensure(builtin_name, color, transparency)
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?
            }
        };
        let material = next
            .get(seq)
            .cloned()
            .expect("the row was just resolved or created");

        let mut whole = std::collections::BTreeSet::new();
        let mut faces = std::collections::BTreeSet::new();
        for reference in &refs {
            if !reference.instance.0.is_empty() {
                return Err(invalid(
                    "paint.not_addressable",
                    "PAINT reads whole top-level entities and their mesh faces, never a block \
                     member",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "paint.selection_changed",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if matches!(entity.geometry, SemanticGeometry::Insert { .. }) {
                return Err(invalid(
                    "paint.insert_not_paintable",
                    format!(
                        "entity {} is a block reference; paint its members (an INSERT cascade is \
                         not modelled)",
                        reference.entity.0
                    ),
                ));
            }
            match &reference.sub_element {
                None => {
                    if faces.contains(&reference.entity) {
                        return Err(invalid(
                            "paint.mixed_targets",
                            format!(
                                "entity {} is selected both whole and by face; paint one or the \
                                 other",
                                reference.entity.0
                            ),
                        ));
                    }
                    whole.insert(reference.entity);
                    if next.assign(reference.entity, seq).is_err() {
                        return Err(invalid(
                            markers::MATERIAL_UNKNOWN,
                            format!("material {} disappeared while painting", seq.0),
                        ));
                    }
                }
                Some(sub) => {
                    if whole.contains(&reference.entity) {
                        return Err(invalid(
                            "paint.mixed_targets",
                            format!(
                                "entity {} is selected both whole and by face; paint one or the \
                                 other",
                                reference.entity.0
                            ),
                        ));
                    }
                    let keys = mesh_face_sources(entity).ok_or_else(|| {
                        invalid(
                            "paint.face_not_paintable",
                            format!(
                                "entity {} is not a mesh with face identities; a face paint needs \
                                 `Mesh.face_sources`",
                                reference.entity.0
                            ),
                        )
                    })?;
                    if !keys
                        .iter()
                        .flatten()
                        .any(|key| key.source_key == sub.source_key)
                    {
                        return Err(invalid(
                            "paint.face_unknown",
                            format!(
                                "face `{}` is not in entity {}'s current face set (a mesh edit may \
                                 have removed it)",
                                sub.source_key, reference.entity.0
                            ),
                        ));
                    }
                    if next
                        .assign_face(reference.entity, &sub.source_key, seq)
                        .is_err()
                    {
                        return Err(invalid(
                            markers::MATERIAL_UNKNOWN,
                            format!("material {} disappeared while painting", seq.0),
                        ));
                    }
                    faces.insert(reference.entity);
                }
            }
        }
        let painted = whole.len() + refs.iter().filter(|r| r.sub_element.is_some()).count();
        if next == before {
            return Err(invalid(
                "paint.no_change",
                format!(
                    "every selected object already wears `{}`; nothing was written",
                    material.name
                ),
            ));
        }
        if next.len() > MATERIAL_CAP {
            return Err(invalid(
                markers::MATERIAL_CAP_EXCEEDED,
                format!("the material table holds at most {MATERIAL_CAP} rows"),
            ));
        }

        let label = format!("PAINT {}", material.name);
        let transaction = crate::app_drawing::next_transaction_id();
        let patch = cad_db::MaterialPatch {
            before: before.clone(),
            after: next.clone(),
        };
        {
            let document = self
                .workspace
                .documents
                .get_mut(&command.document)
                .ok_or_else(|| invalid("paint.selection_changed", "document not open"))?;
            let changes = std::sync::Arc::make_mut(&mut document.drawing).apply_material_document(
                next.clone(),
                transaction,
                &label,
            )?;
            debug_assert!(changes.scope.tables.contains(&cad_db::TableKind::Materials));
        }
        let record = DrawingUndoRecord::entity_only(transaction, label.clone(), Vec::new());
        if let Err(error) = self
            .history
            .entry(command.document)
            .or_default()
            .record_drawing_with_materials(record, vec![patch.clone()])
        {
            // The table write already landed; a refused history record must not
            // leave a paint the user cannot undo.
            let document = self
                .workspace
                .documents
                .get_mut(&command.document)
                .ok_or_else(|| invalid("paint.selection_changed", "document not open"))?;
            std::sync::Arc::make_mut(&mut document.drawing).apply_material_document(
                before,
                crate::app_drawing::next_transaction_id(),
                "PAINT rollback",
            )?;
            return Err(error);
        }
        let look = material.look();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "paint.applied".into(),
                message: format!(
                    "PAINT: `{}` ({}) on {painted} target(s): {} object(s), {} face(s)",
                    material.name,
                    color_hex(look.color),
                    whole.len(),
                    faces.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `MATERIAL <name> RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE|NEW|COPY`:
    /// edit or create one table row.
    ///
    /// One whole-table `tables/materials.json` write/revision/undo step. Rename
    /// keeps the sequence, so assignments follow; delete drops the row and every
    /// entity/face assignment to it. A `TEXTURE <key>` names one entry of the
    /// open document's texture library (`material.texture_unknown` when it does
    /// not). `NEW <r> <g> <b> [<transparency>]` adds a fresh row (never the
    /// `ensure` "reuse an existing name" path: a duplicate is refused with
    /// `material.duplicate_name`, and the table cap with
    /// `material.cap_exceeded`). `COPY <new>` copies the addressed document row
    /// (colour, transparency, texture) — or a built-in palette entry when no
    /// document row has that name — into a fresh, unassigned row named `<new>`.
    /// Refusals: `material.unknown`, `material.duplicate_name`,
    /// `material.cap_exceeded`, `material.texture_unknown`, `material.no_change`,
    /// the domain's name/transparency/texture rules and the command layer's
    /// Work-only gate.
    pub(crate) fn edit_material(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::Material(edit) = &command.payload else {
            return Err(invalid(
                "material.payload",
                "MATERIAL needs <name> RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE|NEW <r> <g> <b> \
                 [<transparency>]|COPY <new>",
            ));
        };
        let before = self.drawing(command.document)?.materials().clone();
        let mut next = before.clone();
        let (subject, label) = match edit {
            MaterialCommand::Rename { name, new_name } => {
                let row = next.resolve(name).cloned().ok_or_else(|| {
                    invalid("material.unknown", format!("no material named `{name}`"))
                })?;
                next.rename(row.seq, new_name)
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                (
                    new_name.to_string(),
                    format!("MATERIAL RENAME {} -> {}", row.name, new_name),
                )
            }
            MaterialCommand::Color { name, color } => {
                let row = next.resolve(name).cloned().ok_or_else(|| {
                    invalid("material.unknown", format!("no material named `{name}`"))
                })?;
                next.set_color(row.seq, *color)
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                (
                    row.name.clone(),
                    format!("MATERIAL COLOR {} {}", row.name, color_hex(*color)),
                )
            }
            MaterialCommand::Transparency { name, transparency } => {
                let row = next.resolve(name).cloned().ok_or_else(|| {
                    invalid("material.unknown", format!("no material named `{name}`"))
                })?;
                next.set_transparency(row.seq, *transparency)
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                (
                    row.name.clone(),
                    format!("MATERIAL TRANSPARENCY {} {}", row.name, transparency),
                )
            }
            MaterialCommand::Texture { name, texture } => {
                let row = next.resolve(name).cloned().ok_or_else(|| {
                    invalid("material.unknown", format!("no material named `{name}`"))
                })?;
                if let Some(key) = texture {
                    let present = self
                        .drawing(command.document)?
                        .textures()
                        .any(|(existing, _)| existing == key.as_str());
                    if !present {
                        return Err(invalid(
                            MATERIAL_TEXTURE_UNKNOWN,
                            format!(
                                "texture `{key}` is not in this document's texture library; \
                                 only keys the open drawing carries can be assigned"
                            ),
                        ));
                    }
                }
                next.set_texture(row.seq, texture.clone())
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                (
                    row.name.clone(),
                    format!(
                        "MATERIAL TEXTURE {} {}",
                        row.name,
                        texture.as_deref().unwrap_or("NONE")
                    ),
                )
            }
            MaterialCommand::Delete { name } => {
                let row = next.resolve(name).cloned().ok_or_else(|| {
                    invalid("material.unknown", format!("no material named `{name}`"))
                })?;
                next.remove(row.seq);
                (row.name.clone(), format!("MATERIAL DELETE {}", row.name))
            }
            MaterialCommand::New {
                name,
                color,
                transparency,
            } => {
                if next.resolve(name).is_some() {
                    return Err(invalid(
                        markers::MATERIAL_DUPLICATE_NAME,
                        format!(
                            "a material named `{name}` already exists; MATERIAL NEW never \
                             reuses an existing row"
                        ),
                    ));
                }
                if next.len() >= MATERIAL_CAP {
                    return Err(invalid(
                        markers::MATERIAL_CAP_EXCEEDED,
                        format!(
                            "`{name}` would be material {}, but the table holds at most \
                             {MATERIAL_CAP} rows",
                            next.len() + 1
                        ),
                    ));
                }
                let seq = next
                    .ensure(name, *color, *transparency)
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                let row = next.get(seq).cloned().ok_or_else(|| {
                    invalid(
                        markers::MATERIAL_UNKNOWN,
                        format!("material {} disappeared while creating", seq.0),
                    )
                })?;
                (row.name.clone(), format!("MATERIAL NEW {}", row.name))
            }
            MaterialCommand::Copy { name, new_name } => {
                let (color, transparency, texture) = match next.resolve(name) {
                    Some(row) => (row.color, row.transparency, row.texture.clone()),
                    None => match builtin_material(name) {
                        Some((_, color, transparency)) => (color, transparency, None),
                        None => {
                            return Err(invalid(
                                "material.unknown",
                                format!("no document material or built-in named `{name}` to copy"),
                            ))
                        }
                    },
                };
                if next.resolve(new_name).is_some() {
                    return Err(invalid(
                        markers::MATERIAL_DUPLICATE_NAME,
                        format!(
                            "a material named `{new_name}` already exists; MATERIAL COPY never \
                             reuses an existing row"
                        ),
                    ));
                }
                if next.len() >= MATERIAL_CAP {
                    return Err(invalid(
                        markers::MATERIAL_CAP_EXCEEDED,
                        format!(
                            "`{new_name}` would be material {}, but the table holds at most \
                             {MATERIAL_CAP} rows",
                            next.len() + 1
                        ),
                    ));
                }
                let seq = next
                    .ensure(new_name, color, transparency)
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                if let Some(key) = texture {
                    next.set_texture(seq, Some(key))
                        .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                }
                let row = next.get(seq).cloned().ok_or_else(|| {
                    invalid(
                        markers::MATERIAL_UNKNOWN,
                        format!("material {} disappeared while copying", seq.0),
                    )
                })?;
                (
                    row.name.clone(),
                    format!("MATERIAL COPY {} -> {}", name.trim(), row.name),
                )
            }
        };
        if next == before {
            return Err(invalid(
                "material.no_change",
                format!("MATERIAL: `{subject}` already has that value; nothing was written"),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let patch = cad_db::MaterialPatch {
            before: before.clone(),
            after: next.clone(),
        };
        {
            let document = self
                .workspace
                .documents
                .get_mut(&command.document)
                .ok_or_else(|| invalid("material.unknown", "document not open"))?;
            std::sync::Arc::make_mut(&mut document.drawing).apply_material_document(
                next.clone(),
                transaction,
                &label,
            )?;
        }
        let record = DrawingUndoRecord::entity_only(transaction, label.clone(), Vec::new());
        if let Err(error) = self
            .history
            .entry(command.document)
            .or_default()
            .record_drawing_with_materials(record, vec![patch])
        {
            let document = self
                .workspace
                .documents
                .get_mut(&command.document)
                .ok_or_else(|| invalid("material.unknown", "document not open"))?;
            std::sync::Arc::make_mut(&mut document.drawing).apply_material_document(
                before,
                crate::app_drawing::next_transaction_id(),
                "MATERIAL rollback",
            )?;
            return Err(error);
        }
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "material.edited".into(),
                message: format!("{label}: one material table write"),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
