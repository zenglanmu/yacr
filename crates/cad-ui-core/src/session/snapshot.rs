//! The `cad_status` snapshot assembler.
//!
//! Split out of `session/mod.rs` for the code-size gate. The public path is
//! unchanged (`CadSession::snapshot`); this module only reads already-derived
//! state and never mutates the database, history or a preference.

use super::status::{CadBomColumn, CadBomDerivedColumn, CadBomRow, CadDrawingBom};
use super::*;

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
        let (drawing, label, camera, selection, layouts, active_space, drawing_bom, view) = {
            let c = self.core.controller.borrow();
            let drawing = c.drawing();
            let label = c.document_name_hint.clone();
            let camera = c
                .application
                .workspace
                .viewports
                .get(&c.viewport_id)
                .and_then(|viewport| viewport.camera.camera2d_params().ok())
                .and_then(camera_status);
            // The real current selection, read from the authoritative
            // controller each time the snapshot is built. Without a document
            // there is no property source, so only the real ref count travels
            // (never an omitted block and never fabricated rows).
            let selection = c
                .selection_properties()
                .map(|properties| CadSelection::from_properties(&properties))
                .unwrap_or_else(|_| CadSelection::refs_only(c.selection().len()));
            // One tab per **paper-space** layout, in the authoritative
            // descriptor order. The synthetic `LayoutId(0)` "Model" descriptor
            // is filtered out: model space is its own tab, represented by
            // `CadActiveSpace::Model`, not a paper sheet.
            let layouts: Vec<CadLayoutTab> = drawing
                .as_ref()
                .map(|database| {
                    cad_app::render_scene::layout_descriptors(database.as_ref())
                        .into_iter()
                        .filter(|descriptor| descriptor.id.0 != 0)
                        .map(|descriptor| {
                            let title_fields =
                                cad_app::drawing_title_fields(database.as_ref(), descriptor.id)
                                    .into_iter()
                                    .map(|value| CadTitleField {
                                        field: value.field,
                                        value: value.value,
                                    })
                                    .collect();
                            CadLayoutTab::new(
                                descriptor.id.0,
                                descriptor.name,
                                descriptor.supported,
                                descriptor.reason,
                                descriptor.viewport_count,
                            )
                            .with_title_fields(title_fields)
                        })
                        .collect()
                })
                .unwrap_or_default();
            // The session's real active space through the controller's pure
            // getter — the one projection point, never a UI-side "current tab".
            let active_space = CadActiveSpace::from_space_id(&c.active_space());
            let active_layout = match c.active_space() {
                cad_domain::SpaceId::Paper(layout) => Some(layout),
                _ => None,
            };
            let drawing_bom = c
                .session
                .drawing_bom
                .iter()
                .find(|table| Some(table.sheet) == active_layout)
                .map(|table| CadDrawingBom {
                    sheet: table.sheet.0,
                    rows: table
                        .rows
                        .iter()
                        .map(|row| CadBomRow {
                            item: row.item,
                            part: row.part.clone(),
                            quantity: row.quantity,
                            derived: c
                                .session
                                .bom_derived
                                .iter()
                                .filter_map(|column| {
                                    column
                                        .value(row)
                                        .map(|value| (column.key.clone(), format!("{value:.2}")))
                                })
                                .collect(),
                            values: row.values.clone(),
                        })
                        .collect(),
                    headers: table.template.headers.clone(),
                    widths: table.template.widths,
                    text_height: table.template.text_height,
                    templates: c
                        .session
                        .bom_templates
                        .iter()
                        .map(|preset| preset.name.clone())
                        .collect(),
                    derived_columns: c
                        .session
                        .bom_derived
                        .iter()
                        .map(|column| CadBomDerivedColumn {
                            key: column.key.clone(),
                            header: column.header.clone(),
                            width: cad_app::DEFAULT_DERIVED_WIDTH,
                            source: column.source.clone(),
                        })
                        .collect(),
                    extra_columns: c
                        .session
                        .bom_columns
                        .iter()
                        .map(|column| CadBomColumn {
                            key: column.key.clone(),
                            header: column.header.clone(),
                            width: table
                                .template
                                .extra_widths
                                .get(&column.key)
                                .copied()
                                .unwrap_or(cad_app::DEFAULT_EXTRA_WIDTH),
                        })
                        .collect(),
                    rollup: table.rollup,
                    sources: table.sources.len(),
                });
            // The current view's real orientation: the host's observation mode,
            // the camera's real projection and its world basis. Only a fully
            // finite basis is reported; otherwise `null` (never a fabricated
            // orientation). A 2D plan view is a real orthographic camera, so it
            // reports its basis like any other view.
            let view = c
                .application
                .workspace
                .viewports
                .get(&c.viewport_id)
                .and_then(|viewport| {
                    let finite = |point: cad_domain::Point3| {
                        point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
                    };
                    let camera = viewport.camera;
                    if !(finite(camera.eye) && finite(camera.target) && finite(camera.up)) {
                        return None;
                    }
                    let mode = match viewport.view_mode.kind() {
                        cad_app::ProjectionKind::TwoD => "2d",
                        cad_app::ProjectionKind::ThreeD => "3d",
                    };
                    let projection = match camera.projection {
                        cad_app::Projection::Orthographic { .. } => "orthographic",
                        cad_app::Projection::Perspective { .. } => "perspective",
                    };
                    Some(CadViewOrientation {
                        mode: mode.to_string(),
                        projection: projection.to_string(),
                        eye: [camera.eye.x, camera.eye.y, camera.eye.z],
                        target: [camera.target.x, camera.target.y, camera.target.z],
                        up: [camera.up.x, camera.up.y, camera.up.z],
                    })
                });
            (
                drawing,
                label,
                camera,
                selection,
                layouts,
                active_space,
                drawing_bom,
                view,
            )
        };
        // The host's persisted theme and navigation switches, read from the one
        // settings projection (never a second derivation).
        let settings = self.core.settings();
        let navigation = CadNavigation {
            navbar_visible: settings.navbar_visible,
            view_cube_display: settings.navvcube_display,
            view_cube_in_2d: settings.view_cube_in_2d,
            view_cube_in_3d: settings.view_cube_in_3d,
            orbit_sensitivity_percent: settings.orbit_sensitivity_percent,
        };
        let theme = settings.theme;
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
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let groups: Vec<CadGroupStatus> = drawing
            .as_deref()
            .map(|database| database.groups().map(CadGroupStatus::from_group).collect())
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
            drawing_bom,
            theme,
            view,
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
        // Real live open progress (running only) from the host snapshot, so the
        // chrome can show a determinate/indeterminate bar without inventing data.
        status.import_progress = self
            .core
            .import_snapshot()
            .as_ref()
            .and_then(CadImportProgress::from_snapshot);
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
        // The document's own UNITS settings, projected once for the readouts.
        // `None` without a document; never a UI-side default.
        status.units = self
            .core
            .controller
            .borrow()
            .document_units()
            .map(|(units, display)| CadUnits::from_parts(&units, &display));
        // The authoritative xref rows projected above: always carried, never
        // omitted, and empty for a document that declares none.
        status.references = references;
        status.blocks = blocks;
        status.groups = groups;
        status.images = images;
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

    /// Project the session's persisted 2D relations to normalized glyph anchors.
    ///
    /// A relation with no resolvable LINE (stale id, non-line geometry) is
    /// skipped: the table loader refuses malformed rows, and this projector must
    /// never invent a location. A point outside the viewport is skipped too.
    fn constraint_glyphs(&self) -> Vec<super::status::CadConstraintGlyph> {
        let controller = self.core.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return Vec::new();
        };
        let Some(viewport) = controller
            .application
            .workspace
            .viewports
            .get(&controller.viewport_id)
        else {
            return Vec::new();
        };
        let size = viewport.logical_size;
        if !(size[0] > 0.0 && size[1] > 0.0) {
            return Vec::new();
        }
        let mut glyphs = Vec::new();
        for relation in &controller.session.constraint_relations {
            if matches!(
                relation.kind,
                cad_app::SketchConstraint::CoordinateXPoint
                    | cad_app::SketchConstraint::CoordinateYPoint
            ) {
                let Some(entity) = drawing.entity(relation.entities[0]) else {
                    continue;
                };
                let cad_domain::SemanticGeometry::Point(position) = &entity.geometry else {
                    continue;
                };
                let Some([x, y]) = viewport.camera.world_to_screen(*position, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                let text = relation
                    .value
                    .filter(|value| value.is_finite())
                    .map(|value| {
                        let label = dimension_label(value);
                        if relation.kind == cad_app::SketchConstraint::CoordinateXPoint {
                            format!("X{label}")
                        } else {
                            format!("Y{label}")
                        }
                    });
                glyphs.push(super::status::CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text,
                });
                continue;
            }
            if matches!(
                relation.kind,
                cad_app::SketchConstraint::Radius | cad_app::SketchConstraint::Diameter
            ) {
                let Some(entity) = drawing.entity(relation.entities[0]) else {
                    continue;
                };
                let (center, radius) = match &entity.geometry {
                    cad_domain::SemanticGeometry::Circle { center, radius, .. }
                    | cad_domain::SemanticGeometry::Arc { center, radius, .. } => {
                        (*center, *radius)
                    }
                    _ => continue,
                };
                // Put the radial label above the circle: the right side can
                // collide with equal/parallel anchors at the sketch centre.
                let anchor = cad_domain::Point3 {
                    x: center.x,
                    y: center.y + radius * 1.06,
                    z: center.z,
                };
                let Some([x, y]) = viewport.camera.world_to_screen(anchor, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                let text = relation
                    .value
                    .filter(|value| value.is_finite())
                    .map(|value| {
                        let label = dimension_label(value);
                        if relation.kind == cad_app::SketchConstraint::Radius {
                            format!("R{label}")
                        } else {
                            format!("⌀{label}")
                        }
                    });
                glyphs.push(super::status::CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text,
                });
                continue;
            }
            let mut lines = Vec::new();
            for id in &relation.entities {
                let Some(entity) = drawing.entity(*id) else {
                    continue;
                };
                let cad_domain::SemanticGeometry::Line { start, end } = &entity.geometry else {
                    continue;
                };
                lines.push((*start, *end));
            }
            if lines.is_empty() {
                continue;
            }
            let kind = relation.kind.token();
            // A coincidence belongs at the joint, not at either line's centre:
            // choose the nearest endpoint pair. Other relations average the
            // line anchors; a horizontal glyph sits a quarter along the line so
            // the top one stays clear of the floating view toolbar.
            let anchor = if matches!(kind, "COORDX" | "COORDY" | "COORDXEND" | "COORDYEND")
                && lines.len() == 1
            {
                if matches!(kind, "COORDXEND" | "COORDYEND") {
                    lines[0].1
                } else {
                    lines[0].0
                }
            } else if kind == "ANGULAR" && lines.len() == 2 {
                // An angle dimension belongs at its vertex. Put the label a
                // third of the way from the intersection toward the middle of
                // the two segments so it stays inside the corner and off the
                // coincident badge that may already sit on the vertex.
                let midpoints = lines
                    .iter()
                    .map(|(start, end)| cad_domain::Point3 {
                        x: (start.x + end.x) * 0.5,
                        y: (start.y + end.y) * 0.5,
                        z: (start.z + end.z) * 0.5,
                    })
                    .collect::<Vec<_>>();
                let center = cad_domain::Point3 {
                    x: (midpoints[0].x + midpoints[1].x) * 0.5,
                    y: (midpoints[0].y + midpoints[1].y) * 0.5,
                    z: (midpoints[0].z + midpoints[1].z) * 0.5,
                };
                match line_intersection(lines[0], lines[1]) {
                    Some(vertex) => cad_domain::Point3 {
                        x: vertex.x + (center.x - vertex.x) * 0.35,
                        y: vertex.y + (center.y - vertex.y) * 0.35,
                        z: vertex.z + (center.z - vertex.z) * 0.35,
                    },
                    None => center,
                }
            } else if kind == "COINCIDENT" && lines.len() == 2 {
                let mut best = (lines[0].0, lines[1].0);
                let mut best_distance = point_distance(best.0, best.1);
                for (left, right) in [
                    (lines[0].0, lines[1].1),
                    (lines[0].1, lines[1].0),
                    (lines[0].1, lines[1].1),
                ] {
                    let candidate = point_distance(left, right);
                    if candidate < best_distance {
                        best_distance = candidate;
                        best = (left, right);
                    }
                }
                cad_domain::Point3 {
                    x: (best.0.x + best.1.x) * 0.5,
                    y: (best.0.y + best.1.y) * 0.5,
                    z: (best.0.z + best.1.z) * 0.5,
                }
            } else {
                let mut sum = cad_domain::Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                };
                for (start, end) in &lines {
                    let t = match kind {
                        "HORIZONTAL" => 0.25,
                        "HDIST" => 1.0 / 3.0,
                        "VDIST" => 2.0 / 3.0,
                        _ => 0.5,
                    };
                    sum.x += start.x + (end.x - start.x) * t;
                    sum.y += start.y + (end.y - start.y) * t;
                    sum.z += start.z + (end.z - start.z) * t;
                }
                cad_domain::Point3 {
                    x: sum.x / lines.len() as f64,
                    y: sum.y / lines.len() as f64,
                    z: sum.z / lines.len() as f64,
                }
            };
            let Some([x, y]) = viewport.camera.world_to_screen(anchor, size) else {
                continue;
            };
            let fx = x / size[0];
            let fy = y / size[1];
            if !(fx.is_finite() && fy.is_finite()) {
                continue;
            }
            // An anchor outside the viewport is skipped, never clamped onto the
            // border: a badge at the edge would claim a relation is visible when
            // its geometry is not.
            if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                continue;
            }
            glyphs.push(super::status::CadConstraintGlyph {
                kind: kind.to_string(),
                x: fx,
                y: fy,
                text: match kind {
                    "LENGTH" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(dimension_label),
                    "ANGULAR" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("{}°", dimension_label(value))),
                    "HDIST" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("H{}", dimension_label(value))),
                    "VDIST" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("V{}", dimension_label(value))),
                    "COORDX" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("X{}", dimension_label(value))),
                    "COORDY" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("Y{}", dimension_label(value))),
                    "COORDXEND" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("X{}", dimension_label(value))),
                    "COORDYEND" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("Y{}", dimension_label(value))),
                    _ => None,
                },
            });
            if glyphs.len() >= 64 {
                break;
            }
        }
        glyphs
    }
}

fn point_distance(a: cad_domain::Point3, b: cad_domain::Point3) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

/// A compact drawing-unit label for one driving dimension: two decimals at
/// most, no trailing zeros (`80`, `80.5`, `80.25`).
fn dimension_label(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

/// The XY intersection of two LINEs, when they are not parallel. The z is taken
/// from the first line: this is a label anchor, not a new geometric entity.
fn line_intersection(
    first: (cad_domain::Point3, cad_domain::Point3),
    second: (cad_domain::Point3, cad_domain::Point3),
) -> Option<cad_domain::Point3> {
    let (a0, a1) = first;
    let (b0, b1) = second;
    let d1 = [a1.x - a0.x, a1.y - a0.y];
    let d2 = [b1.x - b0.x, b1.y - b0.y];
    let denominator = d1[0] * d2[1] - d1[1] * d2[0];
    if denominator.abs() < 1e-9 {
        return None;
    }
    let offset = [b0.x - a0.x, b0.y - a0.y];
    let t = (offset[0] * d2[1] - offset[1] * d2[0]) / denominator;
    Some(cad_domain::Point3 {
        x: a0.x + d1[0] * t,
        y: a0.y + d1[1] * t,
        z: a0.z,
    })
}
