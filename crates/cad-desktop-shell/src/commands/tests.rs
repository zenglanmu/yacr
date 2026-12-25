//! Contract tests for the desktop command transport.
//!
//! These call the `*_impl` bodies (re-exported by [`super`]) so the admission
//! gates, seam refusals and wire shapes are the ones the IPC path runs.

use super::*;
use cad_ui_core::session::{CadRecentFiles, CadRecoveryFiles, CadYmodelResources, RecoveryEntry};
use std::sync::{Arc, Mutex};

use crate::state::{lock, Shared};

fn shared() -> Arc<Mutex<Shared>> {
    Arc::new(Mutex::new(Shared::new(
        cad_ui_core::launch::LaunchOptions::default(),
    )))
}

/// A seam that answers one empty supported list and records the keys it is
/// asked to open.
#[derive(Default)]
struct RecordingRecovery {
    opened: Mutex<Vec<String>>,
}

impl crate::state::ShellRecoveryHost for RecordingRecovery {
    fn list(&self) -> Result<CadRecoveryFiles, String> {
        Ok(CadRecoveryFiles::supported(Vec::new()))
    }

    fn open_recovery(&self, key: &str) -> Result<(), String> {
        self.opened.lock().unwrap().push(key.to_string());
        Ok(())
    }
}

/// A recent seam that records pin requests and answers a real list.
#[derive(Default)]
struct RecordingRecent {
    opened: Mutex<Vec<(String, String)>>,
    opened_paths: Mutex<Vec<String>>,
    open_path_error: Mutex<Option<String>>,
    pins: Mutex<Vec<(String, String, bool)>>,
}

impl RecordingRecent {
    fn answer() -> CadRecentFiles {
        CadRecentFiles::supported(Vec::new())
    }
}

impl crate::state::ShellRecentHost for RecordingRecent {
    fn list(&self) -> Result<CadRecentFiles, String> {
        Ok(Self::answer())
    }

    fn open_recent(&self, opaque: &str, display_name: &str) -> Result<(), String> {
        self.opened
            .lock()
            .unwrap()
            .push((opaque.to_string(), display_name.to_string()));
        Ok(())
    }

    fn open_path(&self, path: &str) -> Result<(), String> {
        if let Some(error) = self.open_path_error.lock().unwrap().as_ref() {
            return Err(error.clone());
        }
        self.opened_paths.lock().unwrap().push(path.to_string());
        Ok(())
    }

    fn set_pinned(
        &self,
        opaque: &str,
        display_name: &str,
        pinned: bool,
    ) -> Result<CadRecentFiles, String> {
        self.pins
            .lock()
            .unwrap()
            .push((opaque.to_string(), display_name.to_string(), pinned));
        Ok(Self::answer())
    }
}

#[test]
fn the_recent_commands_refuse_by_name_without_a_seam() {
    let shared = shared();
    assert_eq!(
        cad_recent_files_impl(&shared).expect_err("no seam must refuse"),
        "unsupported-runtime: cad_recent_files"
    );
    assert_eq!(
        cad_open_recent_impl(&shared, "/tmp/plan.dwg", "plan.dwg")
            .expect_err("no seam must refuse"),
        "unsupported-runtime: cad_open_recent"
    );
    assert_eq!(
        cad_open_path_impl(&shared, "/tmp/plan.dwg").expect_err("no seam must refuse"),
        "unsupported-runtime: cad_open_path"
    );
    assert_eq!(
        cad_set_recent_pinned_impl(&shared, "/tmp/plan.dwg", "plan.dwg", true)
            .expect_err("no seam must refuse"),
        "unsupported-runtime: cad_set_recent_pinned"
    );
    assert_eq!(cad_ui_core::session::OPEN_PATH_COMMAND, "cad_open_path");
    assert_eq!(
        cad_ui_core::session::SET_RECENT_PINNED_COMMAND,
        "cad_set_recent_pinned"
    );
}

#[test]
fn a_configured_recent_seam_lists_opens_and_pins_the_validated_handle() {
    let shared = shared();
    let seam = Arc::new(RecordingRecent::default());
    crate::state::configure_recent_host(&shared, seam.clone());

    let list = cad_recent_files_impl(&shared).expect("the seam answers");
    assert_eq!(list, CadRecentFiles::supported(Vec::new()));
    cad_open_recent_impl(&shared, "/tmp/plan.dwg", "plan.dwg").expect("the seam opens");
    assert_eq!(
        seam.opened.lock().unwrap().clone(),
        vec![("/tmp/plan.dwg".to_string(), "plan.dwg".to_string())]
    );

    // A blank handle is refused before the seam is called.
    let error =
        cad_set_recent_pinned_impl(&shared, "  ", "plan.dwg", true).expect_err("empty handle");
    assert!(error.starts_with("recent.invalid_payload:"), "{error}");
    assert!(seam.pins.lock().unwrap().is_empty());

    let updated = cad_set_recent_pinned_impl(&shared, "/tmp/plan.dwg", "plan.dwg", true)
        .expect("the seam answers the updated list");
    assert_eq!(updated, CadRecentFiles::supported(Vec::new()));
    assert_eq!(
        seam.pins.lock().unwrap().clone(),
        vec![("/tmp/plan.dwg".to_string(), "plan.dwg".to_string(), true)],
        "the seam receives the handle, display name and marker only"
    );

    // The row wire spelling (camelCase, optional pinned) is pinned in
    // `cad-ui-core`'s `session::recent` tests; this seam only forwards the
    // session's real answer.
}

#[test]
fn a_configured_recent_seam_opens_an_explicit_path_and_refuses_blank_or_busy_requests() {
    let shared = shared();
    let seam = Arc::new(RecordingRecent::default());
    crate::state::configure_recent_host(&shared, seam.clone());

    let ack = cad_open_path_impl(&shared, "/work/drawings/plan.dwg").expect("admitted");
    assert!(ack.accepted, "admission only; the open is in flight");
    assert_eq!(
        seam.opened_paths.lock().unwrap().clone(),
        vec!["/work/drawings/plan.dwg".to_string()],
        "the seam receives the explicit path unchanged, spaces included"
    );
    assert!(
        seam.opened.lock().unwrap().is_empty(),
        "an explicit path is not a recent-row handle"
    );

    for blank in ["", "   ", "\t\n"] {
        let error = cad_open_path_impl(&shared, blank).expect_err("blank path");
        assert!(error.starts_with("openpath.invalid_payload:"), "{error}");
    }
    assert_eq!(
        seam.opened_paths.lock().unwrap().len(),
        1,
        "a blank path never reaches the seam"
    );

    // The busy refusal is the seam's stable sentence, passed through unchanged.
    *seam.open_path_error.lock().unwrap() = Some(
        "open.busy: another save or open owns the file slot; retry once it finishes".to_string(),
    );
    let busy =
        cad_open_path_impl(&shared, "/work/drawings/site.dwg").expect_err("busy must surface");
    assert_eq!(
        busy,
        "open.busy: another save or open owns the file slot; retry once it finishes"
    );

    // A platform/import refusal keeps the host's own words, never an ack.
    *seam.open_path_error.lock().unwrap() = Some("import.unsupported: plan.step".to_string());
    let platform = cad_open_path_impl(&shared, "/work/drawings/plan.step")
        .expect_err("a platform refusal must surface");
    assert_eq!(platform, "import.unsupported: plan.step");
}

#[test]
fn the_recovery_commands_refuse_by_name_without_a_seam() {
    // A host with no seam has no recovery capability. Both commands keep the
    // stable marker instead of an empty list / a silent acceptance.
    let shared = shared();
    assert_eq!(
        cad_recovery_files_impl(&shared).expect_err("no seam must refuse"),
        "unsupported-runtime: cad_recovery_files"
    );
    for key in ["0123456789abcdef", ""] {
        assert_eq!(
            cad_open_recovery_impl(&shared, key).expect_err("no seam must refuse"),
            "unsupported-runtime: cad_open_recovery",
            "{key:?}"
        );
    }
    // The names come from the shared wire module, so the refusal and the
    // registered command can never drift apart.
    assert_eq!(
        cad_ui_core::session::RECOVERY_FILES_COMMAND,
        "cad_recovery_files"
    );
    assert_eq!(
        cad_ui_core::session::OPEN_RECOVERY_COMMAND,
        "cad_open_recovery"
    );
}

#[test]
fn a_configured_recovery_seam_serves_the_list_and_the_key_only() {
    let shared = shared();
    let seam = Arc::new(RecordingRecovery::default());
    crate::state::configure_recovery_host(&shared, seam.clone());

    let answer = cad_recovery_files_impl(&shared).expect("the seam answers");
    assert_eq!(
        answer,
        CadRecoveryFiles::supported(Vec::new()),
        "empty is the seam's real answer"
    );

    // An empty key is refused before the seam is called.
    let error = cad_open_recovery_impl(&shared, "   ").expect_err("empty key");
    assert!(error.starts_with("recovery.invalid_payload:"), "{error}");
    assert!(seam.opened.lock().unwrap().is_empty());

    let ack = cad_open_recovery_impl(&shared, "0123456789abcdef").expect("admitted");
    assert!(ack.accepted, "admission only; the open is in flight");
    assert_eq!(
        seam.opened.lock().unwrap().clone(),
        vec!["0123456789abcdef".to_string()],
        "the seam receives the key, not a path"
    );

    // Pin the row shape the seam returns so the UI parser's contract is
    // explicit here too.
    let row = RecoveryEntry {
        key: "0123456789abcdef".to_string(),
        display_name: None,
        revision: 3,
        saved_at_ms: 0,
    };
    assert_eq!(
        serde_json::to_value(&row).expect("json"),
        serde_json::json!({
            "key": "0123456789abcdef",
            "displayName": null,
            "revision": 3,
            "savedAtMs": 0,
        })
    );
}

/// A seam that answers one fixed preview and counts the reads.
#[derive(Default)]
struct RecordingYmodel {
    previews: Mutex<usize>,
}

impl crate::state::ShellYmodelHost for RecordingYmodel {
    fn preview(&self) -> Result<CadYmodelResources, String> {
        *self.previews.lock().unwrap() += 1;
        Ok(CadYmodelResources {
            policy: true,
            entries: vec![cad_ui_core::session::CadYmodelResource {
                kind: "font".to_string(),
                name: "arial.ttf".to_string(),
                source: Some("/fonts/arial.ttf".to_string()),
                bytes: 12,
                found: true,
            }],
        })
    }
}

#[test]
fn the_ymodel_commands_refuse_by_marker_without_a_seam() {
    // A carrier with no `.ymodel` archive installs no seam: neither command
    // may pretend a preview exists or queue a choice no file can carry.
    let shared = shared();
    assert_eq!(
        cad_ymodel_resource_preview_impl(&shared).expect_err("no seam must refuse"),
        cad_ui_core::session::UNSUPPORTED_YMODEL
    );
    assert_eq!(
        cad_set_embed_resources_impl(&shared, true).expect_err("no seam must refuse"),
        cad_ui_core::session::UNSUPPORTED_EMBED_RESOURCES
    );
    assert!(
        lock(&shared).cad_embed_resources.is_none(),
        "a refused choice is never queued"
    );
    assert_eq!(
        cad_ui_core::session::YMODEL_PREVIEW_COMMAND,
        "cad_ymodel_resource_preview"
    );
    assert_eq!(
        cad_ui_core::session::EMBED_RESOURCES_COMMAND,
        "cad_set_embed_resources"
    );
}

#[test]
fn a_configured_ymodel_seam_serves_the_preview_and_queues_the_choice() {
    let shared = shared();
    let seam = Arc::new(RecordingYmodel::default());
    crate::state::configure_ymodel_host(&shared, seam.clone());

    let preview = cad_ymodel_resource_preview_impl(&shared).expect("the seam answers");
    assert!(preview.policy);
    assert_eq!(preview.entries.len(), 1);
    assert_eq!(preview.entries[0].kind, "font");
    assert_eq!(preview.entries[0].bytes, 12);
    assert!(preview.entries[0].found);
    assert_eq!(*seam.previews.lock().unwrap(), 1);

    // The setter is admission only: the choice is queued for the owner tick,
    // and the newest choice wins (a scalar, not a queue).
    let ack = cad_set_embed_resources_impl(&shared, true).expect("admitted");
    assert!(ack.accepted);
    assert_eq!(lock(&shared).cad_embed_resources, Some(true));
    cad_set_embed_resources_impl(&shared, false).expect("admitted");
    assert_eq!(lock(&shared).cad_embed_resources, Some(false));
}

#[test]
fn the_embed_choice_is_never_queued_in_probe_mode() {
    let mut state = Shared::new(cad_ui_core::launch::LaunchOptions {
        probe_only: true,
        ..cad_ui_core::launch::LaunchOptions::default()
    });
    state.ymodel_host = Some(Arc::new(RecordingYmodel::default()));
    assert!(!state.shell.cad_mode);
    let shared = Arc::new(Mutex::new(state));
    assert_eq!(
        cad_set_embed_resources_impl(&shared, true).expect_err("probe mode refuses"),
        "CAD is disabled in probe mode"
    );
    assert!(lock(&shared).cad_embed_resources.is_none());
}

#[test]
fn the_directory_picker_refuses_by_marker_without_a_picker() {
    // Windows/macOS/Android install no picker in this pass, and `dom-canvas`
    // never registers one: the command must say so by name, never answer
    // `null` (which the Options footer would read as "the user cancelled").
    let shared = shared();
    assert_eq!(
        cad_pick_directory_impl(&shared).expect_err("no picker must refuse"),
        "unsupported-runtime: pick_directory"
    );
    assert_eq!(
        cad_ui_core::session::PICK_DIRECTORY_COMMAND,
        "cad_pick_directory"
    );
}

#[test]
fn a_configured_picker_admits_one_pick_and_the_tick_delivers_it() {
    let shared = shared();
    let picker = crate::directory::DirectoryPicker::new(Arc::new(|| {
        crate::directory::DirectoryOutcome::Cancelled
    }));
    crate::state::configure_directory_picker(&shared, picker);

    let answer = cad_pick_directory_impl(&shared).expect("admitted");
    // The pending slot is drained by the owner tick's helper, exactly like the
    // app-linux tick calls it; only then does the waiting call resolve.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut delivered = false;
    while std::time::Instant::now() < deadline {
        crate::state::drain_directory_pick(&shared);
        if let Ok(value) = answer.try_recv() {
            assert_eq!(value, Ok(None), "a cancelled dialog is a real null");
            delivered = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(delivered, "the tick must deliver the terminal");
}

/// The generic seam: one closure injected per carrier, one forwarding call
/// per request, and the same `cad_bim_query` reply the row always answered.
#[test]
fn a_host_read_fn_forwards_one_call_and_the_query_row_keeps_its_shape() {
    use cad_ui_core::host_read::{HostReadAnswer, HostReadRequest, BIM_QUERY_KIND};

    // No seam: the row keeps the shared marker, never an empty page.
    let shared = shared();
    assert_eq!(
        cad_bim_query_impl(&shared, cad_ui_core::bim::BimFilterWire::default(), 0, 10)
            .expect_err("no host-read seam"),
        "unsupported-runtime: bimQuery"
    );

    let calls = Arc::new(Mutex::new(0usize));
    let seen = calls.clone();
    let host = crate::state::HostReadFn::new(move |request: &HostReadRequest| {
        *seen.lock().unwrap() += 1;
        assert_eq!(request.kind(), BIM_QUERY_KIND);
        // The frozen `cad_bim_query` reply, unchanged by the envelope.
        let response = serde_json::from_value(serde_json::json!({
            "databaseId": 0,
            "revision": 0,
            "total": 7,
            "offset": 0,
            "limit": 10,
            "rows": [],
            "stale": false,
            "summary": {
                "total": 7,
                "byCategory": [],
                "byLevel": [],
                "byType": [],
                "byMaterial": []
            }
        }))
        .expect("the frozen response shape");
        Ok(HostReadAnswer::BimQuery(response))
    });
    crate::state::configure_host_read_host(&shared, host);

    let answer = cad_bim_query_impl(&shared, cad_ui_core::bim::BimFilterWire::default(), 0, 10)
        .expect("the installed seam answers");
    assert_eq!(answer.total, 7, "the inner response is unwrapped verbatim");
    assert_eq!(*calls.lock().unwrap(), 1, "one request, one seam call");
}

fn wait_for_file_pick(
    shared: &Arc<Mutex<Shared>>,
    answer: crate::file_pick::FilePickReceiver,
) -> crate::file_pick::FilePickAnswer {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        crate::state::drain_file_pick(shared);
        if let Ok(value) = answer.try_recv() {
            return value;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("the tick must deliver the file-pick terminal");
}

#[test]
fn the_file_picker_refuses_by_marker_without_a_picker() {
    // Windows/macOS/Android/iOS install no file picker in this pass, and
    // `dom-canvas` never registers one: the command must say so by name, never
    // answer `null` (which the XREF Attach dialog would read as "the user
    // cancelled"). The capability refusal wins even for an invalid filter.
    let shared = shared();
    assert_eq!(
        cad_pick_file_impl(
            &shared,
            Some("Attach Reference".to_string()),
            Some(vec!["dwg".to_string()])
        )
        .expect_err("no picker must refuse"),
        "unsupported-runtime: pick_file"
    );
    assert_eq!(
        cad_pick_file_impl(&shared, None, Some(vec!["bad-ext".to_string()]))
            .expect_err("no picker must refuse first"),
        "unsupported-runtime: pick_file"
    );
    assert_eq!(cad_ui_core::session::PICK_FILE_COMMAND, "cad_pick_file");
}

#[test]
fn an_invalid_file_filter_is_refused_before_admission() {
    let shared = shared();
    let picker = crate::file_pick::FilePicker::new(Arc::new(|_| {
        crate::file_pick::FilePickOutcome::Cancelled
    }));
    crate::state::configure_file_picker(&shared, picker);

    let error = cad_pick_file_impl(
        &shared,
        None,
        Some(vec!["dwg".to_string(), "dw-g".to_string()]),
    )
    .expect_err("the extension is invalid");
    assert!(
        error.starts_with("pick_file.invalid_filter: "),
        "the filter refusal carries its own prefix: {error}"
    );

    // The invalid request never took the admission, so the next valid one is
    // admitted and delivered by the tick.
    let answer = cad_pick_file_impl(
        &shared,
        Some("  Attach\nReference  ".to_string()),
        Some(vec![" DWG ".to_string(), "dxf".to_string()]),
    )
    .expect("admitted");
    assert_eq!(
        wait_for_file_pick(&shared, answer),
        Ok(None),
        "a cancelled dialog is a real null"
    );
}

#[test]
fn a_configured_file_picker_reports_failure_and_cancel_distinctly() {
    let shared = shared();
    let picker = crate::file_pick::FilePicker::new(Arc::new(|_| {
        crate::file_pick::FilePickOutcome::Failed("portal unavailable".to_string())
    }));
    crate::state::configure_file_picker(&shared, picker);
    let answer = cad_pick_file_impl(&shared, None, None).expect("admitted");
    let error = wait_for_file_pick(&shared, answer).expect_err("a failure is not a cancel");
    assert_eq!(error, "pick_file.failed: portal unavailable");
    assert_ne!(error, "unsupported-runtime: pick_file");
}
