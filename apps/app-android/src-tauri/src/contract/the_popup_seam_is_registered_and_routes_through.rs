#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_popup_seam_is_registered_and_routes_through_the_shared_lifecycle() {
    // Registration: the seam is installed in `setup` with the app handle. The
    // negative needle is assembled so this file's own text cannot satisfy it.
    assert!(
        HOST.contains("state.popup_host = Some(Arc::new(crate::popup::AndroidPopupHost::new("),
        "the host must register the Android popup seam"
    );
    let unset = concat!("state.popup_host", " = None");
    assert!(
        !HOST.contains(unset),
        "the popup seam must stay registered (the v1 gap is closed)"
    );
    assert!(
        HOST.contains("register_seams(app.handle(), &setup_shared, &setup_telemetry);"),
        "the seam must be registered during setup with a real app handle"
    );

    // Routing: both commands call the **shared** lifecycle, not a local copy of
    // the gate, and the ops carried into `open` are the Android payload read.
    assert!(
        POPUP.contains("impl ShellPopupHost for AndroidPopupHost"),
        "the seam must implement the shared trait"
    );
    let open = slice_between(POPUP, "fn open(&self, shared", "fn close(");
    assert!(
        open.contains("cad_desktop_shell::popup::open("),
        "open must route through cad_desktop_shell::popup::open"
    );
    assert!(
        open.contains("&AndroidPopupOps"),
        "open must derive the payload through the Android ops"
    );
    assert!(
        POPUP.contains("cad_desktop_shell::popup::close(&shared)"),
        "close must route through cad_desktop_shell::popup::close"
    );

    // Threading: the hop is bounded and probes the recorded loop thread; the
    // `Shared` guard is never moved with it (only an `Arc` clone).
    assert!(
        POPUP.contains("run_on_main_thread_timeout("),
        "the marshalling must use the bounded shared protocol"
    );
    assert!(
        POPUP.contains("crate::host::on_loop_thread()"),
        "the probe must ask the host which thread owns the session"
    );
    let marshalled = slice_between(POPUP, "fn open(&self, shared", "fn close(");
    assert!(
        !marshalled.contains(".lock("),
        "the popup hop must not carry the shell mutex"
    );

    // The payload is the live session's, read on the owner thread; an off-thread
    // call is an explicit refusal, never a fabricated payload.
    assert!(
        POPUP.contains("crate::host::CAD.with("),
        "the textEdit payload must come from the live CAD session"
    );
    assert!(
        POPUP.contains("return Err(OFF_OWNER_THREAD.to_string())"),
        "an off-loop-thread read must refuse explicitly"
    );
}
#[test]
pub(crate) fn the_release_page_opener_is_wired_through_the_activity_without_a_new_native_symbol() {
    // The shared command's opener is installed during startup, like every other
    // seam; a carrier that skipped it would keep refusing with
    // `unsupported-runtime: cad_open_release_page`.
    assert!(
        HOST.contains("configure_release_opener"),
        "the Android host must install the shared release opener"
    );
    assert!(
        HOST.contains("AndroidReleaseOpener"),
        "the installed opener must be crate::release::AndroidReleaseOpener"
    );

    // The seam implements the shared trait and reaches the Activity method by name.
    assert!(
        RELEASE.contains("impl ShellReleaseOpener for AndroidReleaseOpener"),
        "the Android opener must implement the shared platform trait"
    );
    assert!(
        RELEASE.contains("openExternalUrl"),
        "the opener must call MainActivity.openExternalUrl"
    );
    // The URL is the shared compile-time constant, never a caller-supplied value.
    assert!(
        RELEASE.contains("crate::saf::with_env"),
        "the opener must use the captured JavaVM/Activity bridge"
    );

    // Kotlin: the method exists and hands the URL to the system browser.
    assert!(
        MAIN_ACTIVITY.contains("fun openExternalUrl("),
        "MainActivity must expose openExternalUrl"
    );
    assert!(
        MAIN_ACTIVITY.contains("Intent.ACTION_VIEW"),
        "MainActivity must hand the URL to ACTION_VIEW"
    );

    // The frozen Kotlin -> Rust contract stays four symbols: this method is
    // Rust -> Kotlin only.
    let frozen_native = MAIN_ACTIVITY.matches("private external fun native").count();
    assert_eq!(
        frozen_native, 4,
        "the frozen Kotlin->Rust contract must stay exactly four native symbols"
    );
}
#[test]
pub(crate) fn the_bim_read_seam_is_registered_and_reads_the_open_document() {
    // Registration (ADR-0042 D11): the shared `cad_bim_query` command reaches the
    // host only through this seam; a carrier that never installs it keeps refusing
    // with `unsupported-runtime: bimQuery` even though the native session owns the
    // document. Installed once during `setup`, with the app handle, after the shell
    // lock is released (the configure helper takes the lock itself).
    assert!(
        HOST.contains("cad_desktop_shell::state::configure_host_read_host("),
        "the Android host must install the shared request-carrying read seam"
    );
    assert!(
        HOST.contains("crate::host_read::host_read_host(app.clone())"),
        "the installed seam must be crate::host_read::host_read_host"
    );
    assert!(
        HOST.contains("register_seams(app.handle(), &setup_shared, &setup_telemetry);"),
        "the seam must be registered during setup with a real app handle"
    );

    // Routing: the command is the **live session's** own read (the backend owns
    // the filter semantics, ordering, paging and counters) — never a locally built
    // answer, and never a second summary call. The carrier only injects its hop;
    // the trait impl itself is the shared `HostReadFn`.
    assert!(
        HOST_READ.contains("HostReadFn::new("),
        "the seam must be the shared closure adapter"
    );
    assert!(
        HOST_READ.contains("Some(session) => session.host_read(&request),"),
        "a request must be answered by the session's own host_read"
    );
    assert!(
        !HOST_READ.contains("bim_summary"),
        "the summary must ride the one query answer, not a second command"
    );

    // Threading: the hop is bounded (the loop also renders) and probes the recorded
    // loop thread; the `Shared` guard never crosses it.
    assert!(
        HOST_READ.contains("run_on_main_thread_timeout("),
        "the marshalling must use the bounded shared protocol"
    );
    assert!(
        HOST_READ.contains("crate::host::on_loop_thread()"),
        "the probe must ask the host which thread owns the session"
    );
    assert!(
        !HOST_READ.contains(".lock("),
        "the seam must not take the shell mutex (no guard crosses the hop)"
    );

    // No session (before the first tick, or after a failed creation) is the named
    // refusal — never an empty page that would read as "no data".
    assert!(
        HOST_READ.contains("None => Err(super::no_document_refusal(&request)),"),
        "a missing session must answer the named refusal"
    );
    let refusal_fn = slice_between(
        HOST_READ,
        "pub fn no_document_refusal(request: &HostReadRequest) -> String {",
        "\n}",
    );
    assert!(
        refusal_fn.contains("cad_ui_core::host_read::no_seam_refusal(request)"),
        "the refusal must come from the shared per-kind seam"
    );
    let respelled = concat!("unsupported-runtime: ", "bimQuery");
    assert!(
        !refusal_fn.contains(respelled),
        "the marker must come from the shared constant, not a re-spelled literal"
    );
}
