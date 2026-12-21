#![allow(unused_imports, unused_macros)]
use super::*;
use crate::ops::resources::document_texture_sources;

/// The plot's per-entity visibility predicate: the shared effective-visibility
/// helper (global off/frozen layers and baked `invisible` hide a top-level
/// entity; block members are filtered against their effective layer by the
/// plot builder). Used by the raster (PNG) and vector (SVG/PDF) paths alike.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn plot_visible(database: &cad_db::DrawingDatabase, entity: &cad_db::DbEntity) -> bool {
    cad_representation::entity_effectively_visible(database, entity)
}

/// Build the paper-space representation shared by every CLI plot format.
///
/// One call site for the effective-visibility predicate means PNG, SVG and PDF
/// cannot disagree about global off/frozen layers, baked `invisible` entities
/// or block members on an effectively hidden layer.
#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub(crate) fn plot_representation(
    registry: &cad_representation::ProviderRegistry,
    database: &cad_db::DrawingDatabase,
    layout: cad_domain::LayoutId,
    context: &cad_representation::RepresentationContext,
) -> CadResult<cad_representation::DisplayRepresentation> {
    cad_representation::build_paper_space_plot(registry, database, layout, context, &|entity| {
        plot_visible(database, entity)
    })
}

/// Build the paper-space representation with the host's viewport-override gate
/// (`VPLAYEROVERRIDESMODE`): mode 0 ignores viewport freeze overrides in display
/// and plot; mode 1 applies them. The visibility predicate is the same shared
/// effective-visibility helper as [`plot_representation`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn plot_representation_with_mode(
    registry: &cad_representation::ProviderRegistry,
    database: &cad_db::DrawingDatabase,
    layout: cad_domain::LayoutId,
    context: &cad_representation::RepresentationContext,
    viewport_overrides_mode: bool,
) -> CadResult<cad_representation::DisplayRepresentation> {
    cad_representation::build_paper_space_plot_with_viewport_overrides(
        registry,
        database,
        layout,
        context,
        &|entity| plot_visible(database, entity),
        viewport_overrides_mode,
    )
}

/// The stable `paper` object of the plot result JSON.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn paper_json(
    record: &cad_db::PlotSettingsRecord,
    page: &cad_representation::PlotPage,
) -> serde_json::Value {
    let (provenance, default_reason) = match &record.provenance {
        cad_db::PlotProvenance::Imported => ("imported", serde_json::Value::Null),
        cad_db::PlotProvenance::Authored => ("authored", serde_json::Value::Null),
        cad_db::PlotProvenance::DefaultPage { reason } => {
            ("default_page", serde_json::Value::String(reason.clone()))
        }
    };
    serde_json::json!({
        "size_name": record.paper_size_name,
        "width": record.paper_width,
        "height": record.paper_height,
        "units": format!("{:?}", record.paper_units).to_ascii_lowercase(),
        "rotation_degrees": page.rotation_degrees,
        "printable_mm": [page.printable_mm.0, page.printable_mm.1],
        "scale": {
            "numerator": record.scale_numerator,
            "denominator": record.scale_denominator,
            "factor": cad_representation::PlotScale {
                numerator: record.scale_numerator,
                denominator: record.scale_denominator,
            }
            .factor(),
        },
        "provenance": provenance,
        "default_reason": default_reason,
    })
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_plot_png(invocation: &CliInvocation) -> Result<serde_json::Value, CliError> {
    use cad_render_wgpu::headless::{create_headless_gpu_with, HeadlessGpu};
    use cad_render_wgpu::{BackendPreference, Camera2d, RenderTarget, Renderer};

    let started = std::time::Instant::now();
    let controller = load_document(invocation)?;
    let fonts = load_fonts(
        &invocation.fonts,
        &fonts_requested(&controller),
        drawing_needs_text(&controller),
        drawing_locale(&controller),
    )?;
    let (image_cache, image_report) = load_images(invocation, &controller)?;
    let mut context = representation_context(&controller, fonts.as_ref());
    // File images and document-owned mesh textures both attach the cache: a plot
    // that carries only textured meshes must still decode them (ADR-0038 D10).
    if !image_report.requested.is_empty() {
        context = context.with_images(image_cache.clone());
    }
    let registry = cad_representation::ProviderRegistry::with_default_provider();

    // Real layouts when present, otherwise a synthetic sheet so the planner and
    // encoder are still exercised. The report marks which path was taken.
    let (database, layout, synthetic) = match select_plot_layout(&controller, invocation)? {
        Some((layout, id)) => (layout, id, false),
        None => (synthetic_plot_database(), cad_domain::LayoutId(0), true),
    };

    let record = database.plot_settings_for(layout);
    let target = plot_target(invocation, &record);
    let plan_started = std::time::Instant::now();
    let page = cad_representation::plan_plot_for_record(&record, target)?;
    let plan_ms = plan_started.elapsed().as_secs_f64() * 1000.0;

    // Paper-space representation, already mapped through every viewport.
    // Effective visibility (global off/frozen layers, baked `invisible`, block
    // members on an effectively hidden layer) matches the display scene; the
    // preference gate decides whether viewport layer overrides apply.
    let representation = plot_representation_with_mode(
        &registry,
        &database,
        layout,
        &context,
        controller.session.vplayer_overrides_mode(),
    )?;

    // Map paper millimetres onto the renderer's y-up pixel space: the planner's
    // affine is y-down (image convention), so flip y about the canvas height.
    let paper_to_render = paper_to_render_transform(&page);
    let mut plan = cad_scene::SceneCache::new(Default::default());
    let mut delta = cad_scene::SceneDelta {
        stamp: context.stamp.clone(),
        added: Vec::new(),
        images: Vec::new(),
        masks: Vec::new(),
    };
    let mut batches: u64 = 0;
    let mut vertices: u64 = 0;
    for fragment in &representation.fragments {
        let transformed = cad_representation::DisplayFragment {
            source: fragment.source.clone(),
            geometry_source: fragment.geometry_source.clone(),
            precision: fragment.precision.clone(),
            alpha: fragment.alpha,
            color: fragment.color,
            color_unresolved: fragment.color_unresolved,
            lineweight: fragment.lineweight,
            lineweight_unresolved: fragment.lineweight_unresolved,
            linetype: fragment.linetype.clone(),
            linetype_scale: fragment.linetype_scale,
            linetype_unresolved: fragment.linetype_unresolved,
            draw_order: fragment.draw_order,
            primitive: fragment.primitive.transformed(&paper_to_render),
        };
        let only = cad_representation::DisplayRepresentation {
            fragments: vec![transformed],
            completeness: representation.completeness.clone(),
            diagnostics: representation.diagnostics.clone(),
        };
        let built = plan.build(&only, context.stamp.clone())?;
        batches = batches.saturating_add(built.added.len() as u64);
        vertices = vertices.saturating_add(
            built
                .added
                .iter()
                .map(|batch| batch.vertices.len() as u64)
                .sum::<u64>(),
        );
        enforce_scene_budget(batches, vertices, invocation)?;
        delta.added.extend(built.added);
        delta.images.extend(built.images);
        delta.masks.extend(built.masks);
    }

    let width = page.width;
    let height = page.height;
    let camera = Camera2d {
        center: Point3 {
            x: width as f64 / 2.0,
            y: height as f64 / 2.0,
            z: 0.0,
        },
        world_per_px: 1.0,
        z_plane: 0.0,
    };

    let gpu_started = std::time::Instant::now();
    let HeadlessGpu {
        device,
        queue,
        adapter,
    } = create_headless_gpu_with(BackendPreference::Auto, render_gpu(invocation))?;
    let mut renderer = Renderer::new(BackendPreference::Auto);
    // Same policy as `render`: flag > `YACR_GPU_BUDGET_MB` > default estimate.
    apply_resolved_gpu_budget(&mut renderer, invocation);
    renderer.set_poll_timeout(std::time::Duration::from_secs(600));
    renderer.initialize_with_device(device, queue)?;
    renderer.set_texture_sources(document_texture_sources(&controller));
    if let Err(error) = renderer.upload(&delta) {
        return Err(staging_error(&renderer, error));
    }
    let image_upload = match renderer.upload_images(&delta.images, &image_cache) {
        Ok(report) => report,
        Err(error) => return Err(staging_error(&renderer, error)),
    };
    // Same textured-mesh residency as `render`: a paper-space viewport can show a
    // textured mesh, and the plot frame must sample it instead of the batch
    // colour. Empty for an untextured sheet, so nothing extra is uploaded.
    let mesh_keys = cad_scene::mesh_texture_keys(&delta.added);
    let mesh_upload = match renderer.upload_mesh_textures(&mesh_keys, &image_cache) {
        Ok(report) => report,
        Err(error) => return Err(staging_error(&renderer, error)),
    };
    let render_target = RenderTarget::new(width, height);
    let frame = renderer
        .render(camera, &render_target)
        .map_err(render_error)?;
    // Fallbacks are recorded at draw time, so they are read after the frame.
    let mesh_fallbacks = renderer.mesh_texture_fallbacks().to_vec();
    let readback = renderer.read_target_rgba().map_err(render_error);
    // The plot always names an output file (defaulting from the input), so the
    // frame-gated writer is given `Some`; a refused frame still writes nothing.
    let output = invocation
        .png
        .clone()
        .unwrap_or_else(|| invocation.input.with_extension("plot.png"));
    let (image, png) = write_required_png(&output, readback)?;
    let png_bytes = png.bytes;
    // The renderer's own report, published only after a successful frame.
    print_gpu_memory_report(&renderer, invocation);

    let gpu_ms = gpu_started.elapsed().as_secs_f64() * 1000.0;

    let background = image.pixel(0, 0);
    let non_background = image.count_differing_from(background, 8);
    let coverage = non_background as f64 / (width as f64 * height as f64);

    let total_ms = started.elapsed().as_secs_f64() * 1000.0;

    let completeness = match &controller.last_import_report {
        Some(report) => completeness_json(&report.completeness),
        None => serde_json::json!({ "status": "unverified" }),
    };

    Ok(serde_json::json!({
        "schema_version": CLI_SCHEMA_VERSION,
        "operation": CliOperation::Plot.as_str(),
        "format": invocation.plot_format.as_str(),
        "layout": {
            "id": layout.0,
            "name": database.layout(layout).map(|l| l.name.clone()).unwrap_or_else(|| "synthetic".into()),
            "synthetic": synthetic,
        },
        "width": width,
        "height": height,
        "dpi": page.dpi,
        "paper": paper_json(&record, &page),
        "output": output.display().to_string(),
        "bytes": png_bytes,
        "pixels": {
            "non_background": non_background,
            "coverage": coverage,
            "distinct_colors": image.distinct_colors(),
        },
        "frame": {
            "draw_calls": frame.draw_calls,
            "vertices": frame.vertices,
            "triangles": frame.triangles,
            "opaque_batches": frame.opaque_batches,
            "transparent_batches": frame.transparent_batches,
            "invisible_batches": frame.invisible_batches,
        },
        "images": images_json(&image_report, &image_upload),
        "mesh_textures": mesh_textures_json(&mesh_keys, &mesh_upload, &mesh_fallbacks),
        "timings": { "plan_ms": plan_ms, "gpu_ms": gpu_ms, "total_ms": total_ms },
        "adapter": {
            "backend": adapter.backend,
            "name": adapter.name,
            "device_type": adapter.device_type,
        },
        "completeness": completeness,
        "status": "ok",
        "note": "raster paper-space plot; use --plot-format svg|pdf for the CPU vector path; no plot styles (see docs/plot.md)",
    }))
}
/// Resolve the layout to plot, or `None` when the drawing has no paper layout.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn select_plot_layout(
    controller: &HostController,
    invocation: &CliInvocation,
) -> CadResult<Option<(cad_db::DrawingDatabase, cad_domain::LayoutId)>> {
    let document = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
    let database = document.drawing.as_ref().clone();
    // Plot targets paper-space layouts only. The importer synthesises a
    // `LayoutId(0)` "Model" layout when a drawing has no paper space; that is
    // model space, not a sheet, so it must not be selected as a plot layout.
    let descriptors: Vec<_> = cad_representation::enumerate_layouts(&database)
        .into_iter()
        .filter(|d| !(d.id == cad_domain::LayoutId(0) && d.name == "Model"))
        .collect();
    if descriptors.is_empty() {
        return Ok(None);
    }
    let id = match &invocation.layout {
        Some(name) => descriptors
            .iter()
            .find(|d| d.name == *name || d.name.eq_ignore_ascii_case(name))
            .map(|d| d.id)
            .ok_or_else(|| {
                let available: Vec<&str> = descriptors.iter().map(|d| d.name.as_str()).collect();
                CadError::InvalidInput(format!(
                    "layout '{name}' not found; available: {}",
                    available.join(", ")
                ))
            })?,
        // Prefer the populated sheet over an empty first paper layout.
        // AutoCAD/QCAD files commonly contain an empty paper layout first; its
        // populated sibling is the real sheet, and plotting the empty one would
        // show a blank (or model-space fallback) frame.
        None => match descriptors.iter().max_by_key(|d| d.viewport_count) {
            Some(richest) if richest.viewport_count > 0 => richest.id,
            _ => descriptors[0].id,
        },
    };
    Ok(Some((database, id)))
}
/// A minimal in-memory sheet used when a drawing has no paper layout.
///
/// It is deliberately marked synthetic in the report: it exercises the planner
/// and the encoder, but it is not evidence about the imported drawing.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthetic_plot_database() -> cad_db::DrawingDatabase {
    use cad_db::{DbEntity, DbObject, Layer, Layout};
    use cad_domain::{EntityId, LayerId, ObjectId, Revision, SpaceId};

    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(0));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: cad_domain::LayoutId(0),
            name: "Synthetic".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    // A rectangle frame plus a diagonal, in paper millimetres inside A4.
    let corners = [
        (20.0, 20.0, 190.0, 20.0),
        (190.0, 20.0, 190.0, 277.0),
        (190.0, 277.0, 20.0, 277.0),
        (20.0, 277.0, 20.0, 20.0),
        (20.0, 20.0, 190.0, 277.0),
    ];
    for (index, (x1, y1, x2, y2)) in corners.into_iter().enumerate() {
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(index as u128 + 1),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(index as u128 + 1),
                layer: LayerId(0),
                space: SpaceId::Paper(cad_domain::LayoutId(0)),
                geometry: SemanticGeometry::Line {
                    start: Point3 {
                        x: x1,
                        y: y1,
                        z: 0.0,
                    },
                    end: Point3 {
                        x: x2,
                        y: y2,
                        z: 0.0,
                    },
                },
                draw_order: index as i64,
            })
            .unwrap();
    }
    builder.finish().expect("synthetic plot database is valid")
}
/// A PNG that was actually written for a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WrittenPng {
    /// The path the bytes were written to (the caller's `--png`, or the plot's
    /// default file).
    pub path: PathBuf,
    /// Size of the encoded PNG in bytes.
    pub bytes: usize,
}
/// The **only** PNG writer on the GPU paths: a frame must exist first.
///
/// `frame` is the read-back result, so this function cannot be reached with a
/// refused or failed render: an `Err` is returned unchanged and **nothing** is
/// touched on disk. That is the contract behind "never a blank PNG written as if
/// it worked": a GPU-memory refusal (or a device loss, or a rejected frame)
/// aborts before a byte is written, leaving no file and no partial file.
///
/// `write_atomic` keeps the file-level half of the same promise (temp file +
/// rename), so even a disk failure cannot leave a truncated PNG.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_png_for_frame(
    path: Option<&Path>,
    frame: Result<cad_render_wgpu::headless::RgbaImage, CliError>,
) -> Result<(cad_render_wgpu::headless::RgbaImage, Option<WrittenPng>), CliError> {
    use cad_render_wgpu::headless::encode_png;

    let image = frame?;
    let Some(path) = path else {
        return Ok((image, None));
    };
    let bytes = encode_png(&image)
        .map_err(|e| CliError::new(error_code::INVARIANT, format!("PNG encode failed: {e}")))?;
    write_atomic(path, &bytes).map_err(|e| {
        CliError::new(
            error_code::INVALID_INPUT,
            format!(
                "PNG write failed: {}",
                cad_diagnostics::redact_text(&e.to_string())
            ),
        )
        .with_context(serde_json::json!({ "path": path.display().to_string() }))
    })?;
    Ok((
        image,
        Some(WrittenPng {
            path: path.to_path_buf(),
            bytes: bytes.len(),
        }),
    ))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// The raster plot's paper→renderer transform is the same quarter-turn map
    /// the vector writers use: paper stays y-up in renderer space, so each
    /// rotation sends the A4 corners to the expected y-up pixel corners, and
    /// the result JSON reports the exact stored degrees.
    #[test]
    fn plot_rotation_quarter_turns_map_paper_to_render_and_report_degrees() {
        let db = synthetic_plot_database();
        let layout = db.layouts().next().expect("synthetic layout");
        let base = db.plot_settings_for(layout.id);
        // A4 at 254 dpi is exactly 10 px/mm: portrait 2100 x 2970, landscape
        // 2970 x 2100. Expected corners are in y-up renderer space.
        let cases = [
            (
                cad_db::PlotRotation::None,
                (2100.0, 2970.0),
                (0.0, 0.0),
                (2100.0, 2970.0),
                0.0,
            ),
            (
                cad_db::PlotRotation::Degrees90,
                (2970.0, 2100.0),
                (2970.0, 0.0),
                (0.0, 2100.0),
                90.0,
            ),
            (
                cad_db::PlotRotation::Degrees180,
                (2100.0, 2970.0),
                (2100.0, 2970.0),
                (0.0, 0.0),
                180.0,
            ),
            (
                cad_db::PlotRotation::Degrees270,
                (2970.0, 2100.0),
                (0.0, 2100.0),
                (2970.0, 0.0),
                270.0,
            ),
        ];
        for (rotation, canvas, origin, top_right, degrees) in cases {
            let mut record = base.clone();
            record.rotation = rotation;
            let page = cad_representation::plan_plot_for_record(
                &record,
                cad_representation::PlotTarget::Dpi(254.0),
            )
            .unwrap();
            assert_eq!(
                (page.width as f64, page.height as f64),
                canvas,
                "{rotation:?} canvas"
            );
            let transform = paper_to_render_transform(&page);
            let map = |x: f64, y: f64| {
                let m = transform.matrix;
                (
                    m[0][0] * x + m[0][1] * y + m[0][3],
                    m[1][0] * x + m[1][1] * y + m[1][3],
                )
            };
            let (x, y) = map(0.0, 0.0);
            assert!(
                (x - origin.0).abs() < 0.01 && (y - origin.1).abs() < 0.01,
                "{rotation:?} origin: ({x}, {y}) != {origin:?}"
            );
            let (x, y) = map(210.0, 297.0);
            assert!(
                (x - top_right.0).abs() < 0.01 && (y - top_right.1).abs() < 0.01,
                "{rotation:?} top-right: ({x}, {y}) != {top_right:?}"
            );
            let json = paper_json(&record, &page);
            assert_eq!(json["rotation_degrees"], degrees);
            assert_eq!(json["width"], 210.0);
            assert_eq!(json["height"], 297.0);
        }
    }
}
