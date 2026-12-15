//! Tauri setup for the iOS host: the Tauri-created window/WKWebView from
//! `tauri.conf.json` plus the native CAD child `UIView` below it.
//!
//! Composition contract (same direction as Linux/Windows/macOS):
//! - the window/webview are created by Tauri from `app.windows` (label `main`)
//!   before `setup` runs; the host never creates a second window/webview;
//! - the WKWebView is transparent (wry's `drawsBackground = NO` from
//!   `transparent: true`), so the React chrome blends with the CAD child below;
//! - the CAD `UIView` is installed **after** the webview exists, because the
//!   WKWebView is its ordering anchor; it is display-only and kept directly
//!   below the webview by [`crate::ios_surface`];
//! - no second document authority: the only CAD state is the shared
//!   `CadSession` created on the tick thread.

use std::sync::{Arc, Mutex};

use cad_host::{HostOptions, StartDocument};
use cad_platform::ConfigStore;
use cad_ui_core::i18n::host_locale_tag;
use cad_ui_core::unsupported_status;

use super::popup::install_renderer_crash_hook;
use super::{
    close_presenter, lock, lock_telemetry, register_seams, request_stop, CadEnv, RenderTelemetry,
    Shared, WEBVIEW_LABEL, WINDOW_LABEL,
};

/// Build the app-side seams and CAD platform composition for the Tauri-created
/// mobile window/webview.
///
/// Runs on the main thread during Tauri `setup`.
pub fn init(
    app: &mut tauri::App,
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::Manager;

    crate::main_thread::record_main_thread();

    let window = app.get_window(WINDOW_LABEL).ok_or_else(|| {
        format!("the Tauri iOS window '{WINDOW_LABEL}' was not created from app.windows")
    })?;
    let webview = app.get_webview(WEBVIEW_LABEL).ok_or_else(|| {
        format!("the Tauri iOS webview '{WEBVIEW_LABEL}' was not created from app.windows")
    })?;

    // Renderer-crash lifecycle trigger ④ has no Tauri iOS hook; the seam logs
    // the documented gap instead of fabricating a crash notification.
    install_renderer_crash_hook(&webview, shared);

    // The webview's controller/WKWebView pointers are only available through the
    // asynchronous `with_webview` callback. Capture them (as opaque `usize`) and
    // let the main-thread tick install the native child view once they arrive.
    webview.with_webview(|platform| {
        crate::host::note_webview_handles(
            platform.inner() as usize,
            platform.view_controller() as usize,
        );
    })?;

    // Window events: log lifecycle and release the surface before teardown.
    let events_shared = shared.clone();
    let events_telemetry = telemetry.clone();
    window.on_window_event(move |event| match event {
        tauri::WindowEvent::Resized(size) => {
            eprintln!(
                "[probe] UIWindow event: window resized to {}x{}",
                size.width, size.height
            );
        }
        tauri::WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
            eprintln!("[probe] UIWindow event: scale factor {scale_factor}");
        }
        tauri::WindowEvent::Focused(focused) => {
            eprintln!("[probe] UIWindow event: focused={focused}");
        }
        tauri::WindowEvent::CloseRequested { .. } => {
            eprintln!("[probe] UIWindow event: close requested; closing surface first");
            close_presenter();
        }
        tauri::WindowEvent::Destroyed => {
            eprintln!("[probe] UIWindow event: destroyed; requesting stop");
            request_stop(&events_shared, &events_telemetry);
        }
        _ => {}
    });

    // Register the app-side seams before any IPC command can run.
    register_seams(app.handle(), shared, telemetry);

    let no_gpu = lock_telemetry(telemetry).no_gpu;
    lock(shared).window = Some(window);

    // ---- CAD platform composition (main thread; `Rc`, kept in a TLS) ----
    let launch = lock(shared).launch.clone();
    if !launch.probe_only {
        match crate::platform::ReactFiles::new(host_locale_tag(), app.handle().clone()) {
            Ok(files) => {
                let (config, preference) = crate::platform::config_paths();
                let config_store: std::rc::Rc<dyn ConfigStore> = match (config, preference) {
                    (Some(config), Some(preference)) => {
                        std::rc::Rc::new(crate::platform::ReactConfigStore::new(config, preference))
                    }
                    _ => std::rc::Rc::new(crate::platform::ReactConfigStore::non_persistent()),
                };
                let fonts_dir = launch
                    .fonts_dir
                    .clone()
                    .or_else(crate::platform::bundled_font_dir);
                let env = CadEnv {
                    files: std::rc::Rc::new(files),
                    config: config_store,
                    surface: crate::platform::ReactSurface::new(),
                    options: HostOptions {
                        fonts: Vec::new(),
                        fonts_dir,
                        images_dir: launch.images_dir.clone(),
                        headless: false,
                        drawing: launch.drawing.clone(),
                        // production starts with no document: the user sees the
                        // start page until they choose NEW or OPEN
                        document_at_start: StartDocument::Empty,
                        size: launch.size,
                    },
                };
                super::CAD_ENV.with(|cell| *cell.borrow_mut() = Some(env));
            }
            Err(error) => {
                let text = format!("{error:?}");
                eprintln!("[probe] CAD platform init FAILED: {text}");
                lock(shared).shell.cad_status = Some(unsupported_status(Some(text)));
            }
        }
    }

    if no_gpu {
        eprintln!("[probe] YACR_PROBE_NO_GPU: CAD child surface skipped (React-only baseline)");
    }

    // Keep the single event loop awake so the host renders continuously.
    let wake_pending = lock_telemetry(telemetry).wake_pending.clone();
    let pump = crate::redraw::RedrawPump::spawn(app.handle(), wake_pending);
    lock_telemetry(telemetry).redraw_pump = Some(pump);
    Ok(())
}
