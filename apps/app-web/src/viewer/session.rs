//! The live read-only viewer session: presenter + renderer + retained document.
//!
//! Only wasm targets compile this module (the presenter and wgpu device are
//! browser-only); the format loading, status JSON and property projection are
//! target-independent modules tested on the host.

use std::sync::Arc;

use cad_app::{pick_at_screen, BackFacePolicy, SelectionSet};
use cad_db::DrawingDatabase;
use cad_domain::{DocumentId, Point3, TolerancePolicy};
use cad_platform::fonts::{FontLoadReport, TextLocale};
use cad_render_wgpu::canvas::CanvasPresenter;
use cad_render_wgpu::{
    BackendPreference, Camera2d, PreparedUpload, RenderTarget, Renderer, FLAG_SELECTED,
};
use cad_representation::FontEngine;
use cad_scene::SceneDelta;
use serde_json::{json, Value};
use wasm_bindgen::JsCast;

use super::document::{self, ClockInstant, Loaded};
use super::error::{
    Failure, Metrics, STEP_CAMERA, STEP_DEVICE, STEP_EMPTY_SCENE, STEP_INPUT, STEP_NAVIGATION,
    STEP_PRESENT, STEP_RENDER, STEP_UPLOAD, STEP_WEBGL2, WEBGL2_MARKER,
};
use super::input::{
    wheel_factor, InputKind, InputState, Press, ProbeDevice, ProbeInput, CLICK_SLOP_PX,
    ZOOM_IN_FACTOR, ZOOM_OUT_FACTOR,
};
use super::status::{self, StatusFacts};
use crate::budget;
use crate::view::{fit_camera, DrawingBounds};

struct UploadOutcome {
    batches: usize,
    chunks: usize,
    peak_batches_per_chunk: usize,
}

struct PreparedDoc {
    loaded: Loaded,
    fonts: Option<Arc<FontEngine>>,
    font_report: Option<FontLoadReport>,
    font_issue: Option<String>,
}

pub struct Session {
    pub presenter: CanvasPresenter,
    pub renderer: Option<Renderer>,
    pub database: Option<Arc<DrawingDatabase>>,
    pub selection: SelectionSet,
    pub camera: cad_app::Camera,
    pub bounds: Option<DrawingBounds>,
    pub metrics: Metrics,
    pub label: Option<String>,
    pub bytes: usize,
    pub import_ms: f64,
    pub batches: usize,
    pub draws: u64,
    pub upload_chunks: usize,
    pub peak_batches_per_chunk: usize,
    pub heap_after_open: Option<f64>,
    pub import_count: u64,
    pub last_error: Option<Failure>,
    pub font_issue: Option<String>,
    pub fonts: Option<Arc<FontEngine>>,
    pub font_report: Option<FontLoadReport>,
    pub requested_fonts: Vec<String>,
    pub text_needed: bool,
    pub locale: TextLocale,
    pub input: InputState,
    pub cursor_world: Option<[f64; 3]>,
    pub theme: String,
    pub format_notice_enabled: bool,
}

pub(crate) fn wasm_heap_bytes() -> Option<f64> {
    let memory: js_sys::WebAssembly::Memory = wasm_bindgen::memory().dyn_into().ok()?;
    let buffer: js_sys::ArrayBuffer = js_sys::WebAssembly::Memory::buffer(&memory)
        .dyn_into()
        .ok()?;
    Some(f64::from(js_sys::ArrayBuffer::byte_length(&buffer)))
}

fn rejection(step: &str, message: &str) -> wasm_bindgen::JsValue {
    let text = format!("{step}: {message}");
    web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&text));
    wasm_bindgen::JsValue::from_str(&text)
}

pub(crate) fn reject_failure(failure: &Failure) -> wasm_bindgen::JsValue {
    rejection(failure.step, &failure.message)
}

fn resolve_fonts(
    database: &DrawingDatabase,
) -> (
    Vec<String>,
    bool,
    TextLocale,
    Option<Arc<FontEngine>>,
    Option<FontLoadReport>,
    Option<String>,
) {
    let requested = cad_platform::fonts::requested_fonts(database);
    let text_needed = cad_platform::fonts::needs_text_shaping(database);
    let locale = TextLocale::from_code_page(database.code_page());
    let Some(package) = crate::fonts::current() else {
        let issue = if !requested.is_empty() || text_needed {
            Some(format!(
                "fonts.failed: unsupported-resources: fonts: {} requested face(s), \
                 text_shaping={text_needed}; no font package was staged before this open \
                 (text is drawn unshaped)",
                requested.len()
            ))
        } else {
            None
        };
        return (requested, text_needed, locale, None, None, issue);
    };
    match crate::fonts::load_package(package.as_ref(), &requested, text_needed, locale) {
        Ok((engine, report)) => (requested, text_needed, locale, engine, Some(report), None),
        Err(error) => (
            requested,
            text_needed,
            locale,
            None,
            None,
            Some(format!("fonts.failed: {error}")),
        ),
    }
}

fn prepare_document(label: &str, bytes: &[u8], logical: [f64; 2]) -> Result<PreparedDoc, Failure> {
    budget::check_input_bytes(label, bytes.len()).map_err(Failure::from_refusal)?;
    let started = ClockInstant::now();
    let database = document::decode_database(label, bytes)?;
    let (requested, text_needed, _locale, fonts, font_report, font_issue) =
        resolve_fonts(&database);
    let _ = (requested, text_needed);
    let loaded = document::build_loaded(
        database,
        bytes.len(),
        label,
        logical,
        fonts.clone(),
        started,
    )?;
    if let Err(refusal) = budget::check_heap_after_build(label, wasm_heap_bytes()) {
        return Err(Failure::from_refusal(refusal));
    }
    Ok(PreparedDoc {
        loaded,
        fonts,
        font_report,
        font_issue,
    })
}

fn release_uploaded_geometry(batches: &mut [cad_scene::RenderBatch]) {
    for batch in batches {
        batch.vertices = Vec::new();
        batch.normals = Vec::new();
        batch.colors = Vec::new();
        batch.indices = Vec::new();
        batch.edges = Vec::new();
        batch.conics = Vec::new();
        batch.sources = Vec::new();
    }
}

fn upload_scene(
    renderer: &mut Renderer,
    label: &str,
    delta: &mut SceneDelta,
) -> Result<UploadOutcome, Failure> {
    let total = delta.added.len();
    let mut staged: Option<PreparedUpload> = None;
    let mut start = 0usize;
    let mut chunks = 0usize;
    let mut peak_batches_per_chunk = 0usize;
    while start < total {
        let end = budget::next_chunk_end(total, start, |index| delta.added[index].vertices.len());
        let piece = renderer
            .prepare_upload_batches(&delta.added[start..end])
            .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?;
        release_uploaded_geometry(&mut delta.added[start..end]);
        match &mut staged {
            Some(prepared) => prepared
                .append(piece)
                .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?,
            None => staged = Some(piece),
        }
        chunks += 1;
        peak_batches_per_chunk = peak_batches_per_chunk.max(end - start);
        start = end;
    }
    let prepared = match staged {
        Some(prepared) => prepared,
        None => renderer
            .prepare_upload_batches(&[])
            .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?,
    };
    renderer
        .commit_upload(prepared, 0)
        .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?;
    renderer
        .upload_masks(&delta.masks)
        .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?;
    let batches = renderer.batch_count();
    if batches == 0 {
        return Err(Failure::new(
            STEP_EMPTY_SCENE,
            format!("{label}: the uploaded scene holds no draw batches"),
        ));
    }
    if batches != total {
        return Err(Failure::new(
            STEP_UPLOAD,
            format!(
                "{label}: the commit holds {batches} of {total} staged batches; \
                 refusing to present a partial scene"
            ),
        ));
    }
    Ok(UploadOutcome {
        batches,
        chunks,
        peak_batches_per_chunk,
    })
}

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
            draws: 0,
            upload_chunks: 0,
            peak_batches_per_chunk: 0,
            heap_after_open: None,
            import_count: 0,
            last_error: None,
            font_issue: None,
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
        let outcome = upload_scene(&mut renderer, label, &mut loaded.delta)?;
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
            draws: 0,
            upload_chunks: outcome.chunks,
            peak_batches_per_chunk: outcome.peak_batches_per_chunk,
            heap_after_open: wasm_heap_bytes(),
            import_count: 1,
            last_error: None,
            font_issue: prepared.font_issue,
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
        let outcome = upload_scene(&mut renderer, label, &mut loaded.delta)?;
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
        let mut delta = document::rebuild_scene(&database, engine.clone())
            .map_err(|failure| format!("font.reinstall_failed: {}", failure.describe()))?;
        let Some(renderer) = self.renderer.as_mut() else {
            return Err("font.no_session: no renderer is attached".to_string());
        };
        let label = self.label.clone().unwrap_or_else(|| "drawing".to_string());
        let outcome = upload_scene(renderer, &label, &mut delta)
            .map_err(|failure| format!("font.reinstall_failed: {}", failure.describe()))?;
        self.batches = outcome.batches;
        self.upload_chunks = outcome.chunks;
        self.peak_batches_per_chunk = outcome.peak_batches_per_chunk;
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
            .or_else(|| self.font_issue.clone());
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
        }
        value
    }

    pub fn document_value(&self) -> Value {
        let ok = self.last_error.is_none() && self.database.is_some();
        json!({
            "ok": ok,
            "label": self.label,
            "batches": self.batches,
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

pub(crate) fn failure_status_value(failure: &Failure) -> Value {
    let mut value = json!({
        "ok": false,
        "backend": null,
        "adapter_name": null,
        "format": null,
        "target": null,
        "isolation": null,
        "physical": null,
        "label": null,
        "bytes": 0,
        "batches": 0,
        "draws": 0,
        "presented": 0,
        "upload_chunks": 0,
        "peak_batches_per_chunk": 0,
        "heap_after_open": null,
        "db_retained": false,
        "step": failure.step,
        "error": failure.message,
    });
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
    value
}
