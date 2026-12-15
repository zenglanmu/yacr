//! iOS entry point: the Tauri mobile application + single event loop.
//!
//! The iOS host is driven from the **Tauri event loop** (`RunEvent::MainEventsCleared`)
//! on the main thread; there is no second event loop. On exit/teardown the CAD
//! surface is stopped and released (surface before webview/window) and the
//! in-DOM popup modal gate is cleared.
//!
//! Non-iOS targets get an explicit NOT IMPLEMENTED error instead of a silently
//! empty GUI: none of the `tauri`/UIKit/renderer dependencies are active there.

#[cfg(target_os = "ios")]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let launch = cad_ui_core::launch::LaunchOptions {
        probe_only: std::env::var_os("YACR_PROBE_ONLY").is_some(),
        ..cad_ui_core::launch::LaunchOptions::default()
    };
    let shared = crate::host::new_shared(launch);
    // This carrier is always `native-below`, so it serves the plugin manager.
    let (config, _) = crate::platform::config_paths();
    let plugin_store: std::sync::Arc<dyn cad_platform::plugins::PluginStore> =
        match config.as_ref().and_then(|path| path.parent()) {
            Some(dir) => std::sync::Arc::new(cad_platform::plugins::FsPluginStore::new(
                dir.join(cad_platform::plugins::PLUGIN_DIRECTORY),
            )),
            None => std::sync::Arc::new(cad_platform::plugins::NonPersistentPluginStore),
        };
    cad_desktop_shell::plugins::configure_startup(&shared, Some(plugin_store), true);
    let telemetry = crate::host::new_render_telemetry();
    let setup_shared = shared.clone();
    let setup_telemetry = telemetry.clone();
    let run_shared = shared.clone();
    let run_telemetry = telemetry.clone();

    let app = tauri::Builder::default()
        .manage(crate::host::ProbeShared(shared.clone()))
        .invoke_handler(cad_desktop_shell::vendor::register_commands_with_vendor())
        .setup(move |app| {
            crate::host::init(app, &setup_shared, &setup_telemetry)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|error| {
            eprintln!("error: failed to build the tauri app: {error}");
            std::process::exit(1);
        });

    app.run(move |_app_handle, event| match event {
        tauri::RunEvent::MainEventsCleared => crate::host::tick(&run_shared, &run_telemetry),
        tauri::RunEvent::ExitRequested { .. } => {
            eprintln!("[probe] run event: ExitRequested");
            cad_desktop_shell::popup::on_process_exit(&run_shared);
            crate::host::close_presenter();
            crate::host::request_stop(&run_shared, &run_telemetry);
        }
        tauri::RunEvent::Exit => {
            eprintln!("[probe] run event: Exit");
            cad_desktop_shell::popup::on_process_exit(&run_shared);
            crate::host::close_presenter();
            crate::host::request_stop(&run_shared, &run_telemetry);
        }
        _ => {}
    });
}

/// Non-iOS targets: the iOS host is iOS only. Return an explicit error so a
/// caller never sees an empty success.
#[cfg(not(target_os = "ios"))]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    Err(
        "yacr-ios: the iOS host is built only for iOS targets; this platform is NOT IMPLEMENTED"
            .into(),
    )
}

#[cfg(all(test, not(target_os = "ios")))]
mod tests {
    #[test]
    fn a_non_ios_target_refuses_explicitly() {
        let error = super::run().expect_err("non-iOS run must fail");
        let text = error.to_string();
        assert!(text.contains("NOT IMPLEMENTED"), "{text}");
        assert!(text.starts_with("yacr-ios:"), "{text}");
    }
}
