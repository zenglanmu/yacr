#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn run_fixture(
    path: &PathBuf,
    gpu: &HeadlessGpu,
    width: u32,
    height: u32,
) -> Result<FixtureParity, String> {
    let bytes: Arc<[u8]> = std::fs::read(path)
        .map_err(|e| format!("read {}: {e}", path.display()))?
        .into();
    let mut controller = HostController::with_demo_document([f64::from(width), f64::from(height)])
        .map_err(|e| e.to_string())?;
    controller
        .open_bytes(bytes, &path.display().to_string())
        .map_err(|e| format!("import {}: {e}", path.display()))?;
    let drawing = controller
        .drawing()
        .ok_or_else(|| "no drawing after open".to_string())?;
    let document = controller.document_id;
    let stamp = TaskStamp::new(document, controller.session.generation);

    // Same scene build as the CLI render path.
    let requested = cad_platform::fonts::requested_fonts(drawing.as_ref());
    let committed = repo_root().join("fonts");
    let font_dir = committed.is_dir().then_some(committed.as_path());
    let fonts = cad_platform::fonts::local::load_engine(
        font_dir,
        &requested,
        false,
        &[],
        cad_platform::fonts::local::cached_system_default_candidates(),
    )
    .map_err(|e| format!("font engine: {e}"))?;
    let registry = ProviderRegistry::with_default_provider();
    let mut context =
        RepresentationContext::new(document, TolerancePolicy::default(), stamp.clone())
            .with_packed_line_segments();
    if let Some(fonts) = &fonts {
        context = context.with_fonts(fonts.clone());
    }
    let mut cache = SceneCache::new(SceneBudget::default());
    let mut delta = SceneDelta {
        stamp: stamp.clone(),
        added: Vec::new(),
        images: Vec::new(),
        masks: Vec::new(),
    };
    for entity in drawing.model_space() {
        let representation = registry
            .build_expanded(drawing.as_ref(), entity, &context)
            .map_err(|e| format!("representation for {}: {e}", entity.id.0))?;
        let built = cache
            .build_compact(&representation, stamp.clone())
            .map_err(|e| format!("scene build: {e}"))?;
        delta.added.extend(built.added);
        delta.images.extend(built.images);
    }
    if delta.added.is_empty() {
        return Err("the fixture produced no drawable batches".into());
    }

    let classes: Vec<BatchClass> = delta.added.iter().map(BatchClass::of).collect();
    let (center, world_per_px) = fit_view(&delta, width, height)
        .ok_or_else(|| "no drawable geometry to frame".to_string())?;

    // GPU side: the renderer's own camera, matching the CPU camera below.
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer
        .initialize_with_device(gpu.device.clone(), gpu.queue.clone())
        .map_err(|e| format!("renderer init: {e}"))?;
    renderer.set_poll_timeout(std::time::Duration::from_secs(60));
    renderer
        .upload(&delta)
        .map_err(|e| format!("upload: {e}"))?;
    let target = RenderTarget::new(width, height);
    let camera_2d = Camera2d {
        center,
        world_per_px,
        z_plane: 0.0,
    };
    renderer
        .render(camera_2d, &target)
        .map_err(|e| format!("render: {e}"))?;

    // CPU side: the same view as a validated `cad_app::camera::Camera`.
    let cpu_camera = Camera {
        eye: Point3 {
            x: center.x,
            y: center.y,
            z: 1000.0,
        },
        target: center,
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        projection: Projection::Orthographic {
            scale: world_per_px,
        },
    };
    let policy = TolerancePolicy::default();
    let logical_size = [f64::from(width), f64::from(height)];

    let (cols, rows) = grid();
    let budget = (cols * rows) as usize;

    // Sample pixels the colour pass actually drew wherever possible: a uniform
    // grid on a large drawing lands almost entirely on empty space, which says
    // nothing about agreement. Fall back to the grid when the frame is blank.
    let frame = renderer
        .read_target_rgba()
        .map_err(|e| format!("read frame: {e}"))?
        .pixels;
    let mut drawn: Vec<(u32, u32)> = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let i = (y as usize * width as usize + x as usize) * 4;
            if frame[i] > 8 || frame[i + 1] > 8 || frame[i + 2] > 8 {
                drawn.push((x, y));
            }
        }
    }
    let samples: Vec<(u32, u32)> = if drawn.is_empty() {
        let mut grid_samples = Vec::with_capacity(budget);
        for row in 0..rows {
            for col in 0..cols {
                let x = ((f64::from(col) + 0.5) / f64::from(cols) * f64::from(width)) as u32;
                let y = ((f64::from(row) + 0.5) / f64::from(rows) * f64::from(height)) as u32;
                grid_samples.push((x.min(width - 1), y.min(height - 1)));
            }
        }
        grid_samples
    } else {
        // Evenly subsample the drawn pixels so the budget is spread over the
        // whole drawing rather than the first scanlines.
        let step = drawn.len().div_ceil(budget).max(1);
        drawn.iter().copied().step_by(step).take(budget).collect()
    };

    // CPU items are expanded once and reused for every sample (and for the
    // conflict re-pick below); expanding them per sample would dominate the run.
    let items = cad_app::picking::drawing_pick_items(drawing.as_ref(), document);
    let tolerance = cad_app::picking::pick_tolerance(&policy, &cpu_camera, logical_size)
        .map_err(|e| format!("pick tolerance: {e}"))?;
    let options = PickOptions::new(tolerance)
        .map_err(|e| format!("pick options: {e}"))?
        .with_back_faces(BackFacePolicy::Cull);

    let mut overall = Tally::default();
    let mut per_class: Vec<(&'static str, Tally)> = [
        BatchClass::Lines,
        BatchClass::MeshEdges,
        BatchClass::GlyphMesh,
        BatchClass::SolidMesh,
    ]
    .into_iter()
    .map(|class| (class.as_str(), Tally::default()))
    .collect();
    let mut conflicts = Vec::new();
    let mut unexplained = 0usize;
    let mut unpickable = 0usize;
    let mut gpu_pick_ms = 0.0f64;

    for &(x, y) in &samples {
        let started = std::time::Instant::now();
        let gpu_hit = renderer
            .pick_at(x, y)
            .map_err(|e| format!("pick_at({x},{y}): {e}"))?;
        gpu_pick_ms += started.elapsed().as_secs_f64() * 1000.0;

        let ray = cpu_camera
            .screen_to_ray([f64::from(x) + 0.5, f64::from(y) + 0.5], logical_size)
            .ok_or_else(|| format!("no pick ray for ({x}, {y})"))?;
        let cpu_report =
            pick_closest(&ray, &items, &options).map_err(|e| format!("cpu pick({x},{y}): {e}"))?;

        // The GPU class comes from the owning batch's topology; a CPU-only hit
        // has no batch, so it is reported under the overall tally only.
        let class = gpu_hit
            .as_ref()
            .and_then(|hit| classes.get(hit.entity_key as usize - 1))
            .copied();

        let mut tally = Tally {
            samples: 1,
            ..Default::default()
        };
        match (&gpu_hit, &cpu_report.hit) {
            (None, None) => tally.both_miss = 1,
            (Some(_), None) => tally.gpu_only = 1,
            (None, Some(_)) => tally.cpu_only = 1,
            (Some(gpu_hit), Some(cpu_hit)) => {
                let gpu_entities: Vec<u128> = gpu_hit
                    .candidates
                    .iter()
                    .map(|source| source.entity.0)
                    .collect();
                if gpu_entities.contains(&cpu_hit.source.entity.0) {
                    tally.agree = 1;
                } else {
                    tally.conflict = 1;
                    // Is the GPU's entity *also* under the pixel, just ranked
                    // differently by the CPU stage? Re-pick on the CPU over only
                    // the GPU's candidate entities, with the same ray and
                    // tolerance. A hit means both stages found a valid entity and
                    // simply preferred different ones (a tolerance/ordering
                    // difference); a miss means the GPU reported an entity the CPU
                    // cannot see there at all, which is unexplained and reported
                    // separately.
                    let restricted = cad_spatial::pick_closest_borrowed(
                        &ray,
                        items.iter().filter_map(|item| {
                            gpu_entities.contains(&item.source.entity.0).then_some((
                                &item.source,
                                &item.geometry,
                                &item.transform,
                            ))
                        }),
                        &options,
                    )
                    .map_err(|e| format!("restricted cpu pick({x},{y}): {e}"))?;
                    let kind = if restricted.hit.is_some() {
                        "ranking"
                    } else if !restricted.skipped.is_empty() {
                        // The CPU cannot test that geometry at all (an opaque or
                        // otherwise unsupported primitive): not comparable, and
                        // reported as such rather than counted as a mis-pick.
                        unpickable += 1;
                        "cpu-unpickable"
                    } else {
                        unexplained += 1;
                        "unexplained"
                    };
                    conflicts.push(Conflict {
                        x,
                        y,
                        kind,
                        gpu: format!(
                            "{:?} ({} candidate(s), key {})",
                            gpu_entities,
                            gpu_entities.len(),
                            gpu_hit.entity_key
                        ),
                        cpu: format!(
                            "{} at distance {:.6}",
                            cpu_hit.source.entity.0, cpu_hit.distance
                        ),
                        class: class.map_or("unknown", |class| class.as_str()),
                    });
                }
            }
        }
        overall.merge(&tally);
        if let Some(class) = class {
            if let Some((_, slot)) = per_class
                .iter_mut()
                .find(|(name, _)| *name == class.as_str())
            {
                slot.merge(&tally);
            }
        }
    }

    Ok(FixtureParity {
        path: path.display().to_string(),
        adapter: format!(
            "{} ({}, {})",
            gpu.adapter.name, gpu.adapter.backend, gpu.adapter.device_type
        ),
        id_format: renderer
            .id_target_format()
            .map_or("none".to_string(), |format| format.as_str().to_string()),
        batches: renderer.batch_count(),
        samples: samples.len(),
        overall,
        per_class,
        conflicts,
        unexplained,
        unpickable,
        gpu_pick_ms,
    })
}
pub(crate) fn report(parity: &FixtureParity) {
    println!("=== {} ===", parity.path);
    println!(
        "adapter={} id_format={} batches={} samples={}",
        parity.adapter, parity.id_format, parity.batches, parity.samples
    );
    let rate = |tally: &Tally| {
        tally
            .agreement_rate()
            .map_or("n/a".to_string(), |rate| format!("{:.3}", rate))
    };
    println!(
        "overall: both_miss={} gpu_only={} cpu_only={} agree={} conflict={} agreement={}",
        parity.overall.both_miss,
        parity.overall.gpu_only,
        parity.overall.cpu_only,
        parity.overall.agree,
        parity.overall.conflict,
        rate(&parity.overall)
    );
    for (class, tally) in &parity.per_class {
        println!(
            "  {class:<11} both_miss={:<4} gpu_only={:<4} cpu_only={:<4} agree={:<4} \
             conflict={:<3} agreement={}",
            tally.both_miss,
            tally.gpu_only,
            tally.cpu_only,
            tally.agree,
            tally.conflict,
            rate(tally)
        );
    }
    if parity.samples > 0 {
        println!(
            "gpu pick cost: {:.2} ms total, {:.3} ms/sample (id pass + 1-texel readback)",
            parity.gpu_pick_ms,
            parity.gpu_pick_ms / parity.samples as f64
        );
    }
    // Two honest rates over the samples both sides hit: the exact-match rate and
    // the rate at which the CPU can *reproduce* the GPU's entity at that pixel
    // (a `ranking` disagreement means both entities are under the pixel and the
    // two stages order them differently, which is a semantics difference, not a
    // mis-pick).
    let mutual = parity.overall.agree + parity.overall.conflict;
    if mutual > 0 {
        let reproducible = parity.overall.agree
            + parity
                .conflicts
                .iter()
                .filter(|conflict| conflict.kind == "ranking")
                .count();
        println!(
            "mutual hits: {mutual}; exact-match {:.3}; gpu-entity-reproducible-by-cpu {:.3}",
            parity.overall.agree as f64 / mutual as f64,
            reproducible as f64 / mutual as f64
        );
    }
    if parity.conflicts.is_empty() {
        println!("conflicts: none (no sample was hit by both sides with different entities)");
    } else {
        println!(
            "conflicts ({}; ranking={} cpu-unpickable={} unexplained={}):",
            parity.conflicts.len(),
            parity.conflicts.len() - parity.unpickable - parity.unexplained,
            parity.unpickable,
            parity.unexplained
        );
        for conflict in parity.conflicts.iter().filter(|c| c.kind != "ranking") {
            println!(
                "  ({}, {}) [{}] class={} gpu={} cpu={}",
                conflict.x, conflict.y, conflict.kind, conflict.class, conflict.gpu, conflict.cpu
            );
        }
        let ranking: Vec<&Conflict> = parity
            .conflicts
            .iter()
            .filter(|c| c.kind == "ranking")
            .collect();
        for conflict in ranking.iter().take(8) {
            println!(
                "  ({}, {}) [ranking] class={} gpu={} cpu={}",
                conflict.x, conflict.y, conflict.class, conflict.gpu, conflict.cpu
            );
        }
        if ranking.len() > 8 {
            println!("  ... {} more ranking conflicts", ranking.len() - 8);
        }
    }
}
