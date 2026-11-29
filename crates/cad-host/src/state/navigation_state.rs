#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    pub(crate) fn navigation_state(&self) -> CadResult<NavigationState> {
        let c = self.controller.borrow();
        let viewport = c
            .application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .ok_or(CadError::Cancelled)?;
        let hints = c.snap_hints_near_cursor()?;
        Ok(NavigationState {
            viewport: c.viewport_id,
            camera: viewport.camera,
            // Follow the session view mode, not the camera projection, so a 3D
            // orthographic view reports `ThreeD` consistently with the snapshot.
            mode: viewport.view_mode.kind(),
            space: c.session.active_space.clone(),
            snap_hints: hints
                .into_iter()
                .map(|hint| SnapHint {
                    // The snap engine's own stable, locale-independent key
                    // (never a `Debug`-derived spelling).
                    kind: hint.kind.as_str().to_string(),
                    point: hint.point,
                    space: hint.space,
                    source: hint.source,
                    secondary: hint.secondary,
                    precision: hint.precision,
                    logical_pixel_distance: hint.logical_pixel_distance,
                })
                .collect(),
        })
    }

    pub(crate) fn full_state(&self) -> CadResult<HostState> {
        let loading = self.loading();
        let import_progress = self.import_snapshot();
        let c = self.controller.borrow();
        let drawing = c.drawing().ok_or(CadError::Cancelled)?;
        let layers = c.layer_rows()?;
        let selection_properties = c.selection_properties()?;
        let import = c.last_import_report.as_ref().map(|report| ImportState {
            identity: report.identity.clone(),
            capabilities: report
                .capabilities
                .iter()
                .map(|item| RawEntityCapability {
                    type_key: item.type_key.clone(),
                    read: item.read,
                    semantic: item.semantic,
                    render: item.render,
                    pick: item.pick,
                    measure: item.measure,
                })
                .collect(),
            completeness: report.completeness.clone(),
            diagnostics: report.diagnostics.clone(),
            parse_ms: report.parse_ms,
        });
        let mut diagnostics: Vec<RawDiagnostic> = c
            .last_import_report
            .as_ref()
            .into_iter()
            .flat_map(|report| report.diagnostics.iter())
            .map(|diagnostic| RawDiagnostic {
                object: diagnostic.object,
                code: diagnostic.code.clone(),
                message: diagnostic.message.clone(),
                severity: None,
                completeness: None,
                parameters: Vec::<RawDiagnosticParameter>::new(),
            })
            .collect();
        // Raster images that did not resolve (missing file) or could not decode
        // are document-level `resource.missing` diagnostics, never a silent
        // drop. Only the stable code and the raw key travel here — the UI drawer
        // localizes them; the host carries no prose.
        if let Some(report) = self.last_image_report.borrow().as_ref() {
            for key in report.unresolved.iter().chain(report.failed.iter()) {
                diagnostics.push(RawDiagnostic {
                    object: None,
                    code: cad_diagnostics::model::codes::RESOURCE_MISSING.to_string(),
                    // No source message exists for a synthesized resource
                    // diagnostic; the drawer resolves `code` through its catalog.
                    message: String::new(),
                    // Mirrors the pre-decoupling `DiagnosticReason::missing`
                    // semantics exactly: an error-severity, `Missing` reason, so
                    // the UI drawer folds it into its completeness summary.
                    severity: Some(cad_engine::protocol::DiagnosticSeverity::Error),
                    completeness: Some(cad_domain::Completeness::Missing(Vec::new())),
                    parameters: vec![RawDiagnosticParameter::Key(key.clone())],
                });
            }
        }
        let document = c
            .application
            .workspace
            .documents
            .get(&c.document_id)
            .ok_or(CadError::Cancelled)?;
        Ok(HostState {
            capabilities: HostCapabilitiesState {
                open: self.capabilities.open
                    && (!self.options.headless || self.options.drawing.is_some())
                    && !loading,
                new: self.capabilities.new && !loading,
                save: self.capabilities.save && !loading,
                plot: self.capabilities.plot && !loading,
            },
            document_name: c.document_name_hint.clone(),
            mode: c.mode(),
            history: c.history_availability(),
            layer_rows: layers,
            selection_properties,
            layouts: cad_app::render_scene::layout_descriptors(&drawing),
            active_space: c.session.active_space.clone(),
            draw_preview: c.session.draw_preview(),
            // `Some` only while a drawing tool is actively capturing; idle must
            // not fall back to a synthetic `Line`.
            selected_draw_kind: match &c.session.tool {
                ToolState::Drawing(capture) => Some(capture.tool.kind()),
                _ => None,
            },
            measurement_preview: c.measurement_preview(),
            selected_measurement_kind: c.session.selected_measurement_kind(),
            // The document's real unit context (unknown units stay "drawing
            // units"); only a missing document would be `None`, and `full_state`
            // already refuses without one.
            units: Some(document.units.clone()),
            import_progress,
            diagnostics,
            import,
            resources: ResourceState {
                fonts: None,
                images: self.last_image_report.borrow().as_ref().map(|r| {
                    cad_engine::protocol::ImageResourceState {
                        requested: r.requested.clone(),
                        loaded: r.loaded.clone(),
                        unresolved: r.unresolved.clone(),
                        failed: r.failed.clone(),
                        bytes: r.bytes,
                    }
                }),
                proxy: None,
                references: Some(document.resource_keys.clone()),
                images_modeled: true,
            },
        })
    }

    pub fn push(&self) -> CadResult<()> {
        self.full_dirty.set(true);
        self.take_updates().map(|_| ())
    }

    pub fn push_navigation(&self) -> CadResult<()> {
        self.navigation_dirty.set(true);
        self.take_updates().map(|_| ())
    }
}
