//! iOS implementation of the release-page platform seam.
//!
//! The fixed URL (never caller input) is handed to `UIApplication.openURL:` so
//! the system browser opens it. `openURL` requires the main thread; when the IPC
//! command arrives on another thread this hops through
//! `AppHandle::run_on_main_thread` with a bounded wait. A `false` return or a
//! timeout is a real `update.open_url_failed` error, never a fabricated
//! `accepted: true`.

#[cfg(target_os = "ios")]
use cad_desktop_shell::release::ShellReleaseOpener;

/// Opens the fixed release URL through UIKit.
#[cfg(target_os = "ios")]
pub struct IosReleaseOpener {
    app: tauri::AppHandle,
}

#[cfg(target_os = "ios")]
impl IosReleaseOpener {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}

#[cfg(target_os = "ios")]
#[allow(deprecated)]
fn open_on_main_thread(url: &str) -> Result<(), String> {
    use objc2::MainThreadMarker;
    use objc2_foundation::{NSString, NSURL};
    use objc2_ui_kit::UIApplication;

    let mtm = MainThreadMarker::new()
        .ok_or_else(|| "the UIKit URL opener requires the main thread".to_string())?;
    let text = NSString::from_str(url);
    let nsurl = NSURL::URLWithString(&text).ok_or_else(|| format!("invalid release URL: {url}"))?;
    let app = UIApplication::sharedApplication(mtm);
    if app.openURL(&nsurl) {
        Ok(())
    } else {
        Err("UIApplication.openURL refused the URL".to_string())
    }
}

#[cfg(target_os = "ios")]
impl ShellReleaseOpener for IosReleaseOpener {
    fn open_url(&self, url: &str) -> Result<(), String> {
        use objc2::MainThreadMarker;
        use std::sync::mpsc;
        use std::time::Duration;

        if MainThreadMarker::new().is_some() {
            return open_on_main_thread(url);
        }
        let owned = url.to_string();
        let (tx, rx) = mpsc::sync_channel::<Result<(), String>>(1);
        self.app
            .run_on_main_thread(move || {
                let _ = tx.send(open_on_main_thread(&owned));
            })
            .map_err(|error| format!("main-thread dispatch failed: {error}"))?;
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(result) => result,
            Err(_) => Err("timed out waiting for the main thread".to_string()),
        }
    }
}
