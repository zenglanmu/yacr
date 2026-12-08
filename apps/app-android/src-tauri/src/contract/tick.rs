#![allow(unused_imports, unused_macros)]
use super::*;

/// The owner tick (`host` module, Android only).
pub(crate) const TICK: &str = include_str!("../host/tick.rs");
/// The owner tick's drained command/input batch (Android only).
pub(crate) const TICK_COMMANDS: &str = include_str!("../host/tick_commands.rs");
/// The surface/presenter modules (Android only).
pub(crate) const SURFACE: &str = concat!(
    include_str!("../surface.rs"),
    include_str!("../surface/frame.rs"),
    include_str!("../surface/refusal.rs"),
);
/// The Android file contracts (compiled on the development host too).
pub(crate) const PLATFORM: &str = concat!(
    include_str!("../platform.rs"),
    include_str!("../platform/android_files.rs"),
    include_str!("../platform/load_file.rs"),
);
/// The SAF JNI bridge (Android only).
pub(crate) const SAF: &str = include_str!("../saf.rs");
/// The Tauri entry point and the seams it registers (Android only).
pub(crate) const HOST: &str = include_str!("../host.rs");
/// The BIM query seam (refusal half host-compiled, marshalling half Android only).
pub(crate) const HOST_READ: &str = include_str!("../host_read.rs");
/// The popup seam (toolkit-neutral `PopupOps` + the Android marshalling half).
pub(crate) const POPUP: &str = include_str!("../popup.rs");
/// The Android release-page opener (Android only).
pub(crate) const RELEASE: &str = include_str!("../release.rs");
/// The committed Kotlin Activity the JNI bridges call into (Android only).
pub(crate) const MAIN_ACTIVITY: &str =
    include_str!("../../gen/android/app/src/main/java/io/github/zenglanmu/yacr/MainActivity.kt");
/// The slice of `source` between the `start` anchor and the next `end` anchor.
///
/// Used to scope an assertion to one match arm: a bare `contains` over the whole
/// file would be satisfied by an unrelated arm (a false gate). A missing anchor
/// panics with its own name, so a renamed anchor fails the test instead of passing
/// vacuously.
pub(crate) fn slice_between<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let from = source
        .find(start)
        .unwrap_or_else(|| panic!("missing anchor: {start}"));
    let to = source[from..]
        .find(end)
        .map(|offset| from + offset)
        .unwrap_or_else(|| panic!("missing end anchor {end} after {start}"));
    &source[from..to]
}
#[test]
pub(crate) fn the_tick_creates_the_session_only_after_the_accepted_layout_rect() {
    // The session is created only once (a) CAD is enabled and (b) the chrome has
    // reported its layout rect; the surface source must be able to report first, and
    // the tick can never invent a canvas, a document or a frame.
    assert!(
        TICK.contains(
            "if cad_mode && metrics.is_some() && CAD.with(|cell| cell.borrow().is_none())"
        ),
        "session creation must be gated on a valid accepted layout rect and a missing session"
    );
    // The surface metrics are installed both before `CadSession::new` and per tick.
    assert!(
        TICK.contains("env.surface.set_metrics(metrics?);"),
        "the tick must report the surface metrics before the session is created"
    );
}
#[test]
pub(crate) fn the_visible_cad_rect_is_reported_with_its_origin() {
    // The shared layout helper validates the rect against the window and keeps the
    // rect origin; the tick must not go back to "the canvas is the whole surface".
    assert!(
        TICK.contains("cad_ui_core::layout::window_surface_metrics(&rect, window_logical, scale)"),
        "the tick must derive SurfaceMetrics from the accepted rect, not the full window"
    );
    assert!(
        TICK.contains("env.surface.set_metrics(metrics)"),
        "the accepted rect metrics must reach the platform surface source"
    );
    assert!(
        !TICK.contains("logical: [f64::from(width) / scale, f64::from(height) / scale]"),
        "the tick must not report the full surface as the CAD content size"
    );
}
#[test]
pub(crate) fn the_render_target_stays_the_full_surface() {
    // The swapchain extent is the native window; the camera placement happens in
    // the engine. `surface.rs` must keep sizing the target from the presenter.
    let render_call = SURFACE
        .find("session.render(logical, scale)")
        .expect("the presenter must call session.render(logical, scale)");
    let logical = &SURFACE[..render_call];
    let assignment = logical
        .rfind("let logical = [f64::from(width) / scale, f64::from(height) / scale];")
        .expect("surface.rs must derive the render target logical size from the surface");
    assert!(
        render_call > assignment,
        "the full-surface size must feed the render call"
    );
}
#[test]
pub(crate) fn the_native_session_installs_the_ymodel_archive_and_recovery_store() {
    // SAVE writes only `.ymodel` (ADR-0041 D1), so a carrier without this adapter
    // cannot save anything at all. The archive is the carrier's composition:
    // `cad-store-zip` may only be linked here, and the tick must install it on the
    // one native session. `set_persistence` is the recovery snapshot store, which
    // must be installed exactly once the `nativeAssetsReady` handshake names
    // `filesDir` (never invented).
    assert!(
        TICK.contains("session.set_document_archive(Some(crate::ymodel_archive::ZipArchive::new()"),
        "the tick must install the carrier's .ymodel archive"
    );
    assert!(
        TICK.contains("install_recovery_store(&session);"),
        "the session must be given the recovery store at creation"
    );
    assert!(
        TICK.contains("install_recovery_store(session);"),
        "a late nativeAssetsReady handshake must still install the recovery store"
    );
    assert!(
        TICK.contains(
            "session.set_persistence(Some(crate::recovery_store::FsRecoveryStore::new(dir)"
        ),
        "the recovery store must be the filesDir/recovery FsRecoveryStore"
    );
    assert!(
        !TICK.contains("NoRecovery"),
        "the host must not install the explicit 'no recovery' stub"
    );
}
#[test]
pub(crate) fn the_native_session_installs_the_mesh_kernel() {
    // ADR-0061 P-MESH-1a/1b: the mesh modeler is the carrier's composition, like
    // the `.ymodel` archive. The shared layers never link the kernel, so a
    // carrier that forgets this line silently loses mesh booleans/repairs (it
    // still refuses by name, but the capability is gone). Pin the injection.
    assert!(
        TICK.contains("session.set_mesh_modeler(Some(std::sync::Arc::new("),
        "the tick must install the carrier's mesh modeler"
    );
    assert!(
        TICK.contains("cad_kernel_manifold::ManifoldMeshModeler::new()"),
        "the injected mesh modeler must be the real manifold-rust implementation"
    );
}
#[test]
pub(crate) fn the_saf_save_path_never_claims_an_atomic_replace_or_a_backup_it_did_not_keep() {
    // SAF has no atomic replace: a write truncates, and the sibling `.bak` create
    // is best effort. The carrier therefore keeps the previous-bytes read, the
    // staged write and the `save.no_backup` notice in one module, and the tick
    // publishes that key only through the real status snapshot.
    const SAF_WRITE: &str = include_str!("../platform/saf_write.rs");
    assert!(
        SAF_WRITE.contains("pub const SAVE_NO_BACKUP_STATUS: &str = \"save.no_backup\";"),
        "the notice key must be the catalog's own save.no_backup"
    );
    assert!(
        SAF_WRITE.contains("fn overwrite_safety(backup_written: bool) -> OverwriteSafety"),
        "the capability decision must live in one function with its doc comment"
    );
    assert!(
        SAF_WRITE.contains("let previous = io.read(uri)?;"),
        "an overwrite must read the current bytes first"
    );
    // Rust stages the encoded bytes in an app-cache file, then the Kotlin lane
    // streams that file into the provider (no `byte[]` crosses JNI).
    const PICKER: &str = include_str!(
        "../../gen/android/app/src/main/java/io/github/zenglanmu/yacr/DocumentPicker.kt"
    );
    assert!(
        PICKER.contains("File.createTempFile(\"yacr-write-\", \".bin\", activity.cacheDir)"),
        "the write path must hand Rust an app-cache staging file"
    );
    assert!(
        PICKER.contains("output.fd.sync()"),
        "the staged file must be synced before the provider is touched"
    );
    assert!(
        PICKER.contains("fun documentWriteSiblingBackupFromPath("),
        "the sibling .bak create must exist on the Kotlin lane"
    );
    // And the notice reaches the chrome: the tick folds it into the mirrored
    // status when the session itself has no error.
    assert!(
        TICK.contains("snapshot.error = Some(crate::platform::SAVE_NO_BACKUP_STATUS.to_string());"),
        "the tick must publish the latched notice in the status snapshot"
    );
}
#[test]
pub(crate) fn an_opened_ymodel_is_decoded_by_the_archive_and_never_offered_to_a_connector() {
    // (b) The SAF delivery is only `FileEvent::Opened`; the format decision is the
    // shared host's, and it must route `.ymodel` to the carrier archive **before**
    // any importer. The Android platform layer therefore names no importer at all:
    // there is no second open funnel here that could hand these bytes to a
    // connector probe.
    assert!(
        !PLATFORM.contains("cad_import"),
        "the Android file contracts must not call an importer"
    );
    assert!(
        !PLATFORM.contains("open_bytes"),
        "the Android file contracts must not open bytes; the shared host owns that"
    );
    const SHARED_OPEN: &str = concat!(
        include_str!("../../../../../crates/cad-host/src/open.rs"),
        include_str!("../../../../../crates/cad-host/src/open/open_configured_drawing.rs"),
        include_str!("../../../../../crates/cad-host/src/open/poll_solid_boolean.rs"),
    );
    // The anchors are single-line signatures; the split owner modules may wrap
    // them and add a trailing comma, so compare whitespace-insensitively and
    // ignore `,)` (the anchor text stays exact).
    let compact = |source: &str| {
        source
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>()
            .replace(",)", ")")
    };
    let shared_open = compact(SHARED_OPEN);
    let ymodel_route = shared_open
        .find(&compact("if policy::is_ymodel_target(&target) {"))
        .expect("the shared open funnel must recognize a .ymodel target");
    let importer_probe = shared_open
        .find(&compact("open_bytes_with_xref("))
        .expect("the shared open funnel must reach the importer for other formats");
    assert!(
        ymodel_route < importer_probe,
        "a .ymodel must be decoded by the archive before any importer probe"
    );
    // The archive open is the same call the Linux carrier uses
    // (`archive.read`), not an importer: `deliver_ymodel_open` must be present.
    assert!(
        shared_open.contains(&compact(
            "fn deliver_ymodel_open(&self, target: FileTarget, bytes: Arc<[u8]>)"
        )),
        "the shared funnel must keep the archive open path"
    );
}
#[test]
pub(crate) fn the_carrier_never_fabricates_a_document_or_an_open_funnel() {
    // Built at run time so this file's own assertion text cannot satisfy the check.
    let from_bytes = concat!("from", "_bytes");
    let open_funnel = concat!("open_configured", "_drawing");
    assert!(
        !TICK.contains(from_bytes),
        "the tick must not fabricate a document from bytes"
    );
    assert!(
        !TICK.contains(open_funnel),
        "the tick must not call a configured-drawing open funnel"
    );
    // The environment's drawing is `None`: the session starts from the shared host
    // core's built-in document, never from invented file bytes. A real open arrives
    // as a platform `FileEvent`, not as a startup drawing.
    assert!(
        HOST.contains("drawing: None"),
        "the Android composition must not open a drawing it cannot read"
    );
}
#[test]
pub(crate) fn the_open_funnel_is_the_platform_and_never_the_tick() {
    // The only open funnel is `AndroidFiles` -> the SAF bridge. The tick cannot
    // open bytes itself; it drains the platform queue.
    assert!(
        PLATFORM.contains("saf::launch_open"),
        "begin_open must launch the SAF picker through the platform"
    );
    assert!(
        SAF.contains("documentLaunchOpen"),
        "the platform funnel must reach the Kotlin documentLaunchOpen method"
    );
    assert!(
        SAF.contains("documentReadUri"),
        "the opened bytes must come from the Kotlin documentReadUri method"
    );
}
#[test]
pub(crate) fn the_file_poll_only_drains_the_platform_queue() {
    // `poll` must translate a real platform result and return the queue; it must
    // never construct an empty `Vec` (a fake "nothing happened" success is not an
    // event, and a fabricated event is forbidden).
    let body = slice_between(PLATFORM, "fn poll(&self) -> Vec<FileEvent> {", "\n    }\n}");
    assert!(
        body.contains("saf::poll"),
        "the Android poll must read the SAF bridge result"
    );
    assert!(
        body.contains("std::mem::take(&mut *self.events.borrow_mut())"),
        "poll must return the platform-owned event queue"
    );
    assert!(
        !body.contains("Vec::new()"),
        "poll must not fabricate an empty success"
    );
}
#[test]
pub(crate) fn the_tick_moves_partition_local_input_into_canvas_space_before_the_session() {
    // The native surface is the full window while the chrome reports positions
    // relative to its `.native-input` rect, so the origin must be added *before*
    // `handle_inputs` — a pick/hover anchor is otherwise offset by the partition.
    // The batch lives in its own sibling module now; check the combined source.
    let tick = format!("{TICK}\n{TICK_COMMANDS}");
    let translate = tick
        .find("crate::input::canvas_position(")
        .expect("the tick must translate partition-local input into canvas space");
    let handle = tick
        .find("session.handle_inputs(")
        .expect("the tick must feed the session");
    assert!(
        translate < handle,
        "the partition origin must be applied before the session sees the input"
    );
    // Keyed on the protocol's own wire spelling (not a parallel enum), so the
    // partition-local kinds are classified in exactly one place.
    let drain = &tick[translate..handle];
    assert!(
        drain.contains("input.kind.as_str(),"),
        "the translation must classify the real input kind"
    );
    assert!(
        drain.contains("partition_origin"),
        "the translation must use the accepted layout rect's origin"
    );
    // Input positions are CSS px measured with the WebView's dpr; the camera
    // viewport must use that same ratio. Falling back to `tao`'s separately
    // reported density scales the whole input space and moves the pinch anchor.
    assert!(
        TICK.contains("crate::input::canvas_scale("),
        "the tick must derive the canvas scale from the WebView dpr (canvas_scale)"
    );
}
#[test]
pub(crate) fn a_refused_surface_reaches_cad_status_as_a_present_error() {
    // A refusal must be visible in `cad_status.error`, not only in the transient
    // `ProbeStatus`: the chrome can then say why the CAD area is dark.
    let arm = slice_between(TICK, "SurfaceStep::Refused { reason } =>", "flush(shared);");
    assert!(
        arm.contains(r#"let text = format!("native surface refused: {reason}");"#),
        "the refusal text must be built once and reused verbatim"
    );
    assert!(
        arm.contains("state.shell.status.error = Some(text.clone());"),
        "the probe status must carry the refusal"
    );
    assert!(
        arm.contains("note_host_error(&mut state.shell, HostErrorKind::Present, text);"),
        "the refusal must also be a `Present` host error (the projected cad_status.error)"
    );
    // A refusal returns before the session exists, so without a published status the
    // shared projection would have nothing to attach the host error to and the chrome
    // would read `cad_status.error = null`.
    assert!(
        arm.contains("state.shell.cad_status = Some(unsupported_status(None));"),
        "a refusal before any session must still publish a status the projection can fill"
    );
}
#[test]
pub(crate) fn a_missing_vulkan_presenter_emits_the_stable_gpu_marker() {
    // A free-form `[probe]` line is not machine-readable: `logcat` evidence
    // classifies GPU refusals on the stable `yacr: unsupported-gpu:` prefix, exactly
    // like the software-adapter refusal.
    let arm = slice_between(
        SURFACE,
        "no Vulkan presenter could be created",
        "remember_refusal(",
    );
    assert!(
        arm.contains(r#"log::error!("{}", policy::unsupported_gpu_marker("no-vulkan-adapter"));"#),
        "the no-adapter refusal must emit the stable unsupported-gpu marker"
    );
    // And the marker is the shared policy line, not a re-spelled literal.
    assert_eq!(
        policy::unsupported_gpu_marker("no-vulkan-adapter"),
        format!("{}no-vulkan-adapter", policy::UNSUPPORTED_GPU_PREFIX)
    );
}
#[test]
pub(crate) fn the_presenter_is_dropped_before_its_native_window_and_detaches_on_drop() {
    // Field order is the drop order: after `Drop` runs, the swapchain goes before
    // the window it targets.
    let start = SURFACE
        .find("struct LiveSurface {")
        .expect("LiveSurface must be declared in surface.rs");
    let body = &SURFACE[start..];
    let presenter = body
        .find("presenter: SurfaceProbePresenter")
        .expect("the presenter field must be declared");
    let window = body
        .find("window: ndk::native_window::NativeWindow")
        .expect("the window field must be declared");
    assert!(
        presenter < window,
        "the presenter field must be declared before the window field"
    );

    // The borrowed device is detached first, on **every** drop path — including the
    // tick thread's exit, where the thread-local is dropped by its TLS destructor and
    // no explicit `release()` runs.
    let drop_body = slice_between(SURFACE, "impl Drop for LiveSurface {", "\n}");
    assert!(
        drop_body.contains("self.session.take()"),
        "the drop path must take the attached session"
    );
    assert!(
        drop_body.contains("detach_device()"),
        "the drop path must detach the borrowed device before the presenter is dropped"
    );
    // `release()` must go through the same drop (no second, divergent path).
    let release_fn = slice_between(SURFACE, "pub fn release() {", "\n}");
    assert!(
        release_fn.contains("drop(live)"),
        "the explicit release must use the same drop path"
    );
}
