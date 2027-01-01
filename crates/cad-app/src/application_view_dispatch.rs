//! Selection-, layer-, report-, view- and edit-phase routing for
//! [`crate::Application::execute`].
//!
//! The single dispatch entry point keeps its authorization, stale-document and
//! navigation-boundary checks in `application.rs`; each phase method here owns a
//! cohesive block of the command table and returns `None` when the id belongs to
//! another phase. Call order is preserved by the orchestrator, so the
//! predicate-guarded batch arms still run before the exact-id arms.

use super::*;

impl Application {
    pub(super) fn dispatch_view_commands(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<Option<CommandOutcome>> {
        let result = match command.id {
            CommandId::SwitchProjection => {
                // Explicit toggle of the projection kind, preserving the target.
                // 2D/3D mode is updated to stay consistent with the projection.
                // Entering 3D frames the model (see `Camera::enter_3d`) instead of
                // inheriting the 2D plan's unit eye offset, which would put the
                // eye inside the model and clip it at the near plane.
                let bounds = self.document_bounds(command.document);
                let viewport = self.viewport_mut(command)?;
                // A discrete view change: record the pre-switch view first. The
                // `enter_3d` below can still refuse a degenerate camera, in which
                // case the recorded step restores the view already on screen —
                // `ZOOM PREVIOUS` is then a no-op, never a fabricated view.
                viewport.push_view_snapshot();
                match viewport.camera.projection {
                    Projection::Orthographic { .. } => {
                        let current = viewport.camera;
                        // Leaving the 2D plan tilts to the standard isometric
                        // observation (the plan's straight-down direction makes
                        // any 3D model look flat). An existing 3D observation
                        // keeps its own direction and only changes projection.
                        let entering_from_plan = viewport.view_mode.kind() == ProjectionKind::TwoD;
                        let saved = if entering_from_plan {
                            current
                        } else {
                            viewport.view_mode.saved_2d_camera()
                        };
                        viewport.camera = if entering_from_plan {
                            super::view::enter_3d_observation(current, bounds)?
                        } else {
                            current
                                .enter_3d(bounds, camera::DEFAULT_PERSPECTIVE_FOV_RADIANS)?
                        };
                        viewport.view_mode = ViewMode2d3d::ThreeD { saved_2d: saved };
                    }
                    Projection::Perspective { .. } => {
                        let saved = viewport.view_mode.saved_2d_camera();
                        viewport.camera = saved;
                        viewport.view_mode = ViewMode2d3d::TwoD { saved };
                    }
                }
                Ok(CommandOutcome::none())
            }
            CommandId::SetView => self.set_view(session, command),
            CommandId::StandardView => {
                if let CommandPayload::StandardView(view) = &command.payload {
                    // A standard view is a **discrete** view change: record the
                    // pre-view state first. The plan view while already in 2D is
                    // a documented no-op (it restores the very camera on screen),
                    // so it records no step — otherwise `ZOOM PREVIOUS` would burn
                    // a press on a view identical to the current one.
                    let plan_noop = view.is_plan() && self.view_state_is_2d(&command.viewport);
                    if !plan_noop {
                        self.push_view_snapshot(&command.viewport)?;
                    }
                    self.apply_standard_view(session, command, *view)?;
                    Ok(CommandOutcome::none())
                } else {
                    Err(CadError::InvalidInput(
                        "StandardView needs a view payload".into(),
                    ))
                }
            }
            CommandId::PlanView => {
                // `PLAN [CURRENT|UCS|WORLD]`: display the XY plan of the current
                // UCS (bare / CURRENT / UCS) or world XY (WORLD). World-oriented
                // horizontal planes keep the exact 2D plan path; a tilted/rotated
                // UCS uses the camera aligned with its normal.
                self.plan_aligned_view(session, command)
            }
            // The 2026-11-07 view/space batch: every arm is session view state
            // only (no database write, revision bump or undo entry), so Viewer
            // mode admits all of them. `VPOINT` moves the camera, never the model.
            CommandId::Redraw => self.redraw(session, command, false),
            CommandId::RedrawAll => self.redraw(session, command, true),
            CommandId::Regen => self.regen(session, command, false),
            CommandId::RegenAll => self.regen(session, command, true),
            CommandId::View => self.view_command(session, command),
            CommandId::Elevation => self.elevation_view(session, command),
            CommandId::Scene => self.scene_command(session, command),
            CommandId::SectionPlane => self.section_command(session, command),
            CommandId::GeographicLocation => self.geographiclocation_command(session, command),
            CommandId::Shadows | CommandId::Fog => self.display_command(session, command),
            CommandId::Text3d => self.text3d(session, command),
            CommandId::OuterShell => self.outer_shell(session, command),
            CommandId::TrimSolid => self.trim_solid(session, command),
            CommandId::SplitSolid => self.split_solid(session, command),
            CommandId::PositionCamera => self.position_camera(session, command),
            CommandId::Flip => self.flip_selection(session, command),
            CommandId::Guide => self.guide_command(session, command),
            CommandId::Material => self.edit_material(command),
            CommandId::Walk => self.walk(session, command),
            CommandId::LookAround => self.look_around(session, command),
            CommandId::MatchPhoto => self.match_photo(session, command),
            CommandId::Overlays => self.overlays(session, command),
            CommandId::SoftenEdges => self.soften_selected_edges(session, command),
            CommandId::Construction => self.construction_selected(session, command),
            CommandId::ViewGo => self.view_go(session, command),
            CommandId::ViewSource => self.view_source(session, command),
            CommandId::ViewRange => self.view_range(session, command),
            CommandId::ScopeCrop => self.scope_crop(session, command),
            // `WORKPLANESET`/`WORKPLANESHOW`: session/view state only (Viewer-legal).
            CommandId::WorkPlaneSet => self.work_plane_set_command(session, command),
            CommandId::WorkPlaneShow => self.work_plane_show_command(session, command),
            // `COORDINATIONREVIEW`: read-only scan of the stored monitor
            // markers, so Viewer mode admits it and it writes nothing.
            CommandId::CoordinationReview => self.coordination_review(session, command),
            CommandId::ViewBack => self.view_back(session, command),
            CommandId::ViewForward => self.view_forward(session, command),
            CommandId::VPoint => self.vpoint(session, command),
            CommandId::ResetView => {
                let viewport = self.viewport_mut(command)?;
                let camera = Camera::top_view_2d();
                // A discrete view change: record the pre-reset view first, so
                // `ZOOM PREVIOUS` can undo the reset (camera, mode **and** the
                // plan work plane it also restores).
                viewport.push_view_snapshot();
                viewport.camera = camera;
                viewport.view_mode = ViewMode2d3d::TwoD { saved: camera };
                viewport.work_plane = xy_work_plane(0.0);
                self.ensure_plan_view_range(command);
                Ok(CommandOutcome::none())
            }
            CommandId::Pan => self.pan(session, command),
            CommandId::Zoom => self.zoom(session, command),
            // The bounded 2D in-place block-reference edit: REFEDIT/-REFEDIT
            // extract one INSERT's members, REFSET edits the working set and
            // REFCLOSE saves or discards. All four are Work-only (see
            // [`CommandId::requires_work_mode`]) and pre-write refusals name
            // their `refedit.*`/`refset.*`/`refclose.*` code.
            CommandId::RefEdit
            | CommandId::DashRefEdit
            | CommandId::RefSet
            | CommandId::RefClose => self.refedit_command(session, command),
            // The bounded block-definition editor: BEDIT/-BEDIT open one named
            // block definition and copy its members into model space, BCLOSE
            // saves or discards the session. All three are Work-only (see
            // [`CommandId::requires_work_mode`]) and their pre-write refusals
            // name their `bedit.*`/`bclose.*` code.
            CommandId::BlockEdit | CommandId::DashBlockEdit | CommandId::BlockEditorClose => {
                self.block_edit_command(session, command)
            }
            CommandId::OpenDrawing
            | CommandId::NewDrawing
            | CommandId::CloseDrawing
            | CommandId::PlotDrawing
            | CommandId::CaptureFrame
            | CommandId::Export
            | CommandId::CancelLoading => Err(CadError::Unsupported(
                "file open, new drawing, close drawing, plot export, capture, save-as and cancel are \
                 performed by the platform host, not the application"
                    .into(),
            )),
            // Save-as is host-owned, but the application is still the place a
            // caller reaches; while an in-place block edit is active the drawing
            // must not be saved with the extracted clones and the hidden source
            // reference. A real host intercepts SAVE before this layer, so the
            // guard is best-effort there (documented in `crate::app_refedit`).
            CommandId::SaveDrawingAs => {
                if session.refedit.is_active() {
                    return Err(CadError::InvalidInput(
                        "refedit.save_blocked: SAVE is refused while an in-place block edit is \
                         active; finish it with REFCLOSE SAVE|DISCARD first"
                            .into(),
                    ));
                }
                if session.block_edit.is_active() {
                    return Err(CadError::InvalidInput(
                        "bedit.save_blocked: SAVE is refused while a block-definition edit is \
                         active; finish it with BCLOSE SAVE|DISCARD first"
                            .into(),
                    ));
                }
                Err(CadError::Unsupported(
                    "file open, new drawing, close drawing, plot export, save-as and cancel are \
                     performed by the platform host, not the application"
                        .into(),
                ))
            }
            CommandId::Select => {
                // Selection is read-only: it stores the picked refs and enters
                // the Selecting tool state, but never writes the DWG (F05). A
                // capture waiting for its pre-selection (HATCH/DIVIDE/
                // SCALETEXT) is kept and adopts these refs instead, so picking
                // boundary objects after the command started is the same input
                // as pre-selecting them.
                if let CommandPayload::Selection(refs) = &command.payload {
                    session.adopt_selection(SelectionSet::from_refs(refs.clone()));
                } else {
                    session.begin_selecting();
                }
                Ok(CommandOutcome::none())
            }
            CommandId::Resources => self.resources_report(command),
            CommandId::Diagnostics => self.diagnostics_report(command),
            // `-PARAMETERS`: the read-only command-line Parameter Manager list
            // (`PARAMETERS` itself is the chrome-local panel, never a router row).
            CommandId::ParamList => self.param_list_report(command),
            // AUDIT is the detect-only drawing audit: it reads every stored entity
            // through `cad_db::validate_entity` and repairs nothing.
            CommandId::AuditDrawing => self.audit_drawing(session, command),
            // Wave 27: the read-only AutoCAD 2026 report commands. Each one reads
            // the open document and writes nothing (no transaction, revision bump
            // or undo entry), so Viewer mode admits all four.
            CommandId::RecoverDrawing
            | CommandId::RecoverAllDrawings
            | CommandId::PurgeAecData
            | CommandId::ShowUrls => self.recovery_report(command),
            CommandId::SwitchBackend => {
                if let CommandPayload::Backend(choice) = &command.payload {
                    session.backend = *choice;
                    Ok(CommandOutcome {
                        objects: Vec::new(),
                        changes: None,
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "backend.preference".into(),
                            message: format!("后端偏好：{choice:?}（渲染会话由宿主重建）"),
                        }],
                        measurement: None,
                        point_report: None,
                    })
                } else {
                    Err(CadError::InvalidInput(
                        "SwitchBackend needs a backend payload".into(),
                    ))
                }
            }
            CommandId::Switch2d3d => self.switch_2d3d(session, command),
            CommandId::Orbit => self.orbit(session, command),
            CommandId::SetMode => match &command.payload {
                CommandPayload::Mode(mode) => {
                    // The session cancels an unconfirmed tool on switch; this is
                    // the one catalogue of modes, never a UI-only flag (U02).
                    session.switch_mode(*mode)?;
                    Ok(CommandOutcome {
                        objects: Vec::new(),
                        changes: None,
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "session.mode".into(),
                            message: format!("模式：{mode:?}"),
                        }],
                        measurement: None,
                        point_report: None,
                    })
                }
                _ => Err(CadError::InvalidInput(
                    "SetMode needs a Mode(AppMode) payload".into(),
                )),
            },
            CommandId::ToggleHoverPreview => {
                // Display/session state only: no database write, no history and
                // no ChangeSet. The host also clears a stale tint when this
                // transition disables a hover that is already painted.
                let enabled = session.toggle_hover_preview();
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "view.hover_preview".into(),
                        message: format!("hover preview: {enabled}"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandId::ToggleSnap => {
                // Display/session state only (ADR 0014 A.4): no database write,
                // no history and no ChangeSet. The two tool boundaries read this
                // same flag through `HostController::resolve_snap`.
                let enabled = session.toggle_snap();
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "view.snap".into(),
                        message: format!("object snap: {enabled}"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandId::ToggleGrid => {
                // Display/session state only: no database write, no history and
                // no ChangeSet. The host composes this switch with the persisted
                // `view.overlays.grid` preference when it builds the render
                // overlay visibility, so flipping it here never touches the
                // document.
                let enabled = session.toggle_grid();
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "view.grid".into(),
                        message: format!("grid: {enabled}"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandId::ToggleSnapGrid => {
                // Display/session state only: no database write, no history and
                // no ChangeSet. The capture and preview paths read this same flag
                // (`SessionState::capture_point` / the preview projections), so
                // flipping it here never touches the document or the persisted
                // preferences. Grid snap is neither object snap (OSNAP) nor the
                // display grid (GRID).
                let enabled = session.toggle_snap_grid();
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "view.snap_grid".into(),
                        message: format!("grid snap: {enabled}"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandId::SetSnapSpacing => match &command.payload {
                CommandPayload::SnapSpacing(spacing) => {
                    // Session/display state only: `set_snap_spacing` validates
                    // (finite and positive) and refuses explicitly rather than
                    // clamping, so a bad value can never reach the quantiser.
                    session.set_snap_spacing(*spacing)?;
                    Ok(CommandOutcome {
                        objects: Vec::new(),
                        changes: None,
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "view.snap_spacing".into(),
                            message: format!("snap spacing: {spacing}"),
                        }],
                        measurement: None,
                        point_report: None,
                    })
                }
                _ => Err(CadError::InvalidInput(
                    "SNAPUNIT needs a positive spacing, e.g. `SNAPUNIT 10`".into(),
                )),
            },
            CommandId::ToggleOrtho => {
                // Display/session state only: no database write, no history and
                // no ChangeSet. The capture and preview paths read this same flag
                // (`SessionState::capture_point` / the preview projections), so
                // flipping it here never touches the document or the persisted
                // preferences. Grid snap (`SNAP`, F9) is a separate switch.
                let enabled = session.toggle_ortho();
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "view.ortho".into(),
                        message: format!("ortho: {enabled}"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            _ => return Ok(None),
        };
        result.map(Some)
    }
}
