#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `LIST`: report every selected object's stored property data.
    pub(crate) fn list_objects(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "LIST")?;
        if session.selection.is_empty() {
            return Err(CadError::InvalidInput(
                "list.selection: select at least one object first".into(),
            ));
        }
        let drawing = document_drawing(self, command)?;
        let mut diagnostics = Vec::with_capacity(session.selection.len() + 1);
        for reference in session.selection.refs() {
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: "list.not_addressable".into(),
                    message: format!(
                        "LIST: selection ref {} is a block-instance member or sub-element and is \
                         not directly addressable; no entity data was read",
                        SelectionSet::identity_label(reference)
                    ),
                });
                continue;
            }
            let Some(entity) = drawing.entity(reference.entity) else {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: "list.not_addressable".into(),
                    message: format!(
                        "LIST: entity {} is not present in the drawing (deleted or foreign); no \
                         entity data was read",
                        reference.entity.0
                    ),
                });
                continue;
            };
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: "list.object".into(),
                message: format!(
                    "LIST id={} handle={} type={} layer={} space={} draw_order={} {}{} {}",
                    entity.id.0,
                    handle_label(entity),
                    entity.object.type_key,
                    layer_label(&drawing, entity.layer),
                    space_label(&entity.space),
                    entity.draw_order,
                    display_summary(&drawing, entity),
                    type_summary(&drawing, &entity.geometry),
                    geometry_summary(&drawing, &entity.geometry)
                ),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "list.summary".into(),
            message: format!(
                "LIST: {} selected object(s); drawing revision {}",
                session.selection.len(),
                drawing.revision().0
            ),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `STATUS`: report drawing statistics, modes and extents.
    pub(crate) fn drawing_status(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "STATUS")?;
        let drawing = document_drawing(self, command)?;

        let mut model = 0usize;
        let mut paper = 0usize;
        let mut block = 0usize;
        for entity in drawing.entities() {
            match entity.space {
                SpaceId::Model => model += 1,
                SpaceId::Paper(_) => paper += 1,
                SpaceId::Block(_) => block += 1,
            }
        }
        let total = drawing.entity_count();

        let mut layers = 0usize;
        let mut off = 0usize;
        let mut frozen = 0usize;
        let mut locked = 0usize;
        for layer in drawing.layers() {
            layers += 1;
            let attributes = drawing.layer_attributes(layer.id);
            off += usize::from(attributes.off);
            frozen += usize::from(attributes.frozen);
            locked += usize::from(attributes.locked);
        }

        let bounds = match drawing.bounds() {
            Some((min, max)) => format!("min={} max={}", fmt_point(min), fmt_point(max)),
            None => "empty".to_string(),
        };
        let active_layer = layer_label(&drawing, session.active_layer);
        let zoom_history = self
            .workspace
            .viewports
            .get(&command.viewport)
            .map(|viewport| viewport.zoom_history_len().to_string())
            .unwrap_or_else(|| "unavailable".to_string());

        let mut diagnostics = vec![
            Diagnostic {
                object: None,
                code: "status.summary".into(),
                message: format!(
                    "STATUS drawing={} database={} revision={} entities={total} (model={model} \
                     paper={paper} block={block})",
                    command.document.0,
                    drawing.id().0,
                    drawing.revision().0
                ),
            },
            Diagnostic {
                object: None,
                code: "status.layers".into(),
                message: format!(
                    "STATUS layers={layers} off={off} frozen={frozen} locked={locked}"
                ),
            },
            Diagnostic {
                object: None,
                code: "status.tables".into(),
                message: format!(
                    "STATUS blocks={} linetypes={} text_styles={} dimstyles={} \
                     mleader_styles={} layouts={}",
                    drawing.blocks().count(),
                    drawing.linetypes().count(),
                    drawing.styles().count(),
                    drawing.dim_styles().count(),
                    drawing.mleader_styles().count(),
                    drawing.layouts().count()
                ),
            },
            Diagnostic {
                object: None,
                code: "status.bounds".into(),
                message: format!("STATUS model-space bounds: {bounds}"),
            },
            Diagnostic {
                object: None,
                code: "status.active_layer".into(),
                message: format!("STATUS current layer={active_layer}"),
            },
            Diagnostic {
                object: None,
                code: "status.session".into(),
                message: format!(
                    "STATUS session mode={:?} grid={} snap={} snap_grid={} ortho={} \
                     object_snap={}",
                    session.mode(),
                    session.grid_enabled(),
                    // AutoCAD `SNAP` (F9) is this build's grid snap; object snap
                    // is the separate `OSNAP` (F3) switch.
                    session.snap_grid_enabled(),
                    session.snap_grid_enabled(),
                    session.ortho_enabled(),
                    session.snap_enabled()
                ),
            },
            Diagnostic {
                object: None,
                code: "status.zoom_history".into(),
                message: format!(
                    "STATUS zoom-history depth (current viewport)={zoom_history} \
                     layer_overrides={}",
                    session.layer_overrides.len()
                ),
            },
            Diagnostic {
                object: None,
                code: "status.not_tracked".into(),
                message: "STATUS drawing creation/edit time: not tracked by this build".into(),
            },
            // The two vector header values are real now (`$INSBASE`,
            // `$LIMMIN`/`$LIMMAX`, written by `BASE`/`LIMITS`), so the report
            // prints the stored values and names only the ones this database does
            // not hold — never an origin or a zero rectangle as if it were
            // stored.
            match (drawing.insertion_base(), drawing.model_limits()) {
                (None, None) => Diagnostic {
                    object: None,
                    code: "status.not_stored".into(),
                    message: "STATUS drawing limits and base point: this drawing stores no \
                              $INSBASE, $LIMMIN or $LIMMAX value (the importer of this build does \
                              not read them); set them with `BASE`/`LIMITS`. Creation/edit time \
                              and memory usage stay not tracked."
                        .into(),
                },
                (base, limits) => Diagnostic {
                    object: None,
                    code: "status.limits_base".into(),
                    message: format!(
                        "STATUS drawing base point={} limits={}",
                        match base {
                            Some(base) => format!("({}, {}, {})", base.x, base.y, base.z),
                            None => "not stored".to_string(),
                        },
                        match limits {
                            Some((min, max)) =>
                                format!("({}, {}) to ({}, {})", min[0], min[1], max[0], max[1]),
                            None => "not stored".to_string(),
                        }
                    ),
                },
            },
            Diagnostic {
                object: None,
                code: "status.not_tracked".into(),
                message: "STATUS memory usage: not tracked by this build".into(),
            },
        ];
        // The extra measured statistics (current space, per-layout counts, tracked
        // modes, session counts) live beside the other read-only reports.
        diagnostics.extend(crate::app_reports_ext::status_extended(
            self, session, command, &drawing,
        ));
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `FS`: add every visible model-space entity that touches the selected seed.
    ///
    /// `FSMODE=OFF` (the default) adds the **direct** contacts only; `FSMODE=ON`
    /// (`session.drafting_extras`) follows the transitive tangent chain. Both passes
    /// live in [`super::super::fs_chain`], which also owns the named refusals. Read-only:
    /// the pass mutates the session selection and nothing else, so there is no
    /// transaction, no revision bump and no undo entry.
    pub(crate) fn selection_touching(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "FS")?;
        if session.selection.len() != 1 {
            return Err(CadError::InvalidInput(format!(
                "fs.selection: FS needs exactly one selected seed object, got {}",
                session.selection.len()
            )));
        }
        let seed_ref = session.selection.refs()[0].clone();
        if !seed_ref.instance.0.is_empty() || seed_ref.sub_element.is_some() {
            return Err(CadError::InvalidInput(
                "fs.not_addressable: the FS seed must be a directly addressable entity, not a \
                 block-instance member or sub-element"
                    .into(),
            ));
        }
        let drawing = document_drawing(self, command)?;
        let seed = drawing.entity(seed_ref.entity).ok_or_else(|| {
            CadError::InvalidInput(
                "fs.seed_missing: the selected seed entity is not present in the drawing".into(),
            )
        })?;
        if seed.space != SpaceId::Model {
            return Err(CadError::InvalidInput(
                "fs.seed_not_model_space: the FS seed must be a model-space entity".into(),
            ));
        }
        if !super::super::fs_chain::fs_supported(&seed.geometry) {
            return Err(CadError::Unsupported(format!(
                "fs.seed_geometry: FS does not intersect {:?} geometry",
                std::mem::discriminant(&seed.geometry)
            )));
        }

        let engine = DefaultGeometryEngine;
        let policy = TolerancePolicy::default();
        let root = drawing.root_layer_scope();
        let chain_mode = session.drafting_extras.fs_mode();
        let pass = if chain_mode {
            super::super::fs_chain::tangent_chain(
                &drawing,
                session,
                command.document,
                root,
                seed,
                &engine,
                &policy,
            )?
        } else {
            super::super::fs_chain::direct_touching(
                &drawing,
                session,
                command.document,
                root,
                seed,
                &engine,
                &policy,
            )?
        };

        let mut added = 0usize;
        for reference in pass.refs {
            if session.selection.insert(reference) {
                added += 1;
            }
        }
        let total = session.selection.len();
        let mode = if chain_mode { "ON" } else { "OFF" };
        let (code, message) = if added == 0 {
            (
                "fs.none",
                format!(
                    "FS (FSMODE={mode}): nothing touches the selected entity {}; the selection \
                     is unchanged",
                    seed.id.0
                ),
            )
        } else {
            (
                "fs.applied",
                format!("FS: added {added} touching object(s) to the selection (total {total})"),
            )
        };
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }];
        if added > 0 {
            let detail = if chain_mode {
                format!(
                    "FSMODE=ON: tangent-chain pass over {} visible model-space curve(s) including \
                     the seed, {} tangent contact(s); FS adds to the session selection only",
                    pass.entities, pass.contacts
                )
            } else {
                format!(
                    "FSMODE=OFF: direct-contact pass; {} touching object(s) beside the seed ({} \
                     visible model-space curve(s) including it); no transitive chain — set \
                     FSMODE=ON for the tangent chain",
                    pass.contacts, pass.entities
                )
            };
            diagnostics.push(Diagnostic {
                object: None,
                code: "fs.mode".into(),
                message: detail,
            });
        }
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
