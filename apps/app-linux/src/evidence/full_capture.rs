//! `YACR_PROBE_CAPTURE_FULL`: write the real full-window composite PNG.
//!
//! Evidence-only, default OFF. At `YACR_PROBE_CAPTURE_FULL_AT` seconds the
//! driver asks the host for the same image `cad_capture_full` serves (CAD
//! readback + WebKitGTK `WebView::snapshot`, composited in Rust) and writes it
//! to `YACR_PROBE_CAPTURE_FULL`. It never uses a system screenshot tool, never
//! reads the desktop framebuffer and never unlocks the session.
//!
//! `YACR_PROBE_CAPTURE_FULL_EXIT=1` exits the app with status 0 (or 1 on
//! failure) right after the write, so a real-file capture run is bounded. The
//! stable log prefix is `[probe] full capture:`.

use std::path::PathBuf;
use std::time::Duration;

/// Output PNG path; setting it enables the driver.
const ENV_PATH: &str = "YACR_PROBE_CAPTURE_FULL";
/// Whole seconds after host init before the capture (default 12).
const ENV_AT: &str = "YACR_PROBE_CAPTURE_FULL_AT";
/// Exit the app right after the capture (`0` ok, `1` failure).
const ENV_EXIT: &str = "YACR_PROBE_CAPTURE_FULL_EXIT";

/// Default delay: the same settling point the CAD evidence scripts use.
const DEFAULT_AT_SECONDS: u64 = 12;
/// Floor: before the first real paint/upload there is nothing to capture.
const MIN_AT_SECONDS: u64 = 1;

/// Schedule the full-capture evidence driver if `YACR_PROBE_CAPTURE_FULL` is set.
pub fn maybe_spawn_full_capture(
    app: &tauri::AppHandle,
    shared: std::sync::Arc<std::sync::Mutex<crate::host::Shared>>,
) {
    let Some(path) = std::env::var_os(ENV_PATH).map(PathBuf::from) else {
        return;
    };
    if path.as_os_str().is_empty() {
        eprintln!("[probe] full capture: ignored empty {ENV_PATH}");
        return;
    }
    let (at, note) = parse_at(std::env::var(ENV_AT).ok().as_deref());
    if let Some(note) = note {
        eprintln!("[probe] full capture: {note}");
    }
    let exit = std::env::var_os(ENV_EXIT).is_some();
    eprintln!(
        "[probe] full capture: enabled path={} at={at}s exit={exit}",
        path.display()
    );

    let app = app.clone();
    if let Err(error) = std::thread::Builder::new()
        .name("probe-full-capture".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(at));
            let result = crate::main_thread::on_main_thread(&app, move || {
                crate::host::complete_capture_png(&shared)
            });
            match result {
                Ok((width, height, png)) => match std::fs::write(&path, &png) {
                    Ok(()) => {
                        eprintln!(
                            "[probe] full capture: wrote={} width={width} height={height} bytes={}",
                            path.display(),
                            png.len()
                        );
                        if exit {
                            app.exit(0);
                        }
                    }
                    Err(error) => {
                        eprintln!(
                            "[probe] full capture: write_failed path={} error={error}",
                            path.display()
                        );
                        if exit {
                            app.exit(1);
                        }
                    }
                },
                Err(error) => {
                    eprintln!("[probe] full capture: failed error={error}");
                    if exit {
                        app.exit(1);
                    }
                }
            }
        })
    {
        eprintln!("[probe] full capture: failed to spawn driver: {error}");
    }
}

/// Parse `YACR_PROBE_CAPTURE_FULL_AT`, reporting a fallback rather than silently
/// accepting garbage.
fn parse_at(raw: Option<&str>) -> (u64, Option<String>) {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return (DEFAULT_AT_SECONDS, None);
    };
    match raw.parse::<u64>() {
        Ok(value) if value >= MIN_AT_SECONDS => (value, None),
        Ok(value) => (
            MIN_AT_SECONDS,
            Some(format!(
                "{ENV_AT}={value} is below the {MIN_AT_SECONDS}s floor; using {MIN_AT_SECONDS}s"
            )),
        ),
        Err(_) => (
            DEFAULT_AT_SECONDS,
            Some(format!(
                "{ENV_AT}={raw:?} is not a whole number of seconds; using {DEFAULT_AT_SECONDS}s"
            )),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_delay_parser_is_bounded_and_explicit() {
        assert_eq!(parse_at(None), (DEFAULT_AT_SECONDS, None));
        assert_eq!(parse_at(Some("20")), (20, None));
        assert_eq!(parse_at(Some("0")).0, MIN_AT_SECONDS);
        assert_eq!(parse_at(Some("abc")).0, DEFAULT_AT_SECONDS);
        assert!(parse_at(Some("abc")).1.is_some());
    }
}
