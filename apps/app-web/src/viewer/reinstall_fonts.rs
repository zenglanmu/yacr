impl Session {

    pub fn reinstall_fonts(&mut self) -> Result<(), String> {
        let Some(package) = crate::fonts::current() else {
            return Err("font.package_missing: no font package was installed".to_string());
        };
        let Some(database) = self.database.clone() else {
            return Err("font.no_session: no document is open".to_string());
        };
        let requested = cad_platform::fonts::requested_fonts(&database);
        let text_needed = cad_platform::fonts::needs_text_shaping(&database);
        let locale = TextLocale::from_code_page(database.code_page());
        let (engine, report) =
            crate::fonts::load_package(package.as_ref(), &requested, text_needed, locale)
                .map_err(|error| format!("font.reinstall_failed: {error}"))?;
        let (mut delta, images, image_report) = document::rebuild_scene(&database, engine.clone())
            .map_err(|failure| format!("font.reinstall_failed: {}", failure.describe()))?;
        let image_issue = document::image_issue(&image_report);
        let Some(renderer) = self.renderer.as_mut() else {
            return Err("font.no_session: no renderer is attached".to_string());
        };
        let label = self.label.clone().unwrap_or_else(|| "drawing".to_string());
        let outcome = upload_scene(renderer, &label, &mut delta, images.as_ref())
            .map_err(|failure| format!("font.reinstall_failed: {}", failure.describe()))?;
        self.batches = outcome.batches;
        self.images = outcome.images;
        self.upload_chunks = outcome.chunks;
        self.peak_batches_per_chunk = outcome.peak_batches_per_chunk;
        self.image_issue = document::merge_issue(image_issue, outcome.image_issue);
        self.fonts = engine;
        self.font_report = Some(report);
        self.requested_fonts = requested;
        self.text_needed = text_needed;
        self.locale = locale;
        self.font_issue = None;
        self.apply_selection_flags();
        self.render_and_present()
            .map_err(|failure| format!("font.reinstall_failed: {}", failure.describe()))?;
        Ok(())
    }

    pub fn selection_json(&self) -> Value {
        status::selection_value(self.database.as_deref(), &self.selection)
    }

    pub fn status_value(&self) -> Value {
        let info = self.presenter.adapter_info();
        let error = self
            .last_error
            .as_ref()
            .map(|failure| failure.message.clone())
            .or_else(|| self.font_issue.clone())
            .or_else(|| self.image_issue.clone());
        let camera = self
            .camera
            .camera2d_params()
            .ok()
            .map(|params| ([params.center.x, params.center.y], params.world_per_px));
        let facts = StatusFacts {
            document_label: self.label.as_deref(),
            entity_count: self.database.as_ref().map(|db| db.entity_count() as u64),
            error: error.as_deref(),
            can_fit: self.database.is_some() && self.bounds.is_some(),
            backend: Some("webgl2"),
            adapter: Some(info.name.as_str()),
            camera,
            selection: self.selection_json(),
            cursor_world: self.cursor_world,
            import_count: self.import_count,
            frame_count: self.presenter.presented_frames(),
            theme: &self.theme,
        };
        status::status_value(&facts)
    }

    pub fn canvas_status_value(&self) -> Value {
        let info = self.presenter.adapter_info();
        let (width, height) = self.presenter.surface_size();
        let mut value = json!({
            "ok": self.last_error.is_none(),
            "backend": info.backend,
            "adapter_name": info.name,
            "format": format!("{:?}", info.format),
            "target": info.target.as_str(),
            "isolation": if info.target.is_worker() {
                crate::capability::ISOLATION_WORKER
            } else {
                crate::capability::ISOLATION_MAIN_THREAD
            },
            "physical": [width, height],
            "css": [self.metrics.css.0, self.metrics.css.1],
            "dpr": self.metrics.dpr,
            "label": self.label,
            "bytes": self.bytes,
            "batches": self.batches,
            "images": self.images,
            "draws": self.draws,
            "presented": self.presenter.presented_frames(),
            "configure_count": self.presenter.configure_count(),
            "world_per_px": self.world_per_px(),
            "import_ms": self.import_ms,
            "upload_chunks": self.upload_chunks,
            "peak_batches_per_chunk": self.peak_batches_per_chunk,
            "heap_after_open": self.heap_after_open,
            "db_retained": self.database.is_some(),
            "bounds_retained": self.bounds.is_some(),
            "entityCount": self.database.as_ref().map(|db| db.entity_count() as u64),
            "readOnly": true,
        });
        if let Some(failure) = &self.last_error {
            value["step"] = json!(failure.step);
            value["error"] = json!(failure.message);
            if failure.step == STEP_WEBGL2 {
                value["marker"] = json!(WEBGL2_MARKER);
            }
            if let Some(refusal) = &failure.budget {
                value["budget"] = json!({
                    "name": refusal.name,
                    "limit_bytes": refusal.limit_bytes,
                    "measured_bytes": refusal.measured_bytes,
                });
            }
        } else if let Some(issue) = &self.font_issue {
            value["step"] = json!("session");
            value["error"] = json!(issue);
        } else if let Some(issue) = &self.image_issue {
            value["step"] = json!("session");
            value["error"] = json!(issue);
        }
        value
    }

    pub fn document_value(&self) -> Value {
        let ok = self.last_error.is_none() && self.database.is_some();
        json!({
            "ok": ok,
            "label": self.label,
            "batches": self.batches,
            "images": self.images,
            "draws": self.draws,
            "presented": self.presenter.presented_frames(),
            "bytes": self.bytes,
            "entityCount": self.database.as_ref().map(|db| db.entity_count() as u64),
            "import_ms": self.import_ms,
            "wasm_heap_bytes": wasm_heap_bytes(),
            "heap_after_open": self.heap_after_open,
            "upload_chunks": self.upload_chunks,
            "peak_batches_per_chunk": self.peak_batches_per_chunk,
            "db_retained": self.database.is_some(),
        })
    }
}
