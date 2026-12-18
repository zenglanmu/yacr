#![allow(unused_imports, unused_macros)]
use super::*;

impl HostController {
    /// Set the session's active drawing layer through the command path.
    ///
    /// Session state only: no transaction, no history. The create commands
    /// validate the layer against the drawing before writing.
    pub fn set_active_layer(&mut self, layer: LayerId) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::SetActiveLayer,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::ActiveLayer(layer),
        })?;
        Ok(())
    }

    /// Resolve the `TEXTEDIT` prefill: the picked entity's current string.
    ///
    /// Uses the same [`crate::app_drawing::resolve_text_edit_target`] validator
    /// the command applies at commit time, so the pick-time refusal and the
    /// apply-time refusal name the same cases. Nothing is stored on a refusal.
    pub(crate) fn text_edit_prefill(&self, reference: &SelectionRef) -> CadResult<String> {
        let document = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let entity =
            crate::app_drawing::resolve_text_edit_target(document.drawing.as_ref(), reference)?;
        // The resolver guarantees a text-bearing entity; the raw stored string
        // is the prefill (no `\P` interpretation in the quick line-edit path).
        crate::selection::editable_text_source(&entity)
            .map(|(text, _)| text.to_string())
            .ok_or_else(|| {
                CadError::Unsupported(format!(
                    "textedit.target_not_text: {} is not a text entity",
                    crate::app_drawing::class_name(&entity.geometry)
                ))
            })
    }

    /// Move a set of selected refs by a world delta in one transaction.
    pub fn move_entities(
        &mut self,
        refs: Vec<SelectionRef>,
        delta: Point3,
    ) -> CadResult<CommandOutcome> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::MoveEntities,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Move { refs, delta },
        })
    }

    /// Trim one target against a boundary in one transaction (spec §3 subset).
    pub fn trim_entity(
        &mut self,
        target: SelectionRef,
        boundary: Vec<SelectionRef>,
        pick_point: Point3,
    ) -> CadResult<CommandOutcome> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::TrimEntity,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Trim {
                target,
                boundary,
                pick_point,
            },
        })
    }

    pub fn status(&self) -> &str {
        &self.last_status
    }

    /// Independent undo/redo availability for the shell to bind to (audit U11).
    ///
    /// This is a pure getter: refreshing button state never dispatches a
    /// command.
    pub fn history_availability(&self) -> crate::HistoryAvailability {
        self.application.history_availability(&self.document_id)
    }

    /// Active measurement preview for the tool panel, if a tool is running.
    ///
    /// Pure getter: it reads `SessionState::measurement_preview()` and never
    /// dispatches a command or advances the tool (audit U04).
    pub fn measurement_preview(&self) -> Option<crate::MeasurementPreview> {
        self.session.measurement_preview()
    }

    /// The live world cursor of the active tool, if any tool is capturing.
    ///
    /// The cursor lives in the tool preview: [`crate::MeasurementPreview::cursor`]
    /// for a measurement tool and [`crate::DrawPreview::cursor`] for a drawing
    /// tool. Both are read here (drawing tools were previously omitted, which
    /// left LINE/CIRCLE/ARC without snap hints). Reading it dispatches no
    /// command.
    fn active_tool_cursor(&self) -> Option<Point3> {
        self.session
            .measurement_preview()
            .and_then(|preview| preview.cursor)
            .or_else(|| {
                self.session
                    .draw_preview()
                    .and_then(|preview| preview.cursor)
            })
    }

    /// Resolve the single object-snap candidate for a raw world point.
    ///
    /// This is the one acquisition entry point used by both tool boundaries
    /// ([`HostController::move_tool_cursor`] and
    /// [`HostController::capture_tool_point`], ADR 0014 A.1–A.3). It reads the
    /// exact same inputs as [`HostController::snap_hints_near_cursor`]: the
    /// viewport's `world_per_px`, the session's active space, the drawing's
    /// [`snap_candidates_near`] set and this session's
    /// [`HostController::tolerance`] policy inside the measurement engine (the
    /// configured object-snap aperture).
    ///
    /// The transform-baked snap targets are cached per scene identity, so a
    /// pointer move does not re-expand the drawing. The full candidate set this
    /// call resolves is recorded as the last move's query; the hint overlay
    /// reuses it for the stored cursor instead of walking the drawing again.
    /// The snapped point itself is stored by the caller, so it stays the single
    /// truth a commit reads.
    ///
    /// `Ok(None)` means only "nothing to snap to": snapping is disabled, the
    /// document or viewport is absent, or no candidate is near the point. A
    /// non-finite point or an unusable `world_per_px` is an explicit
    /// [`CadError::InvalidInput`], never a silent raw-point success.
    pub fn resolve_snap(&self, raw: Point3) -> CadResult<Option<SnapCandidate>> {
        if !raw.x.is_finite() || !raw.y.is_finite() || !raw.z.is_finite() {
            return Err(CadError::InvalidInput("snap cursor must be finite".into()));
        }
        if !self.session.snap_enabled() {
            return Ok(None);
        }
        let Some(viewport) = self.application.workspace.viewports.get(&self.viewport_id) else {
            return Ok(None);
        };
        let world_per_px = viewport.world_per_px();
        if !world_per_px.is_finite() || world_per_px <= 0.0 {
            return Err(CadError::InvalidInput(
                "snap world_per_px must be finite and positive".into(),
            ));
        }
        let Some(document) = self.application.workspace.documents.get(&self.document_id) else {
            return Ok(None);
        };
        let candidates = snap_candidates_near_with_policy(
            document.drawing.as_ref(),
            self.document_id,
            raw,
            world_per_px,
            self.session.active_space.clone(),
            &self.session_tolerance(),
        )?;
        // Filter by the session OSMODE bitcode before picking the best
        // candidate. Only the six modelled kinds have a bit; unmodelled bits
        // are stored in the token but never participate. Filtering after the
        // engine's priority order preserves that order among allowed kinds.
        Ok(candidates
            .into_iter()
            .find(|candidate| self.session.osnap_mode_allows(candidate.kind)))
    }

    /// The world units per logical pixel of the active viewport camera.
    ///
    /// Returns `None` when the viewport is missing or the value is not finite
    /// and positive, so the caller skips snapping rather than feeding a
    /// fabricated tolerance. `Viewport::world_per_px` already floors an
    /// orthographic scale, so this only fails for a genuinely absent viewport.
    fn viewport_world_per_px(&self) -> Option<f64> {
        let world_per_px = self
            .application
            .workspace
            .viewports
            .get(&self.viewport_id)?
            .world_per_px();
        (world_per_px.is_finite() && world_per_px > 0.0).then_some(world_per_px)
    }

    /// Real object-snap candidates under the active tool's world cursor.
    ///
    /// Pure getter (audit U04): it reads the tool preview (measurement **or**
    /// drawing cursor), the drawing and the viewport, resolves the snap
    /// candidates through the shared [`snap_candidates_near`] helper, and never
    /// dispatches a command or writes a database. When snapping is disabled the
    /// explicit empty vector is returned, so the host clears the snap-hint
    /// overlay rather than showing markers that a click would not honour. With
    /// no live cursor (idle, or a tool that has not moved yet) it also returns
    /// the explicit empty vector. A missing viewport likewise yields no hints —
    /// nothing is fabricated.
    ///
    /// The resolved candidate set is the **same one** the pointer move resolved
    /// and stored: [`HostController::resolve_snap`] records it, and this getter
    /// reuses it when the stored cursor (the snapped point) and the scene
    /// identity are unchanged, instead of walking the drawing a second time.
    /// The commit still reads the stored tool point, not this overlay set.
    ///
    /// The renderer independently gates the overlay on `view.overlays.snapHints`,
    /// so a host may call this unconditionally; the early returns only avoid
    /// needless work.
    pub fn snap_hints_near_cursor(&self) -> CadResult<Vec<SnapCandidate>> {
        if !self.session.snap_enabled() {
            return Ok(Vec::new());
        }
        let Some(cursor) = self.active_tool_cursor() else {
            return Ok(Vec::new());
        };
        let Some(world_per_px) = self.viewport_world_per_px() else {
            return Ok(Vec::new());
        };
        let drawing = self.drawing_required()?;
        let candidates = databases::snap_candidates_for_hint(
            drawing,
            self.document_id,
            cursor,
            world_per_px,
            self.session.active_space.clone(),
            &self.session_tolerance(),
        )?;
        // The same OSMODE filter as `resolve_snap`, so the overlay can never
        // advertise a candidate whose kind a click would refuse.
        Ok(candidates
            .into_iter()
            .filter(|candidate| self.session.osnap_mode_allows(candidate.kind))
            .collect())
    }

    /// The stable machine key of the current best object-snap candidate, or
    /// `None`.
    ///
    /// ADR 0014 A.7: the status projection derives the current candidate kind
    /// from here. It reuses [`HostController::snap_hints_near_cursor`] — the
    /// same cached hint resolution the overlay consumes — so reading it per
    /// frame never walks the drawing a second time. `None` means there is no
    /// candidate near the active tool's cursor (or no point prompt is active);
    /// the kind is never fabricated, and a genuine resolution failure is
    /// propagated rather than swallowed into a silent `None`.
    pub fn snap_hint_kind(&self) -> CadResult<Option<&'static str>> {
        Ok(self
            .snap_hints_near_cursor()?
            .first()
            .map(|candidate| candidate.kind.as_str()))
    }

    /// Human-facing unit label of the open document, for the status area.
    ///
    /// Unknown units report the spec's "drawing units" default rather than
    /// assuming millimetres (spec §16, audit N01).
    pub fn unit_label(&self) -> &'static str {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|d| d.units.label())
            .unwrap_or("drawing units")
    }

    /// The authoritative session mode (Viewer/Work) — the single source the UI
    /// label and affordances must reflect (audit U02).
    pub fn mode(&self) -> AppMode {
        self.session.mode()
    }

    /// Switch the session mode through the command path (audit U02).
    ///
    /// An unconfirmed tool is cancelled, never silently committed, and no
    /// Viewer-incompatible write is performed by the switch itself.
    pub fn set_mode(&mut self, mode: AppMode) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::SetMode,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Mode(mode),
        })?;
        Ok(())
    }

    /// The open document's immutable drawing, or an error when none is loaded.
    pub(crate) fn drawing_required(&self) -> CadResult<&DrawingDatabase> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|d| d.drawing.as_ref())
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))
    }

    /// Full layer-panel projection: database layer table + temporary overrides.
    ///
    /// Pure getter (F03): it never rewrites the DWG layer table and never
    /// dispatches a command.
    pub fn layer_rows(&self) -> CadResult<Vec<crate::layers::LayerRow>> {
        let drawing = self.drawing_required()?;
        Ok(crate::layers::layer_rows(
            drawing,
            &self.session.layer_overrides,
        ))
    }

    /// Layer rows filtered by a case-insensitive name needle (search entry).
    pub fn search_layers(&self, needle: &str) -> CadResult<Vec<crate::layers::LayerRow>> {
        Ok(crate::layers::filter_layer_rows(
            &self.layer_rows()?,
            needle,
        ))
    }

    /// Ordered layer ids matching [`HostController::layer_rows`].
    ///
    /// The UI panel addresses rows by index, so the host passes this list to
    /// `UiHandle::set_layer_state` to keep index→LayerId exact (no lossy cast).
    pub fn layer_ids(&self) -> CadResult<Vec<LayerId>> {
        Ok(self.layer_rows()?.into_iter().map(|row| row.id).collect())
    }

    /// Apply a temporary layer visibility through the command path.
    pub fn set_layer_visible(&mut self, layer: LayerId, visible: bool) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::ToggleLayer,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Layer(layer, visible),
        })?;
        Ok(())
    }

    /// Atomically apply temporary layer visibility values through the command path.
    /// Empty, duplicate, unknown or stale targets are refused without publication.
    pub fn set_layer_visibilities(&mut self, changes: Vec<(LayerId, bool)>) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::SetLayerVisibilities,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::LayerVisibilities(changes),
        })?;
        Ok(())
    }

    /// Drop every temporary layer override through the command path.
    pub fn restore_layers(&mut self) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::RestoreLayers,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::None,
        })?;
        Ok(())
    }

    /// The current selection set (read-only view).
    pub fn selection(&self) -> &crate::SelectionSet {
        &self.session.selection
    }

    /// Replace the text of the **current single selection** (ADR 0020 amendment
    /// B: the docked panel's editable field).
    ///
    /// The caller never supplies an entity id: the host resolves the current
    /// selection itself, so a stale UI cannot retarget another object. Only
    /// exactly one selected ref is accepted; the command then re-validates that
    /// it is a directly addressable text entity (TEXT, MTEXT or MULTILEADER
    /// text; a block-instance member, compound child, sub-element or any other
    /// geometry is refused by name). One transaction / one undo step; nothing is
    /// written on a refusal. Newlines are converted to `\P` for MTEXT /
    /// MULTILEADER and refused for `AcDbText` (ADR-0021 D4), so the docked panel
    /// and the popup obey the same policy.
    ///
    /// Named refusals: `textedit.selection_empty`, `textedit.selection_multiple`
    /// (with the real count), the command's `textedit.target_missing` /
    /// `textedit.target_not_text` / `textedit.mleader_content_not_text` /
    /// `textedit.newline_text`; the text bound/emptiness refusals come from the
    /// same command.
    pub fn set_selected_text(&mut self, text: &str) -> CadResult<CommandOutcome> {
        let target = match self.session.selection.refs() {
            [] => {
                return Err(CadError::InvalidInput(
                    "textedit.selection_empty: select exactly one TEXT entity to edit".into(),
                ));
            }
            [only] => only.clone(),
            refs => {
                return Err(CadError::InvalidInput(format!(
                    "textedit.selection_multiple: TEXTEDIT edits one TEXT entity, {} are selected",
                    refs.len()
                )));
            }
        };
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::TextEdit,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::TextEdit {
                target,
                text: text.to_string(),
            },
        })
    }
}
