//! Android host platform contracts (the `cad-platform` seam).
//!
//! This is the **explicitly limited** platform set of the Android v1 carrier:
//!
//! * [`AndroidFiles`] — [`cad_platform::PlatformFiles`] over the Storage Access
//!   Framework. On the Android target it drives the Kotlin `document*` picker /
//!   reader / writer through the JNI bridge (`crate::saf`) and queues the
//!   outcome as a [`FileEvent`]; the interaction purpose is owned here (armed),
//!   so an open result is never written as a save target and vice versa. On any
//!   other target every entry point is an explicit `CadError::Unsupported`
//!   naming the operation (the SAF bridge is Android-only) and `poll()` is empty.
//!   Nothing fabricates a document, a save target or an opened byte buffer.
//! * [`AndroidSurface`] — [`cad_platform::SurfaceSource`]: the CAD content
//!   rectangle and scale the React layout reports through `probe_input`, shared
//!   through an `Rc<Cell<..>>` exactly like the desktop `ReactSurface`. The native
//!   raster is the `SurfaceView` beneath the WebView, so the *pixels* are the
//!   platform's; this source is what the session validates canvas metrics against.
//! * [`AndroidConfigStore`] — [`cad_platform::ConfigStore`] over the app's private
//!   `filesDir` (`config.json`, `preference.json`), with the same `Absent` /
//!   `Text` / `Unreadable` answers and the same atomic replace as the desktop
//!   `ReactConfigStore`. The directory comes from the frozen `nativeAssetsReady`
//!   handshake (`filesDir` is the parent of the announced `fontsDir`); before that
//!   handshake the store keeps the honest non-persistent behaviour (reads
//!   `Absent`, writes `Unsupported`) rather than inventing a path.
//! * Resource resolution is `cad_host::DesktopResources` with
//!   `HostOptions.fonts_dir`/`images_dir` pointing at the directories the Kotlin
//!   lane extracted and announced through the frozen `nativeAssetsReady` JNI call
//!   ([`asset_dirs`]).
//!
//! The file contracts and the surface cell are **target-independent** on purpose:
//! their refusal tests run on the development host. Only the `nativeAssetsReady`
//! JNI entry point is Android-only (it needs a `JNIEnv`).

#![allow(unused_imports, unused_macros)]
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

use cad_domain::{CadError, CadResult};
use cad_platform::{
    ConfigLoad, ConfigStore, FileEvent, FilePurpose, FileTarget, PlatformFiles, SavePurpose,
    SurfaceMetrics, SurfaceSource,
};

#[cfg(not(target_os = "android"))]
use crate::policy;

#[cfg(any(target_os = "android", test))]
mod saf_state;

#[cfg(any(target_os = "android", test))]
mod saf_write;

#[cfg(any(target_os = "android", test))]
pub(crate) use saf_state::{cold_event, saf_event, SafState};

#[cfg(any(target_os = "android", test))]
pub use saf_write::{
    clear_save_without_backup_notice, overwrite_safety, save_without_backup_notice,
    OverwriteSafety, SAVE_NO_BACKUP_STATUS,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> FileTarget {
        FileTarget::from_path("/storage/emulated/0/Download/plan.dwg")
    }

    #[test]
    fn every_file_operation_is_an_explicit_unsupported_refusal() {
        let files = AndroidFiles::new();
        let refusals = [
            files.begin_open(),
            files.begin_open_target(&target()),
            files.begin_save(SavePurpose::SaveExport, "plan.dxf"),
            files.write_atomic(&target(), b"bytes"),
        ];
        for refusal in refusals {
            match refusal {
                Err(CadError::Unsupported(reason)) => {
                    assert!(reason.contains("not supported"), "{reason}");
                }
                other => panic!("expected an explicit Unsupported refusal, got {other:?}"),
            }
        }
    }

    #[test]
    fn nothing_is_fabricated_or_polled() {
        let files = AndroidFiles::new();
        assert!(files.poll().is_empty(), "no file event may be invented");
        // Recording a source is bookkeeping only (ADR-0041 D4): no write is
        // refused because it names the opened file.
        files.set_source(Some(&target()));
        files.set_source(None);
        assert!(files.poll().is_empty());
    }

    #[test]
    fn the_surface_source_reports_only_what_the_layout_reported() {
        let surface = AndroidSurface::new();
        assert!(SurfaceSource::surface(&surface).is_none());
        surface.set_metrics(SurfaceMetrics {
            logical: [640.0, 480.0],
            origin: [0.0, 0.0],
            scale: 2.5,
            safe_insets: [0.0; 4],
        });
        assert_eq!(
            SurfaceSource::surface(&surface).map(|metrics| (metrics.logical, metrics.scale)),
            Some(([640.0, 480.0], 2.5))
        );
        surface.clear();
        assert!(SurfaceSource::surface(&surface).is_none());
    }

    #[test]
    fn the_config_store_is_honest_about_not_persisting() {
        // The fallback is the shared non-persistent contract: an absent read is a
        // normal first run, and a write is an explicit refusal (never a claim that
        // the preference was stored).
        let store = AndroidConfigStore::non_persistent();
        assert_eq!(store.load_config(), ConfigLoad::Absent);
        assert_eq!(store.load_preference(), ConfigLoad::Absent);
        match store.persist_preference("{\"ui\":{}}") {
            Err(CadError::Unsupported(reason)) => {
                assert!(reason.contains("persistence is disabled"), "{reason}")
            }
            other => panic!("persistence must refuse explicitly, got {other:?}"),
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("yacr-android-config-{}-{name}", std::process::id()))
    }

    #[test]
    fn config_absent_unreadable_and_persist_roundtrip() {
        let dir = temp_dir("roundtrip");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = AndroidConfigStore::with_files_dir(&dir);

        // Absent is a normal first run, not a failure.
        assert_eq!(store.load_config(), ConfigLoad::Absent);
        assert_eq!(store.load_preference(), ConfigLoad::Absent);

        // A directory where the config file should be is unreadable, reported with
        // its path (the diagnostic the core surfaces at startup).
        let unreadable = temp_dir("unreadable");
        let _ = std::fs::remove_dir_all(&unreadable);
        std::fs::create_dir_all(unreadable.join(CONFIG_FILE)).unwrap();
        std::fs::create_dir_all(unreadable.join(PREFERENCE_FILE)).unwrap();
        let store_unreadable = AndroidConfigStore::with_files_dir(&unreadable);
        match store_unreadable.load_config() {
            ConfigLoad::Unreadable { path, reason } => {
                assert!(path.ends_with(CONFIG_FILE), "{path}");
                assert!(!reason.is_empty(), "the reason must name the failure");
            }
            other => panic!("expected Unreadable, got {other:?}"),
        }
        assert!(matches!(
            store_unreadable.load_preference(),
            ConfigLoad::Unreadable { .. }
        ));

        // A real path persists and reads back, with the path the desktop store
        // would report.
        store.persist_preference("{\"k\":1}").unwrap();
        match store.load_preference() {
            ConfigLoad::Text { path, text } => {
                assert_eq!(text, "{\"k\":1}");
                assert!(path.ends_with(PREFERENCE_FILE), "{path}");
            }
            other => panic!("expected Text, got {other:?}"),
        }

        // The full config document is read through the same store.
        std::fs::write(dir.join(CONFIG_FILE), "{\"ui\":{\"preset\":\"drafting\"}}").unwrap();
        match store.load_config() {
            ConfigLoad::Text { text, .. } => {
                assert_eq!(text, "{\"ui\":{\"preset\":\"drafting\"}}")
            }
            other => panic!("expected Text, got {other:?}"),
        }

        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&unreadable);
    }

    #[test]
    fn persist_creates_the_directory_and_replaces_atomically() {
        // A missing directory (as on first launch) is created, and a second write
        // replaces the first with no temp file left behind.
        let root = temp_dir("atomic");
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("files");
        let store = AndroidConfigStore::with_files_dir(&dir);
        store.persist_preference("{\"first\":true}").unwrap();
        store.persist_preference("{\"second\":true}").unwrap();
        match store.load_preference() {
            ConfigLoad::Text { text, .. } => assert_eq!(text, "{\"second\":true}"),
            other => panic!("expected the second write, got {other:?}"),
        }
        let leftovers: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".tmp"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "a committed write must leave no temp file: {leftovers:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_handshake_directory_is_the_parent_of_the_announced_fonts_dir() {
        // `fontsDir` is `File(filesDir, "fonts")` in the frozen Kotlin contract, so
        // the app's private files directory is its parent — never guessed.
        let dirs = AssetDirs {
            fonts: PathBuf::from("/data/user/0/io.github.zenglanmu.yacr/files/fonts"),
            images: PathBuf::from("/data/user/0/io.github.zenglanmu.yacr/files/images"),
        };
        assert_eq!(
            files_dir_from(Some(&dirs)),
            Some(PathBuf::from("/data/user/0/io.github.zenglanmu.yacr/files"))
        );
        // No announcement, or an unusable one, is `None` (the store then stays
        // non-persistent) rather than an invented location.
        assert_eq!(files_dir_from(None), None);
        let bare = AssetDirs {
            fonts: PathBuf::from("fonts"),
            images: PathBuf::new(),
        };
        assert_eq!(files_dir_from(Some(&bare)), None);
    }

    #[test]
    fn an_empty_font_directory_is_refused_instead_of_looking_valid() {
        let error = set_asset_dirs(PathBuf::new(), PathBuf::from("/tmp/images"))
            .expect_err("an empty font directory must not be stored");
        assert!(matches!(error, CadError::InvalidInput(_)));
    }

    fn opened(uri: &str, name: &str, bytes: &[u8]) -> SafState {
        SafState::Opened {
            uri: uri.to_string(),
            name: name.to_string(),
            bytes: bytes.to_vec(),
        }
    }

    fn save_target(uri: &str, name: &str) -> SafState {
        SafState::SaveTarget {
            uri: uri.to_string(),
            name: name.to_string(),
        }
    }

    #[test]
    fn an_armed_open_only_accepts_an_opened_document() {
        let event = saf_event(
            FilePurpose::Open,
            opened("content://d/1", "plan.dwg", b"bytes"),
        )
        .expect("a completed open must produce an event");
        match event {
            FileEvent::Opened { target, bytes } => {
                assert_eq!(target.opaque, "content://d/1");
                assert_eq!(target.display_name, "plan.dwg");
                assert_eq!(&*bytes, b"bytes");
            }
            other => panic!("expected Opened, got {other:?}"),
        }
        // A save target delivered to an open request is an explicit failure, never
        // an open with an empty body and never a save.
        match saf_event(FilePurpose::Open, save_target("content://d/2", "plan.dxf"))
            .expect("a kind mismatch must be an explicit failure")
        {
            FileEvent::Failed { purpose, reason } => {
                assert_eq!(purpose, FilePurpose::Open);
                assert!(reason.contains("save target"), "{reason}");
            }
            other => panic!("expected an explicit Failed, got {other:?}"),
        }
    }

    #[test]
    fn an_armed_save_only_accepts_a_save_target() {
        match saf_event(
            FilePurpose::Save(SavePurpose::SaveExport),
            save_target("content://d/3", "plan.dxf"),
        )
        .expect("a completed save chooser must produce an event")
        {
            FileEvent::SaveTarget { purpose, target } => {
                assert_eq!(purpose, SavePurpose::SaveExport);
                assert_eq!(target.opaque, "content://d/3");
            }
            other => panic!("expected SaveTarget, got {other:?}"),
        }
        match saf_event(
            FilePurpose::Save(SavePurpose::SaveExport),
            opened("content://d/4", "plan.dwg", b"bytes"),
        )
        .expect("a kind mismatch must be an explicit failure")
        {
            FileEvent::Failed { purpose, reason } => {
                assert_eq!(purpose, FilePurpose::Save(SavePurpose::SaveExport));
                assert!(reason.contains("open target"), "{reason}");
            }
            other => panic!("expected an explicit Failed, got {other:?}"),
        }
    }

    #[test]
    fn pending_queues_nothing_and_cancelled_stays_distinct() {
        for purpose in [
            FilePurpose::Open,
            FilePurpose::Save(SavePurpose::SaveExport),
        ] {
            assert!(
                saf_event(purpose, SafState::Pending).is_none(),
                "a pending picker must not queue an event"
            );
            match saf_event(purpose, SafState::Cancelled)
                .expect("a cancel must be delivered, not dropped")
            {
                FileEvent::Cancelled { purpose: cancelled } => assert_eq!(cancelled, purpose),
                other => panic!("expected Cancelled, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_failure_is_delivered_for_the_armed_purpose_only() {
        match saf_event(FilePurpose::Open, SafState::Failed("provider died".into()))
            .expect("a failure must be delivered")
        {
            FileEvent::Failed { purpose, reason } => {
                assert_eq!(purpose, FilePurpose::Open);
                assert_eq!(reason, "provider died");
            }
            other => panic!("expected Failed, got {other:?}"),
        }
        match saf_event(
            FilePurpose::Save(SavePurpose::Plot),
            SafState::Failed("no writer".into()),
        )
        .expect("a save failure must carry the save purpose")
        {
            FileEvent::Failed { purpose, .. } => {
                assert_eq!(purpose, FilePurpose::Save(SavePurpose::Plot))
            }
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn a_cold_start_accepts_only_an_opened_document() {
        match cold_event(opened("content://d/5", "cold.dwg", b"cold"))
            .expect("a cold-start open is a real delivery")
        {
            FileEvent::Opened { target, .. } => assert_eq!(target.opaque, "content://d/5"),
            other => panic!("expected Opened, got {other:?}"),
        }
        // A save target with nothing armed has no save request to belong to.
        match cold_event(save_target("content://d/6", "plan.dxf"))
            .expect("an unarmed save target is an explicit failure")
        {
            FileEvent::Failed { purpose, reason } => {
                assert_eq!(purpose, FilePurpose::Open);
                assert!(reason.contains("save target"), "{reason}");
            }
            other => panic!("expected Failed, got {other:?}"),
        }
        // Cold-start failures are open failures; a cancel is ignored.
        assert!(matches!(
            cold_event(SafState::Failed("gone".into())),
            Some(FileEvent::Failed {
                purpose: FilePurpose::Open,
                ..
            })
        ));
        assert!(cold_event(SafState::Cancelled).is_none());
        assert!(cold_event(SafState::Pending).is_none());
    }

    #[test]
    fn set_source_records_a_saf_uri_without_gating_a_write() {
        // ADR-0041 D4: overwriting the opened document is an explicit user
        // choice; the carrier keeps the handle for bookkeeping only. The test
        // platform has no SAF writer, so the write itself stays an explicit
        // refusal (device runs are NOT VERIFIED).
        let files = AndroidFiles::new();
        let source = FileTarget {
            display_name: "plan.dwg".to_string(),
            opaque: "content://com.android/document/1".to_string(),
        };
        files.set_source(Some(&source));
        assert!(matches!(
            files.write_atomic(&source, b"bytes"),
            Err(CadError::Unsupported(_))
        ));
        files.set_source(None);
    }
}
mod android_files;
mod load_file;
pub use android_files::{
    asset_dirs, boxed_config_store, set_asset_dirs, AndroidConfigStore, AndroidFiles,
    AndroidSurface, AssetDirs, CONFIG_FILE, PREFERENCE_FILE,
};
pub(crate) use android_files::{
    files_dir_from, handshake_files_dir, Location, ASSET_DIRS, HANDSHAKE_NOTICE,
};
pub(crate) use load_file::{atomic_replace, load_file, write_then_rename, TEMP_SEQUENCE};
pub use load_file::{option_dirs, recovery_dir};
