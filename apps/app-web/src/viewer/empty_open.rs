impl Session {
    pub fn empty(presenter: CanvasPresenter, metrics: Metrics) -> Self {
        Self {
            presenter,
            renderer: None,
            database: None,
            selection: SelectionSet::new(),
            camera: cad_app::Camera::top_view_2d(),
            bounds: None,
            metrics,
            label: None,
            bytes: 0,
            import_ms: -1.0,
            batches: 0,
            images: 0,
            draws: 0,
            upload_chunks: 0,
            peak_batches_per_chunk: 0,
            heap_after_open: None,
            import_count: 0,
            last_error: None,
            font_issue: None,
            image_issue: None,
            fonts: None,
            font_report: None,
            requested_fonts: Vec::new(),
            text_needed: false,
            locale: TextLocale::Latin,
            input: InputState::default(),
            cursor_world: None,
            theme: "dark".to_string(),
            format_notice_enabled: true,
        }
    }

    pub fn open(
        presenter: CanvasPresenter,
        metrics: Metrics,
        label: &str,
        bytes: &[u8],
    ) -> Result<Self, Failure> {
        if label.trim().is_empty() {
            return Err(Failure::new(
                STEP_INPUT,
                "open_bytes needs a non-empty label (the source file name)",
            ));
        }
        let prepared = prepare_document(label, bytes, [metrics.css.0, metrics.css.1])?;
        let mut renderer = Renderer::new(BackendPreference::WebGl2);
        let (device, queue) = presenter.device_queue();
        renderer
            .initialize_with_device(device, queue)
            .map_err(|error| Failure::new(STEP_DEVICE, format!("{label}: {error}")))?;
        let upload_started = ClockInstant::now();
        let mut loaded = prepared.loaded;
        let image_cache = loaded.images.clone();
        let outcome = upload_scene(
            &mut renderer,
            label,
            &mut loaded.delta,
            image_cache.as_ref(),
        )?;
        let upload_ms = upload_started.elapsed().as_secs_f64() * 1000.0;
        let requested = loaded.requested_fonts;
        let text_needed = loaded.text_needed;
        let locale = loaded.locale;
        let mut session = Self {
            presenter,
            renderer: Some(renderer),
            database: Some(loaded.database),
            selection: SelectionSet::new(),
            camera: loaded.camera,
            bounds: loaded.bounds,
            metrics,
            label: Some(label.to_string()),
            bytes: loaded.bytes,
            import_ms: loaded.import_ms + upload_ms,
            batches: outcome.batches,
            images: outcome.images,
            draws: 0,
            upload_chunks: outcome.chunks,
            peak_batches_per_chunk: outcome.peak_batches_per_chunk,
            heap_after_open: wasm_heap_bytes(),
            import_count: 1,
            last_error: None,
            font_issue: prepared.font_issue,
            image_issue: document::merge_issue(prepared.image_issue, outcome.image_issue),
            fonts: prepared.fonts,
            font_report: prepared.font_report,
            requested_fonts: requested,
            text_needed,
            locale,
            input: InputState::default(),
            cursor_world: None,
            theme: "dark".to_string(),
            format_notice_enabled: true,
        };
        session
            .render_and_present()
            .map_err(|failure| Failure::new(failure.step, failure.message))?;
        session.heap_after_open = wasm_heap_bytes();
        Ok(session)
    }

    pub fn replace_document(
        &mut self,
        label: &str,
        bytes: &[u8],
        metrics: Metrics,
    ) -> Result<(), Failure> {
        if label.trim().is_empty() {
            return Err(Failure::new(
                STEP_INPUT,
                "open_bytes needs a non-empty label (the source file name)",
            ));
        }
        let physical = metrics
            .physical()
            .map_err(|message| Failure::new(super::error::STEP_VIEWPORT, message))?;
        let prepared = prepare_document(label, bytes, [metrics.css.0, metrics.css.1])?;
        let mut renderer = Renderer::new(BackendPreference::WebGl2);
        let (device, queue) = self.presenter.device_queue();
        renderer
            .initialize_with_device(device, queue)
            .map_err(|error| Failure::new(STEP_DEVICE, format!("{label}: {error}")))?;
        let upload_started = ClockInstant::now();
        let mut loaded = prepared.loaded;
        let image_cache = loaded.images.clone();
        let outcome = upload_scene(
            &mut renderer,
            label,
            &mut loaded.delta,
            image_cache.as_ref(),
        )?;
        let upload_ms = upload_started.elapsed().as_secs_f64() * 1000.0;
        self.presenter
            .resize(physical)
            .map_err(|error| Failure::new(STEP_PRESENT, error.to_string()))?;
        self.metrics = metrics;
        self.renderer = Some(renderer);
        self.database = Some(loaded.database);
        self.selection.clear();
        self.camera = loaded.camera;
        self.bounds = loaded.bounds;
        self.label = Some(label.to_string());
        self.bytes = loaded.bytes;
        self.import_ms = loaded.import_ms + upload_ms;
        self.batches = outcome.batches;
        self.images = outcome.images;
        self.draws = 0;
        self.upload_chunks = outcome.chunks;
        self.peak_batches_per_chunk = outcome.peak_batches_per_chunk;
        self.import_count += 1;
        self.requested_fonts = loaded.requested_fonts;
        self.text_needed = loaded.text_needed;
        self.locale = loaded.locale;
        self.fonts = prepared.fonts;
        self.font_report = prepared.font_report;
        self.font_issue = prepared.font_issue;
        self.image_issue = document::merge_issue(prepared.image_issue, outcome.image_issue);
        self.input = InputState::default();
        self.cursor_world = None;
        self.last_error = None;
        self.apply_selection_flags();
        self.render_and_present()?;
        self.heap_after_open = wasm_heap_bytes();
        Ok(())
    }

    pub fn set_metrics(&mut self, metrics: Metrics) -> Result<(), Failure> {
        let physical = metrics
            .physical()
            .map_err(|message| Failure::new(super::error::STEP_VIEWPORT, message))?;
        self.presenter
            .resize(physical)
            .map_err(|error| Failure::new(STEP_PRESENT, error.to_string()))?;
        self.metrics = metrics;
        if self.database.is_some() && self.renderer.is_some() {
            self.render_and_present()?;
        }
        Ok(())
    }

    pub fn world_per_px(&self) -> Option<f64> {
        self.camera.camera2d_params().ok().map(|p| p.world_per_px)
    }

    pub fn pan_css(&mut self, delta: [f64; 2]) -> Result<(), Failure> {
        let world_per_px = self
            .camera
            .camera2d_params()
            .map_err(|error| Failure::new(STEP_CAMERA, error.to_string()))?
            .world_per_px;
        let shift = Point3 {
            x: -delta[0] * world_per_px,
            y: delta[1] * world_per_px,
            z: 0.0,
        };
        if !(shift.x.is_finite() && shift.y.is_finite()) {
            return Err(Failure::new(
                STEP_NAVIGATION,
                "pan produced a non-finite world shift",
            ));
        }
        self.camera.target = Point3 {
            x: self.camera.target.x + shift.x,
            y: self.camera.target.y + shift.y,
            z: self.camera.target.z,
        };
        self.camera.eye = Point3 {
            x: self.camera.eye.x + shift.x,
            y: self.camera.eye.y + shift.y,
            z: self.camera.eye.z,
        };
        Ok(())
    }

    pub fn zoom_at(&mut self, factor: f64, cursor: [f64; 2]) -> Result<(), Failure> {
        if !(factor.is_finite() && cursor[0].is_finite() && cursor[1].is_finite()) {
            return Err(Failure::new(
                STEP_NAVIGATION,
                format!(
                    "zoom arguments must be finite: factor={factor}, cursor=({}, {})",
                    cursor[0], cursor[1]
                ),
            ));
        }
        let size = [self.metrics.css.0, self.metrics.css.1];
        self.camera
            .zoom_at(factor, cursor, size)
            .map_err(|error| Failure::new(STEP_NAVIGATION, error.to_string()))?;
        Ok(())
    }

    pub fn fit_view(&mut self) -> Result<(), Failure> {
        let bounds = self.bounds.ok_or_else(|| {
            Failure::new(
                STEP_NAVIGATION,
                "FIT needs the drawing extents, and this session retained none",
            )
        })?;
        self.camera = fit_camera(Some(bounds), [self.metrics.css.0, self.metrics.css.1]);
        Ok(())
    }

    pub fn render_and_present(&mut self) -> Result<(), Failure> {
        let (Some(_database), Some(renderer)) = (self.database.as_ref(), self.renderer.as_mut())
        else {
            return Ok(());
        };
        let params = self
            .camera
            .camera2d_params()
            .map_err(|error| Failure::new(STEP_CAMERA, error.to_string()))?;
        let camera = Camera2d {
            center: params.center,
            world_per_px: params.world_per_px,
            z_plane: 0.0,
        };
        let (width, height) = self.presenter.surface_size();
        let target = RenderTarget::new(width, height);
        let stats = renderer
            .render(camera, &target)
            .map_err(|error| Failure::new(STEP_RENDER, error.to_string()))?;
        self.draws = stats.draw_calls;
        let texture = renderer.frame_texture().ok_or_else(|| {
            Failure::new(
                STEP_RENDER,
                "the renderer reported a frame but holds no frame texture",
            )
        })?;
        self.presenter
            .present_texture(texture)
            .map_err(|error| Failure::new(STEP_PRESENT, error.to_string()))?;
        self.last_error = None;
        Ok(())
    }

    fn apply_selection_flags(&mut self) {
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };
        let flags: Vec<(cad_domain::SelectionRef, u32)> = self
            .selection
            .refs()
            .iter()
            .cloned()
            .map(|reference| (reference, FLAG_SELECTED))
            .collect();
        renderer.set_selection_flags_enabled(true);
        let _ = renderer.set_entity_flags(&flags);
    }

    fn pick_at(&mut self, point: [f64; 2], toggle: bool) -> Result<(), Failure> {
        let Some(database) = self.database.as_ref() else {
            return Ok(());
        };
        let logical = [self.metrics.css.0, self.metrics.css.1];
        let policy = TolerancePolicy::default();
        let report = pick_at_screen(
            database,
            DocumentId(document::SESSION_DOCUMENT),
            &self.camera,
            point,
            logical,
            &policy,
            BackFacePolicy::Cull,
        )
        .map_err(|error| Failure::new(STEP_INPUT, error.to_string()))?;
        match report.hit {
            Some(hit) => {
                if toggle {
                    self.selection.toggle(hit.source);
                } else {
                    self.selection.replace([hit.source]);
                }
            }
            None => {
                if !toggle {
                    self.selection.clear();
                }
            }
        }
        self.apply_selection_flags();
        self.render_and_present()
    }

    pub fn handle_input(&mut self, input: &ProbeInput) -> Result<(), Failure> {
        self.input.sequence = self.input.sequence.max(input.sequence);
        let point = match (input.x, input.y) {
            (Some(x), Some(y)) if x.is_finite() && y.is_finite() => {
                Some([f64::from(x), f64::from(y)])
            }
            _ => None,
        };
        let logical = [self.metrics.css.0, self.metrics.css.1];
        match input.kind {
            InputKind::PointerDown => {
                let Some(point) = point else {
                    return Err(Failure::new(
                        STEP_INPUT,
                        "pointer_down needs a finite position",
                    ));
                };
                let button = input.button.unwrap_or(0);
                if !(0..=2).contains(&button) {
                    return Err(Failure::new(
                        STEP_INPUT,
                        format!("pointer button {button} is outside 0..=2"),
                    ));
                }
                self.input.press = Some(Press {
                    x: point[0],
                    y: point[1],
                    last_x: point[0],
                    last_y: point[1],
                    button,
                    device: input.device.unwrap_or_default(),
                    moved: false,
                });
                self.cursor_world = super::input::screen_to_world(&self.camera, logical, point);
            }
            InputKind::PointerMove => {
                let Some(point) = point else {
                    return Ok(());
                };
                self.cursor_world = super::input::screen_to_world(&self.camera, logical, point);
                let pan = if let Some(press) = self.input.press.as_mut() {
                    let dx = point[0] - press.last_x;
                    let dy = point[1] - press.last_y;
                    press.last_x = point[0];
                    press.last_y = point[1];
                    let far = (point[0] - press.x).powi(2) + (point[1] - press.y).powi(2);
                    if far > CLICK_SLOP_PX * CLICK_SLOP_PX {
                        press.moved = true;
                    }
                    if press.button == 1 || press.device == ProbeDevice::Touch {
                        Some([dx, dy])
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(delta) = pan {
                    if delta[0] != 0.0 || delta[1] != 0.0 {
                        self.pan_css(delta)?;
                        self.render_and_present()?;
                    }
                }
            }
            InputKind::PointerUp => {
                if let Some(press) = self.input.press.take() {
                    if press.button == 0 && !press.moved {
                        if let Some(point) = point {
                            self.pick_at(point, input.shift.unwrap_or(false))?;
                        }
                    }
                }
                if let Some(point) = point {
                    self.cursor_world = super::input::screen_to_world(&self.camera, logical, point);
                }
            }
            InputKind::PointerCancel | InputKind::Blur => {
                self.input.press = None;
                if input.kind == InputKind::Blur {
                    self.cursor_world = None;
                }
            }
            InputKind::PointerLeave => {
                self.input.press = None;
                self.cursor_world = None;
            }
            InputKind::Wheel => {
                let Some(point) = point else {
                    return Ok(());
                };
                let factor = wheel_factor(f64::from(input.dy.unwrap_or(0.0)));
                if factor != 1.0 {
                    self.zoom_at(factor, point)?;
                    self.render_and_present()?;
                }
            }
            InputKind::Pinch => {
                let dx = f64::from(input.dx.unwrap_or(0.0));
                let dy = f64::from(input.dy.unwrap_or(0.0));
                let scale = f64::from(input.scale.unwrap_or(1.0));
                let mut changed = false;
                if (dx != 0.0 || dy != 0.0) && dx.is_finite() && dy.is_finite() {
                    self.pan_css([dx, dy])?;
                    changed = true;
                }
                if scale.is_finite() && scale > 0.0 && scale != 1.0 {
                    if let Some(point) = point {
                        self.zoom_at(scale, point)?;
                        changed = true;
                    }
                }
                if changed {
                    self.render_and_present()?;
                }
            }
            InputKind::Resize | InputKind::PointerDouble => {}
        }
        Ok(())
    }

    pub fn apply_command(&mut self, text: &str) -> Result<(), Failure> {
        let command = text.trim().to_ascii_uppercase();
        match command.as_str() {
            "FIT" => {
                self.fit_view()?;
                self.render_and_present()?;
            }
            "ZOOMIN" | "ZOOMOUT" => {
                let factor = if command == "ZOOMIN" {
                    ZOOM_IN_FACTOR
                } else {
                    ZOOM_OUT_FACTOR
                };
                let centre = [self.metrics.css.0 * 0.5, self.metrics.css.1 * 0.5];
                self.zoom_at(factor, centre)?;
                self.render_and_present()?;
            }
            "CANCEL" => {
                self.selection.clear();
                self.apply_selection_flags();
                self.render_and_present()?;
            }
            other if other.is_empty() => {
                return Err(Failure::new(STEP_INPUT, "empty command line"));
            }
            other => {
                return Err(Failure::new(
                    STEP_INPUT,
                    format!(
                        "unsupported-runtime: cad_command: {other} is not available in the read-only web viewer"
                    ),
                ));
            }
        }
        Ok(())
    }
}
