// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
//! The `cad_status` snapshot assembler.
//!
//! Split out of `session/mod.rs` for the code-size gate. The public path is
//! unchanged (`CadSession::snapshot`); this module only reads already-derived
//! state and never mutates the database, history or a preference.

use super::*;
use crate::session::status::{
    CadAssemblyStatus, CadBimFamilyStatus, CadClipboard, CadDynamicInput, CadGripSession,
    CadGripSize, CadGripSuppression, CadHatchEdit, CadLayerStateStatus, CadLayerStates,
    CadLevelStatus, CadPolarSettings, CadPolarTracking, CadQuickPropertiesConfig,
    CadSelectionCycleCandidate, CadSelectionCycling, CadSourceSurfaceStatus, CadUiConfig,
    CadWeldProfileStatus,
};
use cad_domain::SpaceId;

mod document_kind;
mod drawing_status;
mod glyphs;
mod sheet_format;

impl CadSession {
    /// Build the frontend status snapshot from the current authoritative state.
    ///
    /// `backend`/`adapter`/`frame_count` are the GPU lane's actual values. The
    /// drawing label, entity count and camera come from the authoritative
    /// controller document/viewport; an unknown value stays `null` (a 3D or
    /// non-orthographic view has no 2D camera block, and a missing document has
    /// no counts or camera).
    ///
    /// This is the sole host-update consumer in this host, so it also harvests
    /// the host's projected resource state ([`HostCore::take_updates`]) to
    /// report missing/partial images; a partial resource set is surfaced as a
    /// technical `error`, never as a silent "complete".
    /// Take the vendor records copied by the last successful import.
    ///
    /// Transport state, not document state (`Some([])` = a new document with no
    /// vendor objects; `None` = nothing new).
    pub fn take_vendor_records(&self) -> Option<Vec<cad_host::VendorRecord>> {
        self.core.take_vendor_records()
    }

    /// Take the semantics rows a `.ymodel` open owes one `YANS` pass
    /// (ADR-0030 D8). `None` means this document has no such pass.
    pub fn take_vendor_semantics(&self) -> Option<Vec<serde_json::Value>> {
        self.core.take_vendor_semantics()
    }

    /// Persist one validated import-time `YANE` batch (host resolves handles).
    pub fn apply_vendor_semantics(&self, rows: Vec<serde_json::Value>) -> Result<usize, String> {
        self.core.apply_vendor_semantics(rows)
    }

    /// The last actual present count recorded through [`Self::note_frame`].
    pub fn frames_presented(&self) -> u64 {
        self.frames.get()
    }

    /// Whether the current authoritative document finished its open pipeline
    /// (ADR-0030 D9): `false` while a vendor pass is still applying, so
    /// `SAVE`/`EXPORT`/`PLOT` refuse by name. Not `loading`: NEW/OPEN stay
    /// available so the user can cancel or switch files.
    pub fn document_ready(&self) -> bool {
        self.core.document_ready()
    }

    /// Mark the current authoritative document ready (or not) for writing.
    /// Carriers flip this on the owner thread when their pipeline settles; the
    /// next [`Self::snapshot`] projects the host value (no second authority).
    pub fn set_document_ready(&self, ready: bool) {
        self.core.set_document_ready(ready);
    }

    pub fn snapshot(
        &self,
        backend: Option<String>,
        adapter: Option<String>,
        frame_count: u64,
    ) -> CadStatus {
        self.observe_import();
        self.observe_resources();
        let projected = self.drawing_status();
        let drawing = projected.drawing;
        let label = projected.label;
        let camera = projected.camera;
        let selection = projected.selection;
        let layouts = projected.layouts;
        let active_space = projected.active_space;
        // The mechanical document context (part / assembly / drawing), derived
        // from the authoritative drawing and the active space before `drawing`
        // is moved into the rest of the projection below.
        let document_kind = document_kind::project(drawing.as_deref(), &active_space);
        // The active paper layout's standard format (A4..A0 or ANSI_A..ANSI_E),
        // recognized from the drawn layer-0 paper frame; absent without a
        // document, in model space or when the layout carries no standard frame.
        let sheet_format = sheet_format::project(drawing.as_deref(), &active_space);
        // The active paper layout's current layout viewport (`CVPORT` marker in
        // the session) and the drawing header's `$MAXACTVP` value. Both are
        // additive optional blocks: no document/layout/viewport means absent,
        // never a fabricated state.
        let viewport_status = {
            let controller = self.core.controller.borrow();
            drawing.as_ref().and_then(|database| {
                let SpaceId::Paper(layout) = controller.active_space() else {
                    return None;
                };
                database
                    .layout(layout)?
                    .viewports
                    .get(controller.session.viewport_marker(layout))
                    .map(|viewport| CadStatusViewport { off: viewport.off })
            })
        };
        let max_active_viewports = drawing
            .as_ref()
            .map(|database| u32::from(database.max_act_viewports()));
        let drawing_bom = projected.drawing_bom;
        let revisions = projected.revisions;
        let view = projected.view;
        let view_range = projected.view_range;
        let ucs = projected.ucs;
        let ucs_named = projected.named_ucs;
        let scales = projected.scales;
        let active_scale = projected.active_scale;
        let active_workset = projected.active_workset;
        let worksets = projected.worksets;
        let view_templates = projected.view_templates;
        let view_filters = projected.view_filters;
        let active_view_filters = projected.active_view_filters;
        let keynote_library = projected.keynote_library;
        let project_info = projected.project_info;
        let global_parameters = projected.global_parameters;
        let active_design_option = projected.active_design_option;
        let design_options = projected.design_options;
        let multiline_styles = projected.multiline_styles;
        let runtime_aliases = projected.runtime_aliases;
        let system_variables = projected.system_variables;
        let table_style = projected.table_style;
        let table_cell = projected.table_cell;
        // The host's persisted theme and navigation switches, read from the one
        // settings projection (never a second derivation).
        let settings = self.core.settings();
        let navigation = CadNavigation {
            navbar_visible: settings.navbar_visible,
            view_cube_display: settings.navvcube_display,
            view_cube_in_2d: settings.view_cube_in_2d,
            view_cube_in_3d: settings.view_cube_in_3d,
            orbit_sensitivity_percent: settings.orbit_sensitivity_percent,
            pinch_pan_deadzone_px: settings.pinch_pan_deadzone_px,
            pinch_zoom_deadzone_px: settings.pinch_zoom_deadzone_px,
            pinch_switch_channel: settings.pinch_switch_channel,
        };
        let theme = settings.theme;
        let msaa_mode = settings.msaa_mode;
        let has_document = drawing.is_some();
        // No authoritative document means no trustworthy view: report `null`
        // rather than a camera basis that belongs to no drawing.
        let view = if has_document { view } else { None };
        // The authoritative xref metadata, read in the drawing's stable
        // reference-name (`BTreeMap`) order. No document means no references;
        // a reference that could not be loaded keeps its real status/reason.
        let references: Vec<CadReferenceStatus> = drawing
            .as_ref()
            .map(|database| {
                database
                    .external_references()
                    .map(CadReferenceStatus::from_reference)
                    .collect()
            })
            .unwrap_or_default();
        // The classic-panel projections: authoritative block definitions (with
        // stored metadata when present), the session's own group store, and the
        // IMAGE entities in every space. No document means honest empty lists.
        let blocks: Vec<CadBlockStatus> = drawing
            .as_deref()
            .map(|database| {
                database
                    .blocks()
                    .map(|definition| {
                        CadBlockStatus::from_definition(
                            definition,
                            database.block_metadata(definition.id),
                            database
                                .block_dynamic_parameters(definition.id)
                                .unwrap_or(&[]),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let groups: Vec<CadGroupStatus> = drawing
            .as_deref()
            .map(|database| database.groups().map(CadGroupStatus::from_group).collect())
            .unwrap_or_default();
        // The document's named views (`tables/views.json`), in table order. Each
        // row projects its stored identity plus the stored camera, plan work
        // plane and optional plan view range; the project browser lists them and
        // restores one through `VIEW RESTORE`.
        let views: Vec<CadViewStatus> = drawing
            .as_deref()
            .map(|database| {
                database
                    .named_views()
                    .views()
                    .map(CadViewStatus::from_named_view)
                    .collect()
            })
            .unwrap_or_default();
        let source_surfaces: Vec<CadSourceSurfaceStatus> = drawing
            .as_deref()
            .map(|database| {
                database
                    .source_surfaces()
                    .rows()
                    .iter()
                    .map(|row| CadSourceSurfaceStatus {
                        id: row.id,
                        kind: row.kind.as_str().to_string(),
                        name: row.name.clone(),
                        number: row.number.clone(),
                        parent: row.parent,
                        class: row.class.clone(),
                        is_3d: row.is_3d,
                        has_camera: row.has_camera,
                        source: row.source.clone(),
                        restore: row.restore.clone(),
                        has_view: row.view.is_some(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        // The native level rows: the document's own `level` BIM elements and
        // their `Level Data` psets, sorted for a stable manager order.
        let levels: Vec<CadLevelStatus> = drawing
            .as_deref()
            .map(|database| {
                let mut rows: Vec<CadLevelStatus> = database
                    .bim_elements()
                    .values()
                    .filter_map(CadLevelStatus::from_element)
                    .collect();
                // Imported levels are definition rows, not native entities; the
                // manager lists them read-only so the project's own storeys are
                // visible next to the native datums.
                rows.extend(
                    database
                        .bim_definitions()
                        .iter()
                        .filter_map(CadLevelStatus::from_definition),
                );
                rows.sort_by(|a, b| {
                    a.elevation
                        .total_cmp(&b.elevation)
                        .then_with(|| a.name.cmp(&b.name))
                        .then_with(|| a.source.cmp(&b.source))
                });
                rows
            })
            .unwrap_or_default();
        // The document assembly rows: `assembly` category BIM elements in
        // ascending EntityId order, projected from the stored psets. Unlike
        // the additive optional tables, this block is always an array (empty
        // without a document or when the document stores no assembly).
        let assemblies: Vec<CadAssemblyStatus> = drawing
            .as_deref()
            .map(CadAssemblyStatus::from_database)
            .unwrap_or_default();
        // The BIM family projection: `type:` definitions carrying a `Family/Name`
        // text property, grouped by `(source connector, family)` with instance
        // counts from the element table.
        let bim_families: Vec<CadBimFamilyStatus> = drawing
            .as_deref()
            .map(CadBimFamilyStatus::from_database)
            .unwrap_or_default();
        let images: Vec<CadImageStatus> = drawing
            .as_deref()
            .map(|database| {
                database
                    .entities()
                    .filter_map(|entity| {
                        let cad_domain::SemanticGeometry::Image {
                            pixels,
                            file,
                            clip,
                            visible,
                            adjust,
                            ..
                        } = &entity.geometry
                        else {
                            return None;
                        };
                        Some(CadImageStatus::from_entity(
                            entity.id,
                            &entity.space,
                            file,
                            *pixels,
                            *visible,
                            clip.as_ref(),
                            *adjust,
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let entity_count = drawing
            .as_ref()
            .map(|database| database.entity_count() as u64);
        let loading = self.core.loading();
        // The current authoritative document's open-pipeline readiness (ADR-0030
        // D9). A document-less session is never ready, so the start page and a
        // closed document report `false` even though the host's own default is
        // `true` (a published/blank document is ready until a vendor pass starts).
        let document_ready = has_document && self.core.document_ready();
        let can_open = self.core.capabilities.open
            && (!self.core.options.headless || self.core.options.drawing.is_some())
            && !loading;
        // The document-dependent capabilities (NEW/SAVE/PLOT) are a pure
        // projection of the advertised host flags × the real session state: an
        // open/import in flight gates all three, SAVE/PLOT additionally need an
        // authoritative document, no save/plot target chooser or export still
        // pending (`HostCore::save_pending`, the same slot
        // `request_save`/`request_plot` refuse on) **and** a ready document (the
        // vendor pass of a new open must finish first). NEW stays independent of
        // readiness so the user can switch files.
        let capabilities = document_capabilities(
            self.core.capabilities,
            has_document,
            loading,
            self.core.save_pending(),
            document_ready,
        );
        // A frame the caller did not measure falls back to the last real present
        // count the GPU lane recorded; nothing is invented either way.
        let frame_count = if frame_count == 0 {
            self.frames.get()
        } else {
            frame_count
        };
        // The current best snap candidate kind (ADR 0014 A.7) reuses the cached
        // hint resolution the snap overlay consumes, so a per-frame status read
        // never walks the drawing a second time. A resolution failure is never a
        // silent "no candidate": the field stays `null` and the technical reason
        // is folded into `error`, exactly like the other host diagnostics.
        let (snap_kind, snap_error) = match self.core.controller.borrow().snap_hint_kind() {
            Ok(kind) => (kind.map(str::to_string), None),
            Err(error) => (None, Some(cad_error_text(&error))),
        };
        // Whether the host is drawing its own pointer crosshair right now: a 2D
        // view with a pointer position on the surface. The frontend hides the
        // system cursor exactly when this is true, so a 3D view (which draws no
        // crosshair) keeps the system arrow instead of being left pointerless.
        // Read from the host's cursor source (the same derivation the renderer
        // transient uses), never from a guess about the view mode. The very same
        // point is projected as the status-bar world coordinate, so the readout and
        // the drawn crosshair can never disagree.
        let cursor_world = self
            .core
            .cursor_world()
            .map(|point| [point.x, point.y, point.z]);
        let crosshair = cursor_world.is_some();
        // Technical error sources, in priority order: a host status failure
        // (command/open/resource-install), a projected partial-resource report,
        // the last recorded operation/completion failure, the render session's
        // own diagnostic, then a snap-resolution failure.
        let error = self
            .core
            .last_status()
            .as_ref()
            .and_then(status_error)
            .or_else(|| self.resource_error.borrow().clone())
            .or_else(|| self.error.borrow().clone())
            .or_else(|| self.core.render.view_diagnostic())
            .or(snap_error);
        // The projected tool carries the session's typed parameter values, so it is
        // built from the tool snapshot **and** the authoritative session store.
        let tool = {
            let snapshot = self.core.tool_snapshot();
            let controller = self.core.controller.borrow();
            cad_tool(&snapshot, &controller.session)
        };
        let mut status = assemble_status(
            has_document,
            label,
            entity_count,
            loading,
            can_open,
            capabilities,
            error,
            camera,
            backend,
            adapter,
            selection,
            self.import_count.get(),
            frame_count,
            tool,
            self.core.controller.borrow().hover_preview_enabled(),
            self.core.controller.borrow().snap_enabled(),
            self.core.controller.borrow().grid_enabled(),
            self.core.controller.borrow().snap_grid_enabled(),
            self.core.controller.borrow().snap_spacing(),
            self.core.controller.borrow().ortho_enabled(),
            // The controller's real PBR switch: `IBL` image-based lighting is
            // the default, and an `IBL OFF` session projects `false`.
            self.core.controller.borrow().ibl_enabled(),
            snap_kind,
            crosshair,
            cursor_world,
            // The host's own gesture state: an armed grip drag is real even
            // though `tool` is still `null` (a drag is not a tool).
            self.core.grip_drag_active(),
            layouts,
            active_space,
            document_kind,
            sheet_format,
            drawing_bom,
            theme,
            view,
            ucs,
            navigation,
            // The controller's own prompt state: a session with a pending plugin
            // prompt reports it, and the last invalid-input sentence with it.
            self.pending_prompt(),
            // The open-pipeline gate (ADR-0030 D9): projected from the host, and
            // no terminal summary is retained here yet (a carrier that tracks one
            // overlays it; nothing is invented).
            document_ready,
            None,
        );
        status.viewport = viewport_status;
        status.max_active_viewports = max_active_viewports;
        status.revisions = revisions;
        // The plan range is a viewport setting projected onto the additive
        // `viewRange` key; absent when no range is set (or the view is 3D).
        status.view_range = view_range.map(|range| CadViewRange {
            top: range.top,
            cut: range.cut,
            bottom: range.bottom,
            depth: range.depth,
            crop: range.crop.map(|crop| CadViewCrop {
                min_x: crop.min_x,
                min_y: crop.min_y,
                max_x: crop.max_x,
                max_y: crop.max_y,
            }),
        });
        // The persisted dynamic-input preferences are not session switches: the
        // effective config is the authority, so the shell reads them from every
        // status poll and a `cad_set_setting` write is visible on the next one.
        status.dyn_mode = self.core.dyn_mode();
        status.dynamic_prompt = self.core.dynamic_prompt();
        // The seven dynamic-input preference tokens are plain persisted
        // preferences (the effective config is the authority), so every status
        // poll reports them and a `cad_set_setting`/`SETVAR`/`SYSVDLG` write is
        // visible on the next one.
        let dyn_input = self.core.dyn_input_settings();
        status.dyn_pi_vis = dyn_input.pi_vis;
        status.dyn_pi_coords = dyn_input.pi_coords;
        status.dyn_pi_format = dyn_input.pi_format;
        status.dyn_digrip = dyn_input.digrip;
        status.dyn_di_vis = dyn_input.di_vis;
        status.dyn_tooltips = dyn_input.tooltips;
        status.dyn_info_tips = dyn_input.info_tips;
        // The grip display rules are the host's: the additive block is absent
        // while every selected object draws its grips, and otherwise carries the
        // effective `GRIPOBJLIMIT`, the counted selection and the lock-suppressed
        // count — never re-derived here from a selection size.
        status.grip_suppression = self
            .core
            .grip_suppression()
            .map(|facts| CadGripSuppression {
                limit: facts.limit,
                selected: facts.selected,
                over_limit: facts.over_limit,
                locked_selected: facts.locked,
            });
        // The effective grip square size (`GRIPSIZE`) is a plain persisted
        // preference the marker and the press radius both derive from, so the
        // shell reads it from every status poll: a `cad_set_setting` write is
        // visible on the next one. Never re-derived here.
        status.grip_size = Some(CadGripSize {
            size_dip: self.core.grip_size(),
        });
        // The live grip session (a hot handle and its mode) is pure host state,
        // projected only while one exists so an idle wire carries no fabricated
        // mode. `availableModes` is the host's own capability answer
        // (`cad_app::grips::grip_mode_is_wired`), never a chrome-side guess: a
        // mode that is not listed must not be offered as if its commit existed.
        status.grip_session = self.core.grip_session().map(|session| CadGripSession {
            mode: session.mode().token().to_string(),
            available_modes: cad_app::grips::GRIP_MODE_ORDER
                .iter()
                .filter(|mode| cad_app::grips::grip_mode_is_wired(**mode))
                .map(|mode| mode.token().to_string())
                .collect(),
            copy: session.copy(),
            base: session
                .base()
                .picked()
                .map(|point| [point.x, point.y, point.z]),
            base_picking: session.base_pick_pending(),
            hot_count: session.hot_count() as u32,
        });
        // The session's in-process clipboard is live session state: the real
        // count is projected on every snapshot (an empty clipboard is a real
        // `0`, never an omitted block), and replacing the document rebuilds the
        // session so the count returns to zero (a paste never crosses drawings).
        status.clipboard = Some(CadClipboard {
            length: self.core.controller.borrow().session.clipboard_len() as u64,
        });
        // The bounded named-layer-state store is live session state: every
        // snapshot publishes its summary in save order (an empty store is a
        // real `states: []` with the store's cap, never an omitted block), and
        // replacing the document rebuilds the session so the block starts from
        // the new drawing's own header seed (NEW is empty).
        status.layer_states = Some({
            let controller = self.core.controller.borrow();
            let store = &controller.session.layer_states;
            CadLayerStates {
                states: store
                    .snapshots()
                    .map(|snapshot| CadLayerStateStatus {
                        name: snapshot.name.clone(),
                        description: snapshot.description.clone(),
                        layer_count: snapshot.attributes.len() as u32,
                        restore_mask: Some(snapshot.restore_mask),
                    })
                    .collect(),
                capacity: store.cap() as u32,
            }
        });
        // The session OSMODE bitcode (AutoCAD 2024 initial value 4133) is live
        // session state; the snap candidate paths filter by its modelled bits.
        status.osnap_mode = self.core.controller.borrow().osnap_mode();
        // The Quick Properties tokens (documented initial values -1 and 0):
        // session mirrors seeded from the persisted root preferences and kept
        // in step by SETVAR/SYSVDLG writes.
        status.qp_mode = self.core.controller.borrow().qp_mode();
        status.qp_location = self.core.controller.borrow().qp_location();
        // The additive `uiConfig` projection carries the persisted Quick
        // Properties palette preferences the chrome consumes for placement and
        // folding. Older hosts omit the whole block.
        status.ui_config = Some(CadUiConfig {
            quick_properties: CadQuickPropertiesConfig::from_config(
                self.core.quick_properties_config(),
            ),
            quick_properties_customization: self.core.quick_properties_customization_view(),
            ref_path_type: self.core.ref_path_type().as_str().to_string(),
        });
        // Selection cycling: the session owns the stored `SELECTIONCYCLING` value
        // (registry-style, `SETVAR`/Ctrl+W-written) and the host owns the live
        // overlap stack the multi-candidate pick resolved. Both are projected
        // verbatim; a missing stack is `0` candidates and a `null` index, never a
        // invented one.
        {
            let value = self.core.controller.borrow().session.selection_cycling();
            let (candidates, index) = self.core.selection_cycling_candidates();
            let candidate_refs = self.core.selection_cycling_candidate_refs();
            let candidate_rows = {
                let controller = self.core.controller.borrow();
                match (controller.drawing(), candidate_refs.is_empty()) {
                    (Some(drawing), false) => cad_app::selection::selection_cycle_candidate_rows(
                        &drawing,
                        &candidate_refs,
                    )
                    .map(|rows| {
                        rows.into_iter()
                            .map(|row| CadSelectionCycleCandidate {
                                index: row.index,
                                kind: row.kind,
                                layer: row.layer,
                                handle: row.handle,
                                instance: row.instance,
                                sub_element: row.sub_element,
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                    _ => Vec::new(),
                }
            };
            status.selection_cycling = Some(CadSelectionCycling {
                value,
                enabled: value > 0,
                candidates,
                index,
                candidate_rows,
            });
        }
        // The polar-tracking tokens and the live tracking vector are the session's
        // own state (registry-style variables, `SETVAR`-written): projected from
        // the controller, never inferred from a document field.
        {
            let controller = self.core.controller.borrow();
            status.polar = CadPolarSettings {
                autosnap: controller.autosnap(),
                increment_degrees: controller.polar_increment(),
                additional_angles: controller.polar_additional().to_vec(),
                mode: controller.polar_mode(),
                distance: controller.polar_distance(),
                snap_type: controller.snap_type(),
            };
            status.polar_tracking = controller
                .polar_tracking_hint()
                .map(|hint| CadPolarTracking {
                    angle_degrees: hint.angle_degrees,
                    distance: hint.distance,
                });
            // The near-cursor dynamic-input fields, their `ortho_previous_point`
            // base and the constraint-free cursor delta. Omitted while no drawing
            // capture is active, so an idle wire is unchanged; the fields are the
            // capture state machine's own answer, never a chrome-side guess.
            status.dynamic_input = controller
                .dyn_input_hint()
                .map(|hint| CadDynamicInput::from_hint(&hint));
        }
        // The real selection identity (sorted selected refs), absent when
        // nothing is selected. The Quick Properties automatic-display state
        // keys its dismissal on this identity, so a property edit on the same
        // selection never looks like a new selection.
        status.selection_key = {
            let controller = self.core.controller.borrow();
            let refs = controller.selection().refs();
            if refs.is_empty() {
                None
            } else {
                let mut parts: Vec<String> = refs
                    .iter()
                    .map(|reference| {
                        let instance = reference
                            .instance
                            .0
                            .iter()
                            .map(|entity| entity.0.to_string())
                            .collect::<Vec<_>>()
                            .join("/");
                        let mut part = format!("{}:{instance}", reference.entity.0);
                        if let Some(sub_element) = &reference.sub_element {
                            part.push('#');
                            part.push_str(&sub_element.source_key);
                        }
                        part
                    })
                    .collect();
                parts.sort();
                Some(parts.join(","))
            }
        };
        // Real live open progress (running only) from the host snapshot, so the
        // chrome can show a determinate/indeterminate bar without inventing data.
        status.import_progress = self
            .core
            .import_snapshot()
            .as_ref()
            .and_then(CadImportProgress::from_snapshot);
        // A background MAKE2D projects its own live progress; the manager slot is
        // the authority, so a finished job reports `null` immediately.
        status.make2d_progress = self
            .core
            .make2d_progress()
            .map(|snapshot| CadMake2DProgress::from_snapshot(&snapshot));
        // A background POINTCLOUDATTACH decode projects its real phase; the
        // manager slot is the authority, so a settled job reports absent.
        status.point_cloud_attach_progress = self
            .core
            .point_cloud_attach_progress()
            .map(|snapshot| CadPointCloudAttachProgress::from_snapshot(&snapshot));
        // The background recovery writer's live phase, or `None` while idle.
        // Success/failure is the existing one-per-document status line.
        status.recovery_progress = self
            .core
            .recovery_progress()
            .map(|snapshot| CadRecoveryProgress::from_snapshot(&snapshot));
        // The live scene-painting state (progressive pages / upload gate / the
        // paused navigation gesture). Read from the render session handle the
        // shared host already owns, so no carrier has to project it separately.
        status.scene_load = CadSceneLoad::from_render_diagnostics(&self.core.render.diagnostics());
        // One open pipeline (ADR-0030 D9): while the connector import is live it
        // *is* the current stage, and the document is not ready to write yet.
        if let Some(import) = status.import_progress.as_ref() {
            status.open_progress = Some(CadOpenProgress::from_import(import));
            status.document_ready = false;
        }
        // The opened source's connector provenance (ADR-0041 D5), read from the
        // document's own import report — the record a successful publish wrote
        // and New/Close/`install_snapshot` clear. Never derived from `label`
        // (extension sniffing is what this replaces): a public-spec connector,
        // a blank document and a native `.ymodel` all stay absent.
        status.opened_source = self
            .core
            .controller
            .borrow()
            .opened_source()
            .map(OpenedSource::from_app);
        // ADR-0053 D2: the interface domain, from the document's own header (or
        // the conservative derivation). `None` without a document: the chrome's
        // document-less preview is a UI state, never a host claim.
        status.application_domain = self
            .core
            .effective_application_domain()
            .map(|domain| domain.as_str().to_string());
        // The session's 3D body style token (`VSCURRENT`); session state only,
        // so it is present even without a document (the panel is disabled then by
        // the status' document gate, not by hiding this fact).
        status.visual_style = Some(
            self.core
                .controller
                .borrow()
                .session
                .view_extras
                .visual_style
                .name()
                .to_string(),
        );
        // The session view detail level (`DETAIL`); session state only, so it
        // is present even without a document. The stable lower-case token is
        // what the BIM view bar highlights; the default is `medium`.
        status.detail_level = Some(
            self.core
                .controller
                .borrow()
                .session
                .view_extras
                .detail_level()
                .as_token()
                .to_string(),
        );
        // The persisted canvas anti-aliasing mode (`view.msaa.mode`): the
        // effective settings token verbatim, never a UI-side default.
        status.msaa_mode = Some(msaa_mode);
        // The document's shared guide style (`GUIDE STYLE`); absent without a
        // document. Read from the guide table itself, never a UI default.
        status.guide_style = drawing.as_ref().map(|database| {
            let style = database.guides().style();
            CadGuideStyle {
                color: style.color,
                dashed: style.dashed,
            }
        });
        // The session EDGES token: body edge overlay visibility.
        status.body_edges = Some(
            self.core
                .controller
                .borrow()
                .session
                .drafting_extras
                .body_edges(),
        );
        status.body_edge_color = self
            .core
            .controller
            .borrow()
            .session
            .drafting_extras
            .edge_color();
        // The session current-property tokens for the Properties palette's
        // no-selection state; absent without a document.
        status.current_properties = drawing.as_ref().map(|database| {
            let controller = self.core.controller.borrow();
            let extras = &controller.session.drafting_extras;
            let linetype = extras.current_linetype().to_string();
            let mut linetype_options = vec!["ByLayer".to_string(), "ByBlock".to_string()];
            for entry in database.linetypes() {
                if !linetype_options.iter().any(|name| name == &entry.name) {
                    linetype_options.push(entry.name.clone());
                }
            }
            // The active 2D viewport's real visible extent: the camera target
            // (including its world Z) and the logical pixel size times the
            // camera's world-per-pixel. A 3D/perspective or non-finite viewport
            // projects `None` (the block is omitted, never fabricated).
            let viewport = controller
                .application
                .workspace
                .viewports
                .get(&controller.viewport_id);
            let view_camera = viewport.and_then(|viewport| viewport.camera.camera2d_params().ok());
            let view_size = viewport
                .map(|viewport| viewport.logical_size)
                .unwrap_or([0.0, 0.0]);
            let text_style_options: Vec<String> =
                database.styles().map(|style| style.name.clone()).collect();
            let text_height = controller
                .session
                .tool_parameter(cad_app::ToolParameter::TextHeight)
                .number()
                .filter(|height| height.is_finite() && *height > 0.0);
            CadCurrentProperties {
                color_aci: extras.current_color(),
                linetype,
                linetype_options,
                lineweight: extras.current_lineweight().to_string(),
                lineweight_options: cad_app::property_value::lineweight_options(),
                transparency: extras.current_transparency().to_string(),
                transparency_options: cad_app::property_value::transparency_options(),
                linetype_scale: database.linetype_scale(),
                text_style: extras.current_text_style().to_string(),
                text_style_options,
                text_height,
                view_extent: None,
            }
            .with_view_extent(view_camera, view_size)
        });
        // The document's own UNITS settings, projected once for the readouts.
        // `None` without a document; never a UI-side default.
        status.units = self
            .core
            .controller
            .borrow()
            .document_units()
            .map(|(units, display)| CadUnits::from_parts(&units, &display));
        status.document_properties = drawing
            .as_deref()
            .map(|database| CadDocumentProperties::from_metadata(database.document_metadata()))
            .unwrap_or_default();
        // The session's current DIMSTYLE, or absent without a document. The
        // stored table rows are projected against that current name so the
        // Dimension Style Manager can flag the current row without guessing.
        let current_dim_style = if drawing.is_some() {
            let current = self
                .core
                .controller
                .borrow()
                .session
                .current_dim_style_name()
                .to_string();
            status.dim_style = Some(current.clone());
            Some(current)
        } else {
            None
        };
        status.ucs_named = ucs_named;
        status.runtime_aliases = runtime_aliases;
        status.system_variables = system_variables;
        status.table_style = table_style;
        status.table_cell = table_cell;
        status.scales = scales;
        status.active_scale = active_scale;
        status.multiline_styles = multiline_styles;
        // One pass over the stored entities supplies the real usage counts for
        // all three style tables (model space, paper layouts and block
        // definitions; see `cad_app::style_usage::style_usage_counts`). Older
        // hosts omit the per-row `inUse`/`usageCount` keys; the chrome then
        // keeps the Styles in Use filter pending instead of guessing.
        let style_usage = drawing
            .as_deref()
            .map(cad_app::style_usage::style_usage_counts);
        status.dim_styles = drawing
            .as_deref()
            .map(|database| {
                let current = current_dim_style.as_deref().unwrap_or("");
                database
                    .dim_styles()
                    .map(|style| {
                        let usage_count = style_usage
                            .as_ref()
                            .map(|counts| counts.dimension_style_usage(&style.name))
                            .unwrap_or(0);
                        CadDimStyleStatus::from_style(style, current, usage_count)
                    })
                    .collect()
            })
            .unwrap_or_default();
        // The stored MLEADERSTYLE rows, projected against the session's current
        // multileader style for the Multileader Style Manager.
        if drawing.is_some() {
            let current = self
                .core
                .controller
                .borrow()
                .session
                .current_mleader_style_name()
                .to_string();
            status.mleader_styles = drawing
                .as_deref()
                .map(|database| {
                    database
                        .mleader_styles()
                        .map(|style| {
                            let usage_count = style_usage
                                .as_ref()
                                .map(|counts| counts.multileader_style_usage(&style.name))
                                .unwrap_or(0);
                            CadMLeaderStyleStatus::from_style(style, &current, usage_count)
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
        status.text_styles = drawing
            .as_deref()
            .map(|database| {
                database
                    .styles()
                    .map(|style| {
                        let usage_count = style_usage
                            .as_ref()
                            .map(|counts| counts.text_style_usage(style.id))
                            .unwrap_or(0);
                        CadTextStyleStatus::from_style(
                            style,
                            &database.style_attributes(style.id),
                            usage_count,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        // The host's real font report for the Text Style dialog's font list:
        // additive optional block, absent only when the session cannot report.
        status.fonts = self.fonts().ok();
        // The authoritative xref rows projected above: always carried, never
        // omitted, and empty for a document that declares none.
        status.references = references;
        status.blocks = blocks;
        // The block-attribute read model: every block definition that owns an
        // `ATTDEF` and, when exactly one direct top-level `INSERT` is selected,
        // that reference's stored values. Both come from the `cad-app` pure
        // projection (never a UI-side derivation); a session without a drawing
        // omits the key entirely.
        let apply_existing = self.attribute_apply_existing.get();
        status.block_attributes = drawing.as_deref().map(|database| {
            let controller = self.core.controller.borrow();
            CadBlockAttributes::from_projection(
                cad_app::block_attribute_status::block_attribute_blocks(
                    database,
                    controller.active_space(),
                ),
                cad_app::block_attribute_status::selected_insert_attributes(
                    database,
                    controller.document_id,
                    controller.selection().refs(),
                ),
                apply_existing,
            )
        });
        // The selected hatch's stored state for the Hatch Edit dialog: projected
        // only when the selection is exactly one directly addressable `HATCH`
        // (the `cad-app` pure projection decides; the snapshot never infers it),
        // so every other status omits the key entirely.
        status.hatch_edit = drawing
            .as_deref()
            .and_then(|database| {
                let controller = self.core.controller.borrow();
                cad_app::hatch_edit_status::selected_hatch_edit(
                    database,
                    controller.document_id,
                    controller.selection().refs(),
                )
            })
            .map(CadHatchEdit::from_projection);
        status.groups = groups;
        status.views = views;
        status.source_surfaces = source_surfaces;
        status.levels = levels;
        // The document's `assembly` category BIM elements in ascending
        // EntityId order; always an array on the wire (empty when there is no
        // document or no assembly).
        status.assemblies = assemblies;
        status.bim_families = bim_families;
        status.images = images;
        // The document-level active project workset (`tables/worksets.json`
        // active name), or absent when the drawing stores no worksets record
        // (or no document). The BIM status bar shows it as a live readout;
        // nothing is derived in the UI.
        status.active_workset = active_workset;
        // The document's ordered project workset list (`tables/worksets.json`
        // `worksets`), or absent without a worksets record/document. The BIM
        // status bar offers the active-workset selector from it.
        status.worksets = worksets;
        // The document's view-template names (`tables/view-templates.json`
        // rows, sorted by name), or absent without a table/document. The BIM
        // View Templates panel lists them from this projection.
        status.view_templates = view_templates;
        // The document's view-filter names (`tables/view-filters.json` rows,
        // sorted by name), or absent without a table/document. The BIM View
        // Filters panel lists them from this projection.
        status.view_filters = view_filters;
        // The session's active view-filter names (sorted, unique), or absent
        // when no filter is active. The BIM View Filters panel highlights the
        // active rows from this session projection.
        status.active_view_filters = active_view_filters;
        // The document's keynote library (`tables/keynote-library.json` rows,
        // sorted by key, `key = text`), or absent without a table/document.
        // The BIM Keynote Library panel lists them from this projection.
        status.keynote_library = keynote_library;
        // The document's project information (`tables/project-info.json`), or
        // absent without a non-empty record/document. Unset nested fields stay
        // omitted on the wire.
        status.project_info = project_info;
        // The document's global parameters (`tables/global-parameters.json`
        // rows, sorted by name, `name = value`), or absent without a
        // table/document. The BIM Global Parameters panel lists them from this
        // projection.
        status.global_parameters = global_parameters;
        // The document's active design option (`tables/design-options.json`
        // active name), or absent when the drawing stores no design options
        // record (or no document). The BIM status bar shows it as a live
        // readout; nothing is derived in the UI.
        status.active_design_option = active_design_option;
        // The document's ordered design option list (`tables/design-options.json`
        // `options`), or absent without a design options record/document. The
        // BIM status bar offers the option selector from it.
        status.design_options = design_options;
        // The document weldment profile catalog (`tables/weldment-profiles.json`),
        // projected from the session in insertion order; empty (and omitted from
        // the wire) without a document or a defined profile.
        status.weld_profiles = if has_document {
            self.core
                .controller
                .borrow()
                .session
                .weld_profiles
                .iter()
                .map(CadWeldProfileStatus::from_profile)
                .collect()
        } else {
            Vec::new()
        };
        // The real bounded command echo (observational only). Cleared by the host
        // on a verified document replacement, so this never mixes drawings.
        status.command_log = self
            .core
            .command_log_entries()
            .iter()
            .map(CadCommandLogEntry::from_host)
            .collect();
        // The two chrome-facing session tokens: the text-screen window and the
        // status-bar tray are chrome surfaces that read the session's own flags,
        // so the wire carries them instead of the chrome keeping a local mirror.
        {
            let controller = self.core.controller.borrow();
            status.text_screen = controller.session.drafting_extras.text_screen();
            status.tray_settings = controller.session.drafting_extras.traysettings();
        }
        // The two FIND dialog switches the host models (`FINDMATCH` and
        // `FINDINCLUDE`), projected only with a document (the same gate as the
        // other drawing-scoped session surfaces); the wire omits the block
        // otherwise and the chrome disables the switches instead of guessing.
        status.find_options = has_document.then(|| {
            let controller = self.core.controller.borrow();
            let extras = &controller.session.drafting_extras;
            CadFindOptions {
                match_case: extras.find_match_case(),
                include_blocks: extras.find_include(),
            }
        });
        // The session-scoped **Flag** tool parameters (`cad_status.toolParameters`).
        // A live session always publishes the real stored values — the documented
        // defaults before any write — so a command-scoped switch such as
        // INTERFERE's `interfereCreate` has a host echo even with no active
        // capture (`tool` is `None`). NEW/CLOSE rebuild the session, so the block
        // naturally returns to the defaults; only a status assembled without a
        // session (`unsupported_status`) omits it.
        status.tool_parameters = Some(CadToolParameters::project(
            &self.core.controller.borrow().session,
        ));
        status.constraint_glyphs = self.constraint_glyphs();
        status.constraint_count = self
            .core
            .controller
            .borrow()
            .session
            .constraint_relations
            .len();
        status
    }
}
