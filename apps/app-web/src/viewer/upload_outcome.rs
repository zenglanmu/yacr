
struct UploadOutcome {
    batches: usize,
    chunks: usize,
    peak_batches_per_chunk: usize,
    /// Resident raster-image quads the renderer uploaded for this scene.
    images: usize,
    /// Named diagnostic for image quads the renderer could not resolve from
    /// the decoded cache (`image.unresolved`), or `None`.
    image_issue: Option<String>,
}

struct PreparedDoc {
    loaded: Loaded,
    fonts: Option<Arc<FontEngine>>,
    font_report: Option<FontLoadReport>,
    font_issue: Option<String>,
    /// Named diagnostic for the document image pass (`image.unresolved`), or
    /// `None` when every referenced image decoded from the document bytes.
    image_issue: Option<String>,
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
    /// Resident raster-image quads uploaded from the scene's `images` list.
    pub images: usize,
    pub draws: u64,
    pub upload_chunks: usize,
    pub peak_batches_per_chunk: usize,
    pub heap_after_open: Option<f64>,
    pub import_count: u64,
    pub last_error: Option<Failure>,
    pub font_issue: Option<String>,
    /// Named `image.unresolved` diagnostic for images the carrier could not
    /// decode or upload, or `None` when every referenced image is drawn.
    pub image_issue: Option<String>,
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
    let image_issue = document::image_issue(&loaded.image_report);
    Ok(PreparedDoc {
        loaded,
        fonts,
        font_report,
        font_issue,
        image_issue,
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

/// Named diagnostic for image quads and mesh material textures the renderer
/// could not resolve from the decoded cache, or `None` when every requested
/// key became resident.
fn upload_image_issue(
    image_report: &cad_render_wgpu::ImageUploadReport,
    mesh_report: &cad_render_wgpu::ImageUploadReport,
) -> Option<String> {
    if image_report.unresolved.is_empty() && mesh_report.unresolved.is_empty() {
        return None;
    }
    let keys = image_report
        .unresolved
        .iter()
        .chain(mesh_report.unresolved.iter())
        .map(|key| key.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    Some(format!(
        "image.unresolved: unsupported-resources: images: {} uploaded, {} unresolved: {}",
        image_report.uploaded + mesh_report.uploaded,
        image_report.unresolved.len() + mesh_report.unresolved.len(),
        keys
    ))
}

fn upload_scene(
    renderer: &mut Renderer,
    label: &str,
    delta: &mut SceneDelta,
    images: &cad_resources::DecodedImageCache,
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
    // Raster images are a resident set separate from the geometry batches: the
    // scene's `images` entries are resolved through the decoded document-image
    // cache and uploaded as WebGL2 textures. An unresolved key is returned in
    // the report and surfaced as `image.unresolved`, never drawn as a
    // placeholder.
    let image_report = renderer
        .upload_images(&delta.images, images)
        .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?;
    // Mesh material textures (base colour + PBR slots, ADR-0038 D10/ADR-0039)
    // resolve from the same decoded document cache; the committed batches
    // declare exactly which keys are resident. Unresolved keys are named in the
    // report and never bound to a placeholder.
    let mesh_keys = cad_scene::mesh_texture_keys(delta.added.iter());
    let mesh_report = renderer
        .upload_mesh_textures(&mesh_keys, images)
        .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?;
    renderer
        .upload_masks(&delta.masks)
        .map_err(|error| Failure::new(STEP_UPLOAD, format!("{label}: {error}")))?;
    let batches = renderer.batch_count();
    let images = image_report.uploaded;
    if batches == 0 && images == 0 {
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
        images,
        image_issue: upload_image_issue(&image_report, &mesh_report),
    })
}
