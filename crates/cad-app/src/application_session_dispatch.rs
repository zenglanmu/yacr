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
    pub(super) fn dispatch_session_commands(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<Option<CommandOutcome>> {
        let result = match command.id {
            CommandId::SelectAll => self.select_all(session, command),
            CommandId::SelectSimilar => self.select_similar(session, command),
            CommandId::SelectInBox => self.select_in_box(session, command),
            id if crate::select_filter::batch(id) => self.dispatch_batch(session, id, command),
            id if crate::app_drawing::annot_batch::batch(id) => {
                self.annot_batch(session, id, command)
            }
            id if crate::app_extras::is_extras(id) => self.extras_command(session, id, command),
            // Read-only inquiry: no transaction/revision/undo; FS mutates selection.
            CommandId::List => self.list_objects(session, command),
            CommandId::Status => self.drawing_status(session, command),
            CommandId::Fs => self.selection_touching(session, command),
            // The 2026-11-07 utility batch (writes vs read-only reports).
            CommandId::Purge | CommandId::Rename | CommandId::MRedo | CommandId::Multiple => {
                self.utility_command(session, command)
            }
            CommandId::SetVar | CommandId::Time | CommandId::DbList | CommandId::TreeStat => {
                self.utility_report(session, command)
            }
            // 2026-11-07 dimension batch: read-only reports and (R59) real writes.
            CommandId::DimStyle => self.dimstyle_command(session, command),
            // R59: DIMREGEN and DIMDISASSOCIATE are real writes; the session
            // carries the selection for DIMDISASSOCIATE.
            CommandId::DimRegen => self.dim_regen(session, command),
            CommandId::DimDisassociate => self.dim_disassociate(session, command),
            // MASSPROP / MEASUREGEOM RADIUS are report-only (Viewer-legal).
            CommandId::MassProp => self.mass_prop(session, command),
            CommandId::SectionProps => self.section_props(session, command),
            CommandId::InterferenceCheck => self.interference_check(session, command),
            CommandId::DraftCheck => self.draft_check(session, command),
            CommandId::FlatShot => self.flat_shot(session, command),
            CommandId::CheckSystems => self.check_systems(session, command),
            CommandId::SystemBrowser => self.system_browser(session, command),
            CommandId::MaterialTakeoff => self.material_takeoff(session, command),
            // `ASSEMBLYLIST` is a read-only report (Viewer-legal): no write,
            // change set, revision or undo step.
            CommandId::AssemblyList => self.assembly_list(session, command),
            CommandId::MeasureGeom => self.measure_geom(session, command),
            CommandId::FitDrawing => self.fit_drawing(session, command),
            CommandId::RestoreLayers => {
                // Drop temporary overrides; the drawing's layer flags remain the
                // authority (F03). A change is one `LAYERP` step pushed before the clear.
                if !session.layer_overrides.is_empty() {
                    let tracking = self
                        .workspace
                        .documents
                        .get(&session.document)
                        .is_none_or(|document| document.drawing.layer_pmode());
                    session.push_layer_override_snapshot(tracking);
                    session.layer_overrides.clear();
                }
                Ok(CommandOutcome::none())
            }
            // `LAYERP`: pop the newest layer-state snapshot and apply it (it
            // never pushes); an empty history is a named no-op.
            CommandId::LayerPrevious => self.layer_previous(session, command),
            // LAYISO is a **session view** operation (temporary overrides only: no
            // revision bump, no history entry, no database write), so it is
            // dispatched here beside the other layer-view commands rather than
            // through the entity-edit funnel.
            CommandId::IsolateLayers => self.isolate_layers(session, command),
            // LAYOFF is its sibling: same session-override funnel, same "the
            // current layer is never hidden" rule.
            CommandId::LayOff => self.layoff_layers(session, command),
            CommandId::ToggleLayer => {
                if let CommandPayload::Layer(id, visible) = &command.payload {
                    self.set_layer_visibilities(session, command.document, &[(*id, *visible)])
                } else {
                    Err(CadError::InvalidInput(
                        "ToggleLayer needs a layer payload".into(),
                    ))
                }
            }
            CommandId::SetLayerVisibilities => match &command.payload {
                CommandPayload::LayerVisibilities(changes) => {
                    self.set_layer_visibilities(session, command.document, changes)
                }
                _ => Err(CadError::InvalidInput(
                    "SetLayerVisibilities needs a layer visibilities payload".into(),
                )),
            },
            // Layer **table** writes (create/rename/delete/attribute): real
            // database writes in one revision bump each, never undoable,
            // dispatched ahead of the entity-edit funnel because they mutate no
            // entity.
            CommandId::CreateLayer
            | CommandId::RenameLayer
            | CommandId::DeleteLayer
            | CommandId::SetLayerProperty => self.layer_command(session, command),
            // Layer **selection** commands (see `app_drawing::layer_commands`).
            CommandId::LayCur => self.layer_selection_command(session, command),
            CommandId::LayMCur => self.layer_selection_command(session, command),
            CommandId::LayFrz => self.layer_selection_command(session, command),
            CommandId::LayThw => self.layer_selection_command(session, command),
            CommandId::LayLck => self.layer_selection_command(session, command),
            CommandId::LayUlk => self.layer_selection_command(session, command),
            CommandId::SetByLayer => self.layer_selection_command(session, command),
            // POINT display style writes (`PDMODE`/`PDSIZE`): never undoable.
            CommandId::SetPointDisplayMode | CommandId::SetPointDisplaySize => {
                self.point_display_command(command)
            }
            // The 2026-11-07 layer batch (`app_drawing::layer_extended`).
            CommandId::LayMCh
            | CommandId::LayMrg
            | CommandId::LayDel
            | CommandId::LayerState
            | CommandId::LayerPmode
            | CommandId::SetLinetypeScale
            | CommandId::LayWalk => self.layer_extended_command(session, command),
            // `CANNOSCALE`: report or one header write validated against the
            // drawing's scale table; never undoable.
            CommandId::SetAnnotationScale => self.annotation_scale_command(session, command),
            CommandId::SwitchSpace => {
                if let CommandPayload::Space(space) = &command.payload {
                    self.switch_space_command(session, command, space.clone())
                } else {
                    Err(CadError::InvalidInput(
                        "SwitchSpace needs a space payload".into(),
                    ))
                }
            }
            // `MODEL` (AutoCAD 2026) is the payload-free spelling of
            // `SPACE MODEL`: one session-state switch, never a second space path.
            CommandId::ModelSpace => {
                if !matches!(&command.payload, CommandPayload::None) {
                    return Err(CadError::InvalidInput("MODEL needs no payload".into()));
                }
                self.switch_space_command(session, command, SpaceId::Model)
            }
            // The 2026-11-07 layout/viewport batch. Read/list, the space switch
            // and the table/viewport writes are real; `LAYVPI` stays a named
            // refusal because this build has no per-viewport layer state.
            CommandId::Layout
            | CommandId::LayoutMerge
            | CommandId::LayoutWizard
            | CommandId::Vports
            | CommandId::VpClip
            | CommandId::VpScale
            | CommandId::LayVpi => self.layout_command(session, command),
            // `VPMAX`/`VPMIN` are session display state only (no drawing write).
            CommandId::VpMax => self.vp_max(session, command),
            CommandId::VpMin => self.vp_min(session, command),
            CommandId::Measure => self.measure(session, command),
            // `AREA OBJECT`: the exact area of one **selected** closed entity,
            // computed from its stored geometry (never from picked points). A
            // measurement writes nothing, so it opens no transaction and records no
            // undo entry.
            CommandId::AreaObject => self.area_object(session, command),
            CommandId::ConfirmMeasurement => self.confirm_measurement(session, command),
            CommandId::CancelMeasurement => {
                // Cancelling is always allowed and never opens a transaction.
                session.cancel_tool()?;
                Ok(CommandOutcome::none())
            }
            CommandId::Undo => {
                // An undo can remove the entity a live selection points at (for
                // example undoing its creation); reconcile so the selection never
                // dangles.
                let outcome = self.undo(command)?;
                self.reconcile_selection(session);
                if let Ok(drawing) = self.drawing(command.document) {
                    crate::reconcile_extrude_values(&mut session.feature_history, drawing);
                    crate::reconcile_suppression(&mut session.feature_history, drawing);
                }
                // Undoing a REFEDIT removes its extracted clones; the derived
                // session must not outlive them.
                self.reconcile_refedit(session);
                // Undoing a BEDIT removes its working copies; the derived
                // block-edit session must not outlive them.
                self.reconcile_block_edit(session);
                Ok(outcome)
            }
            CommandId::Redo => {
                // A redo of a deleting edit removes entities just like the
                // original edit did.
                let outcome = self.redo(command)?;
                self.reconcile_selection(session);
                if let Ok(drawing) = self.drawing(command.document) {
                    crate::reconcile_extrude_values(&mut session.feature_history, drawing);
                    crate::reconcile_suppression(&mut session.feature_history, drawing);
                }
                self.reconcile_refedit(session);
                self.reconcile_block_edit(session);
                Ok(outcome)
            }
            _ => return Ok(None),
        };
        result.map(Some)
    }
}
