#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn resource_generations_survive_unpublished_clear_and_replacement() {
    let drawing = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(drawing));
    session.prepare().unwrap();
    let before = session.current_prepared_scene().unwrap().base_revision;

    let first_cache = Arc::new(DecodedImageCache::new());
    assert!(session.set_images(Some(first_cache.clone())));
    let first_generation = session.0.borrow().images_generation;
    assert!(!session.set_images(Some(first_cache)));
    assert_eq!(session.0.borrow().images_generation, first_generation);
    assert!(session.set_images(None));
    assert_eq!(session.0.borrow().images_generation, first_generation + 1);
    assert!(session.set_images(Some(Arc::new(DecodedImageCache::new()))));
    assert_eq!(session.0.borrow().images_generation, first_generation + 2);

    let first_fonts = Arc::new(FontEngine::new());
    assert!(session.set_fonts(Some(first_fonts.clone())));
    let font_generation = session.0.borrow().fonts_generation;
    assert!(!session.set_fonts(Some(first_fonts)));
    assert_eq!(session.0.borrow().fonts_generation, font_generation);
    assert!(session.set_fonts(None));
    assert_eq!(session.0.borrow().fonts_generation, font_generation + 1);
    assert!(session.set_fonts(Some(Arc::new(FontEngine::new()))));
    assert_eq!(session.0.borrow().fonts_generation, font_generation + 2);
    assert!(!session.preparation_current());

    session.prepare().unwrap();
    let after = session.current_prepared_scene().unwrap().base_revision;
    assert!(
        after > before,
        "resource generations must invalidate the base even without an intermediate publication"
    );
}
#[test]
pub(crate) fn diagnostics_read_is_pure_and_never_labels_a_success() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let input_before = session.input_revision();
    let view_before = session.view_revision();
    let frames_before = session.frames_rendered();
    let first = session.diagnostics();
    let second = session.diagnostics();
    // Repeated reads are identical (no time/state dependent drift).
    assert_eq!(first, second);
    // Reading diagnostics must not advance revisions or render anything.
    assert_eq!(session.input_revision(), input_before);
    assert_eq!(session.view_revision(), view_before);
    assert_eq!(session.frames_rendered(), frames_before);
    // A fresh, device-less session is Detached and never a fabricated Ready /
    // current scene.
    assert_eq!(first.gate, RenderGateReason::Detached);
    assert_eq!(first.lifecycle, "detached");
    assert_eq!(first.ready_revision, None);
    assert_eq!(first.ready_base_revision, None);
    assert_eq!(first.prepared_token, None);
    assert_eq!(first.prepared_identity, None);
    assert!(!first.runtime.uploading);
    assert_eq!(first.runtime.upload, None);
    assert_eq!(first.runtime.frames_rendered, 0);
    assert_eq!(first.runtime.uploads_started, 0);
    assert_eq!(first.runtime.upload_revision_resets, 0);
    assert_eq!(first.runtime.ready_none_clears, 0);
}
#[test]
pub(crate) fn the_host_gpu_budget_percentage_is_remembered_without_a_device() {
    // The Linux host applies the Options percentage before the first device
    // attach (and after a re-attach, which builds a fresh renderer), so the
    // policy must live on the session state, not only on a live `Renderer`.
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    assert_eq!(
        session.gpu_budget_config(),
        GpuBudgetConfig::default(),
        "no host policy: the renderer's own 90 % default"
    );
    assert!(session.set_gpu_budget_percent(55));
    assert_eq!(session.gpu_budget_config().percent_of_vram, 55);
    // No device is attached, so there is no measurement and no fabricated report.
    assert!(session.gpu_memory_report().is_none());
    assert!(session.gpu_budget_refusal().is_none());
}
#[test]
pub(crate) fn an_explicit_gpu_budget_cap_survives_a_percentage_change() {
    // `explicit_bytes > percent_of_vram > estimate` is the renderer's documented
    // precedence; changing the percentage in the dialog must not silently drop a
    // byte cap the process was started with.
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let config = GpuBudgetConfig {
        percent_of_vram: 40,
        explicit_bytes: Some(1024),
        refuse_at: 0.75,
    };
    assert!(session.set_gpu_budget_config(config));
    assert_eq!(session.gpu_budget_config(), config);
    assert!(session.set_gpu_budget_percent(60));
    assert_eq!(
        session.gpu_budget_config(),
        GpuBudgetConfig {
            percent_of_vram: 60,
            ..config
        },
        "the explicit cap and refusal fraction are preserved"
    );
    // The same policy applies to the next attach: an explicit `None` here means
    // "no cap named by the host", and would otherwise re-enable the percentage.
    assert_eq!(
        session.gpu_budget_config().explicit_bytes,
        Some(1024),
        "only the percentage was replaced"
    );
}
/// Source/cfg contract: the render session must never reach for
/// `std::time::Instant::now()`.
///
/// That call panics on `wasm32-unknown-unknown` ("time not implemented on this
/// platform"), so a wasm host — the browser / Android `dom-canvas` carrier —
/// would trap on the first upload-timing or camera-settle sample. The monotonic
/// source here is `web_time::Instant`, which is a literal re-export of
/// `std::time::Instant` off wasm: the native measurement behaviour is unchanged,
/// the wasm32 build just stops panicking.
///
/// This is a **source** contract, not a runtime one: a native test binary cannot
/// reproduce the wasm trap, so it is asserted against the exact sources the
/// wasm32 build compiles. Comment lines are skipped (the rationale appears in
/// them), which is why the scan is line-based instead of a substring count.
#[test]
pub(crate) fn render_session_time_source_is_wasm_safe() {
    let sources = [
        ("render/mod.rs", include_str!("../mod.rs")),
        ("render/session_impl.rs", include_str!("../session_impl.rs")),
        (
            "render/runtime/session.rs",
            include_str!("../runtime/session.rs"),
        ),
    ];
    for (name, source) in sources {
        for (index, line) in source.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            assert!(
                !code.contains("std::time::Instant"),
                "{name}:{} uses std::time::Instant, which panics on wasm32; use the \
                 `web_time::Instant` alias: {line}",
                index + 1
            );
        }
    }
    // The alias must actually be the one in scope (a module that simply dropped
    // the import would fail to compile, but naming it keeps the contract local).
    assert!(
        include_str!("../mod.rs").contains("use web_time::Instant;"),
        "render/mod.rs must import the wasm-safe monotonic clock"
    );
    assert!(
        include_str!("../runtime/session.rs").contains("use web_time::Instant;"),
        "render/runtime/session.rs must import the wasm-safe monotonic clock"
    );
}
pub(crate) fn camera2d(center: [f64; 2], world_per_px: f64) -> Camera2d {
    Camera2d {
        center: Point3 {
            x: center[0],
            y: center[1],
            z: 0.0,
        },
        world_per_px,
        z_plane: 0.0,
    }
}
#[test]
pub(crate) fn canvas_placement_moves_only_the_camera_centre() {
    let placed = place_canvas_camera2d(
        camera2d([10.0, 20.0], 2.0),
        [1000.0, 800.0],
        [50.0, 120.0],
        [800.0, 500.0],
    )
    .expect("a valid rect places");
    // x: target half 500 - rect centre (50+400) = +50 -> camera centre moves +100
    assert!((placed.center.x - 110.0).abs() < 1e-12);
    // y (screen-down -> world-up): target half 400 - rect centre (120+250) = +30
    // -> the camera centre moves DOWN in world terms by 60.
    assert!((placed.center.y - (-40.0)).abs() < 1e-12);
    assert_eq!(placed.world_per_px, 2.0);
    assert_eq!(placed.center.z, 0.0);
}
#[test]
pub(crate) fn zero_offset_placement_is_bit_identical() {
    let camera = camera2d([123.25, -45.5], 0.75);
    let placed = place_canvas_camera2d(camera, [640.0, 480.0], [0.0, 0.0], [640.0, 480.0])
        .expect("the canvas is the target");
    assert_eq!(placed, camera);
}
#[test]
pub(crate) fn canvas_placement_matches_rect_local_screen_to_world() {
    // A fitted camera for an 800x500 canvas at 2.5 world/logical px.
    let camera = camera2d([1000.0, 2000.0], 2.5);
    let origin = [37.0, 92.95];
    let canvas = [411.43, 606.86];
    let target = [411.43, 914.29];
    let placed = place_canvas_camera2d(camera, target, origin, canvas).unwrap();
    for local in [
        [0.0, 0.0],
        [canvas[0] * 0.5, canvas[1] * 0.5],
        [canvas[0], canvas[1]],
        [canvas[0] * 0.25, canvas[1] * 0.8],
    ] {
        // Rect-local logical point under the viewport camera...
        let local_world = [
            camera.center.x + (local[0] - canvas[0] * 0.5) * camera.world_per_px,
            camera.center.y - (local[1] - canvas[1] * 0.5) * camera.world_per_px,
        ];
        // ...must equal the placed camera's world point at the surface position.
        let surface = [origin[0] + local[0], origin[1] + local[1]];
        let placed_world = [
            placed.center.x + (surface[0] - target[0] * 0.5) * placed.world_per_px,
            placed.center.y - (surface[1] - target[1] * 0.5) * placed.world_per_px,
        ];
        assert!(
            (local_world[0] - placed_world[0]).abs() < 1e-9,
            "x {local:?}"
        );
        assert!(
            (local_world[1] - placed_world[1]).abs() < 1e-9,
            "y {local:?}"
        );
    }
}
#[test]
pub(crate) fn canvas_placement_refuses_degenerate_rects() {
    let camera = camera2d([0.0, 0.0], 1.0);
    for (target, origin, canvas) in [
        ([0.0, 800.0], [0.0, 0.0], [800.0, 500.0]),
        ([1000.0, f64::NAN], [0.0, 0.0], [800.0, 500.0]),
        ([1000.0, 800.0], [-1.0, 0.0], [800.0, 500.0]),
        ([1000.0, 800.0], [0.0, 0.0], [0.0, 500.0]),
        ([1000.0, 800.0], [0.0, 0.0], [800.0, f64::INFINITY]),
    ] {
        assert!(place_canvas_camera2d(camera, target, origin, canvas).is_none());
    }
}
#[test]
pub(crate) fn a_canvas_placement_change_is_a_real_view_change() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let view = ViewSnapshot {
        canvas_origin: Some([0.0, 0.0]),
        ..ViewSnapshot::default()
    };
    assert!(session.apply_view_snapshot(view.clone()).unwrap());
    let moved = ViewSnapshot {
        canvas_origin: Some([0.0, 92.95]),
        ..view
    };
    assert!(session.apply_view_snapshot(moved.clone()).unwrap());
    assert_eq!(session.view_snapshot().canvas_origin, Some([0.0, 92.95]));

    let mut invalid = moved;
    invalid.canvas_origin = Some([f64::NAN, 0.0]);
    assert!(session.apply_view_snapshot(invalid).is_err());
}
#[test]
pub(crate) fn an_origin_less_snapshot_stays_accepted() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session
        .apply_view_snapshot(ViewSnapshot::default())
        .expect("the legacy origin-less snapshot stays accepted");
    assert_eq!(session.view_snapshot().canvas_origin, None);
}
/// A prepared scene with the given highlight verdict, mounted on a live session.
pub(crate) fn session_with_highlight(
    diagnostics: Vec<cad_domain::Diagnostic>,
    completeness: cad_domain::Completeness,
) -> RenderSessionHandle {
    let delta = Arc::new(controller::SceneDelta {
        stamp: cad_domain::TaskStamp::new(cad_domain::DocumentId(1), 1),
        added: Vec::new(),
        images: Vec::new(),
        masks: Vec::new(),
    });
    let ready = controller::PreparedScene {
        revision: 1,
        base_revision: 1,
        flags_revision: 0,
        base: controller::ResidentScene::from_prefix(delta.clone()),
        base_append: None,
        overwrites: Vec::new(),
        highlight: delta,
        entity_flags: Vec::new(),
        highlight_diagnostics: diagnostics,
        highlight_completeness: completeness,
        images: None,
    };
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    {
        let mut state = session.0.borrow_mut();
        state.controller.ready = Some(ready);
        // The mounted scene stands in for a published preparation of the current
        // input, so `current_prepared_scene` can read it back.
        state.prepared_identity = Some(state.input_revision);
    }
    session
}
pub(crate) fn diagnostic(message: &str) -> cad_domain::Diagnostic {
    cad_domain::Diagnostic {
        object: None,
        code: "test".into(),
        message: message.into(),
    }
}
/// A display approximation (`Partial`) must never be presented as the host-
/// visible error: `$PDMODE 0`'s plus-for-dot is the case a normal QCAD export
/// hits on open (`flange.dxf`), and the drawing has opened correctly.
#[test]
pub(crate) fn a_partial_overlay_diagnostic_is_not_a_host_error() {
    let message = "PDMODE 0 selects the dot base shape (0), which the Lines-only \
                   marker topology cannot draw";
    let session = session_with_highlight(
        vec![diagnostic(message)],
        cad_domain::Completeness::Partial(vec![message.into()]),
    );
    assert_eq!(
        session.view_diagnostic(),
        None,
        "a display approximation is not a host error"
    );
    // It is still recorded on the scene, so a host can inspect it.
    assert_eq!(
        session
            .current_prepared_scene()
            .expect("the mounted scene is readable")
            .highlight_diagnostics,
        vec![diagnostic(message)]
    );
}
/// A genuinely `Missing` highlight verdict still surfaces, because it names
/// something that could not be resolved at all (an unmatched selection ref).
#[test]
pub(crate) fn a_missing_overlay_diagnostic_stays_the_host_error() {
    let message = "highlight.unresolved: selection ref (entity 7) does not resolve";
    let session = session_with_highlight(
        vec![diagnostic(message)],
        cad_domain::Completeness::Missing(vec![message.into()]),
    );
    assert_eq!(session.view_diagnostic().as_deref(), Some(message));

    // A Missing verdict whose first diagnostic is a Partial approximation still
    // reports the missing reason, never the approximation.
    let approximation = "PDMODE 0 selects the dot base shape (0)";
    let session = session_with_highlight(
        vec![diagnostic(approximation), diagnostic(message)],
        cad_domain::Completeness::Missing(vec![message.into()]),
    );
    assert_eq!(session.view_diagnostic().as_deref(), Some(message));
}
/// The demotion is scoped to the highlight verdict: an explicit view diagnostic
/// is still the host error (a real view failure is not an overlay approximation).
#[test]
pub(crate) fn an_explicit_view_diagnostic_outranks_the_demoted_overlay_verdict() {
    let session = session_with_highlight(
        vec![diagnostic("PDMODE 0 approximation")],
        cad_domain::Completeness::Partial(vec!["PDMODE 0 approximation".into()]),
    );
    session.set_view_diagnostic(Some("camera refused".into()));
    assert_eq!(session.view_diagnostic().as_deref(), Some("camera refused"));
}
