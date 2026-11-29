//! The **cad-event wire**: one envelope per host event, a revisioned bus and the
//! pure status-diff that derives the semantic events.
//!
//! The frozen wire shape (frontend contract) is:
//!
//! ```json
//! {"revision": 7, "type": "status-changed", "status": { ...CadStatus..., "hostProfile": { ... } }}
//! {"revision": 8, "type": "command-admitted", "command": "LINE"}
//! {"revision": 9, "type": "command-rejected", "command": "ZOOM", "code": "zoom.argument_required"}
//! {"revision": 10, "type": "selection-changed", "count": 2, "empty": false}
//! {"revision": 11, "type": "tool-step", "tool": "draw.line", "step": 2}
//! {"revision": 12, "type": "document-opened", "label": "plan.dwg"}
//! {"revision": 13, "type": "document-closed"}
//! {"revision": 14, "type": "error-raised", "error": "<verbatim host string>"}
//! {"revision": 15, "type": "popup-changed", "popup": null}
//! {"revision": 16, "type": "events-dropped", "count": 3}
//! {"revision": 17, "type": "cursor-changed", "cursorWorld": [1, 2, 0], "frameCount": 42, "view": null}
//! ```
//!
//! [`CadEvent`] flattens [`CadEventKind`], which is internally tagged by `type`
//! (kebab-case), so the envelope is exactly `revision` + the variant's own keys.
//! The enum is `#[non_exhaustive]`: a consumer must ignore an unknown `type`
//! instead of failing on it, which is what lets a later event be additive.
//!
//! # `status-changed` is semantic; `cursor-changed` is the volatile cadence
//!
//! The first flush (subscribe / first owner tick) emits **one full
//! `status-changed`** carrying the complete status envelope ([`StatusFrame`]: the
//! flattened [`CadStatus`] plus `hostProfile` and the optional `canvasSession`,
//! byte-identical to `cad_status`). Every later flush emits a full status only
//! when something **other than** the volatile fields changed (see
//! [`same_status_ignoring_volatile`]); `cursor_world`, `frame_count` and the
//! orbit `view` basis ride a small [`CadEventKind::CursorChanged`] event instead.
//! That keeps the wire shape of `status-changed` unchanged while a purely visual
//! move no longer re-renders a whole shell.
//!
//! [`derive_batch`] is the *other* half: it derives the semantic/lifecycle events
//! (command, selection, tool, document, error, popup) from two status snapshots.
//! It never touches session internals and never assigns a revision — the
//! [`EventBus`] does that.
//!
//! # Ordering
//!
//! A flush pushes every derived semantic event first and the `status-changed`
//! last (see [`EventBus`] docs). Consumers that only need the snapshot can ignore
//! everything else; consumers that react to a command see it before the snapshot
//! that already contains its result.
//!
//! # Command-log diffing and truncation
//!
//! The status carries the host's **bounded** command log
//! (`cad_host::COMMAND_LOG_CAPACITY` = 200, oldest dropped, cleared on a document
//! replacement). [`derive_batch`] therefore finds the longest suffix of `prev`'s
//! log that is a prefix of `next`'s log and treats the remainder as appended:
//!
//! ```text
//! prev [a, b, c]   next [b, c, d, e]   -> longest common suffix/prefix [b, c] -> appended [d, e]
//! ```
//!
//! Limitation, stated explicitly: when the two logs have **no** overlapping entry
//! (a document replacement cleared the log, or more than the whole retained window
//! was produced between two flushes), every entry of `next` is reported as new.
//! The log is observational, so a duplicated semantic event is noise, never a
//! lost state change; the authoritative state still rides `status-changed`.
//!
//! # What the log proves, and what it does not
//!
//! A `Command` entry means the host **admitted** a selector — not that its
//! operation finished. The derived event is therefore `command-admitted`; there
//! is no `command-completed` event. An `Error` entry carries only a diagnostic
//! `code`, never a command name (`cad_host::CommandLog::push_error`), so
//! attribution is strictly batch-local:
//!
//! * `command-rejected { command, code }` is emitted only when the `Error` entry
//!   and the admitted `Command` entry it **directly follows** are both in the
//!   appended batch (error index > 0, `appended[error_index - 1]`, both fields
//!   non-empty).
//! * An `Error` whose preceding `Command` entry predates the appended batch is
//!   **never** attributed. An `OPEN` admitted in an earlier flush followed later
//!   by an internal failure does **not** become
//!   `command-rejected { command: "OPEN" }`; the error still reaches the
//!   consumer through `status.error` and the log.
//!
//! The event stream is deliberately not a complete error feed. An error that is
//! set and cleared entirely inside one flush window produces no `error-raised`
//! (the diff only compares two snapshots), and at least one refusal path
//! (`CadSession::zoom_step` with no active viewport) currently records neither a
//! log entry nor `status.error`. Absence of an event is therefore not proof that
//! nothing was refused; the `status-changed` snapshot remains authoritative.

#![allow(unused_imports, unused_macros)]
use std::collections::VecDeque;
use std::sync::Arc;

use serde::ser::Error as _;
use serde::{Serialize, Serializer};

use super::command_log::{CadCommandLogEntry, CadCommandLogKind};
use super::open_progress::CadVendorOpenStatus;
use super::profile::HostProfile;
use super::status::{CadPopup, CadStatus, CadViewOrientation};

mod event_ring_capacity;
mod same_status_ignoring_volatile;
#[cfg(test)]
mod tests;
pub use event_ring_capacity::{
    CadEvent, CadEventKind, CanvasJson, DocumentReadyVendor, EventBus, EventSink, StatusFrame,
    EVENT_RING_CAPACITY,
};
pub(crate) use same_status_ignoring_volatile::{appended_entries, command_events, non_empty};
pub use same_status_ignoring_volatile::{
    cursor_changed, derive_batch, derive_open_ready, document_ready_event,
    same_status_ignoring_volatile,
};
