//! The `cad_pick_file` shell capability's shared vocabulary.
//!
//! XREF Attach (and later other file-carrying dialogs) asks the host for one
//! **local absolute file**. It is not a CAD wire command: it carries no document
//! request and the reply is a path the carrier either can or cannot produce.
//! Three facts are shared by every carrier and transport, so they live here
//! instead of being re-spelled in each host:
//!
//! * the command name ([`PICK_FILE_COMMAND`]);
//! * the stable refusal of a carrier with no local file chooser
//!   ([`UNSUPPORTED_PICK_FILE`]) — the browser/WebView carrier and every native
//!   carrier that has not wired one yet. A refusal is never a silent `null`:
//!   cancellation and "this carrier cannot pick" are different facts;
//! * the explicit failure markers ([`pick_file_failed`], [`pick_file_invalid_filter`])
//!   for a chooser that ran and failed or a request the host rejected. The UI
//!   reports them in place instead of staging a path the user never chose.
//!
//! The in-flight bookkeeping (single-flight admission, the pending slot the owner
//! tick drains) is transport state and lives in `cad-desktop-shell::file_pick`.

/// The IPC name the XREF Attach dialog invokes.
pub const PICK_FILE_COMMAND: &str = "cad_pick_file";

/// The refusal of a carrier that has no local file chooser.
///
/// Prefix + selector, exactly the shape the other carrier refusals use
/// (`unsupported-runtime: pick_directory`, `unsupported-runtime: ymodel`), so a
/// caller keys on the marker rather than on prose.
pub const UNSUPPORTED_PICK_FILE: &str = "unsupported-runtime: pick_file";

/// Refusal while another pick is still in flight.
///
/// One chooser at a time: a second request would either steal the open dialog or
/// queue a pick nobody asked for.
pub const PICK_FILE_BUSY: &str = "pick_file.busy: a file chooser is already open";

/// The chooser stopped without publishing an answer (its worker never reported).
///
/// A dropped channel must never be read as "the user cancelled".
pub const PICK_FILE_LOST: &str = "pick_file.lost: the chooser stopped without an answer";

/// The failure marker of a pick that ran and failed.
///
/// The reason is the host's own technical text (a portal error, a non-local
/// URI); the prefix is stable so the chrome and the logs can tell a failure from
/// a cancellation.
pub fn pick_file_failed(reason: &str) -> String {
    format!("pick_file.failed: {reason}")
}

/// The refusal marker of a file-filter request the host refused before opening
/// any chooser.
///
/// Kept next to the other `pick_file.` markers so the UI, the shell and the host
/// speak one namespace.
pub fn pick_file_invalid_filter(reason: &str) -> String {
    format!("pick_file.invalid_filter: {reason}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_name_is_the_one_the_chrome_invokes() {
        assert_eq!(PICK_FILE_COMMAND, "cad_pick_file");
        // The TS transport pins the same literal (`files/pick-file.ts`).
        assert!(PICK_FILE_COMMAND.starts_with("cad_"));
    }

    #[test]
    fn the_refusal_is_a_stable_carrier_marker() {
        assert_eq!(UNSUPPORTED_PICK_FILE, "unsupported-runtime: pick_file");
        assert!(UNSUPPORTED_PICK_FILE.starts_with("unsupported-runtime:"));
        // Never the generic "no such wire command": the row exists on every
        // carrier and the answer must name the capability.
        assert!(UNSUPPORTED_PICK_FILE.contains("pick_file"));
    }

    #[test]
    fn failures_carry_their_own_prefix_and_are_not_cancellations() {
        let error = pick_file_failed("portal is unavailable");
        assert_eq!(
            error, "pick_file.failed: portal is unavailable",
            "the reason is relayed verbatim under a stable prefix"
        );
        assert_ne!(error, PICK_FILE_BUSY);
        assert_ne!(error, PICK_FILE_LOST);
        assert_ne!(error, UNSUPPORTED_PICK_FILE);
        // The failure markers share the `pick_file.` namespace and none of them
        // is empty prose.
        for marker in [PICK_FILE_BUSY, PICK_FILE_LOST] {
            assert!(marker.starts_with("pick_file."), "{marker}");
        }
        let invalid = pick_file_invalid_filter("extension \"dwg\" is not allowed");
        assert_eq!(
            invalid, "pick_file.invalid_filter: extension \"dwg\" is not allowed",
            "the filter refusal relays its reason verbatim"
        );
        assert!(invalid.starts_with("pick_file."));
    }
}
