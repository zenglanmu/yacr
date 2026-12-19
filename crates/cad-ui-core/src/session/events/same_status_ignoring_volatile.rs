#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether `previous` and `next` are identical apart from the per-frame volatile
/// fields (`frame_count`, `cursor_world`, `view` and the dynamic-input delta).
///
/// This is the Rust mirror of the frontend's `sameStatusIgnoringVolatile`: the
/// shell/proxy uses it to decide whether a full `status-changed` is still needed
/// after the first flush. A normalized clone is compared (no JSON round-trip), so
/// field additions participate automatically.
///
/// `view` is volatile **by design**: an orbit changes the camera basis every
/// frame, and that must reach the chrome through the `cursor-changed` frame
/// instead of a semantic status change.
pub fn same_status_ignoring_volatile(previous: &CadStatus, next: &CadStatus) -> bool {
    let mut previous = previous.clone();
    let mut next = next.clone();
    previous.frame_count = 0;
    next.frame_count = 0;
    previous.cursor_world = None;
    next.cursor_world = None;
    previous.view = None;
    next.view = None;
    // The dynamic-input **delta** follows the cursor, so it moves on every frame
    // while a point entry is live; the field set and the base point are semantic
    // and stay compared (a new step must reach the chrome).
    for status in [&mut previous, &mut next] {
        if let Some(block) = status.dynamic_input.as_mut() {
            block.delta = None;
        }
    }
    // Scene-painting progress moves on every progressive page. Coalesce it to
    // ten steps of the current plan so a settle emits a bounded number of
    // `status-changed` events; the emitted payload still carries the exact
    // `done` value, and phase/complete transitions always compare unequal.
    quantize_scene_load(&mut previous);
    quantize_scene_load(&mut next);
    quantize_make2d_progress(&mut previous);
    quantize_make2d_progress(&mut next);
    previous == next
}

fn quantize_make2d_progress(status: &mut CadStatus) {
    let Some(progress) = status.make2d_progress.as_mut() else {
        return;
    };
    if progress.total > 1 {
        // One status event per percent: a multi-minute job still moves the bar
        // visibly without emitting a full snapshot on every tick.
        let step = (progress.total / 100).max(1);
        progress.done = (progress.done / step) * step;
    }
}

fn quantize_scene_load(status: &mut CadStatus) {
    let Some(load) = status.scene_load.as_mut() else {
        return;
    };
    let Some(total) = load.total else {
        return;
    };
    if total > 1 {
        let step = (total / 10).max(1);
        load.done = (load.done / step) * step;
    }
}
/// Whether any per-frame volatile field changed (`cursor_world`, `frame_count`
/// or the view orientation).
pub fn cursor_changed(previous: &CadStatus, next: &CadStatus) -> bool {
    previous.cursor_world != next.cursor_world
        || previous.frame_count != next.frame_count
        || previous.view != next.view
}
/// Derive the semantic/lifecycle events from two status snapshots.
///
/// `prev: None` is the first snapshot of a host: no semantic event is invented
/// (the `status-changed` carries the full state). Revisions are **not** assigned
/// here; [`EventBus`] does that.
///
/// Every comparison is over public status fields only, so this never touches
/// session internals. A tool becoming idle is **not** an event: `tool-step` is
/// emitted only while an active tool's key or captured-point count changes.
pub fn derive_batch(prev: Option<&CadStatus>, next: &CadStatus) -> Vec<CadEventKind> {
    let Some(prev) = prev else {
        return Vec::new();
    };
    let mut events = command_events(prev, next);

    if prev.selection.count != next.selection.count || prev.selection.empty != next.selection.empty
    {
        events.push(CadEventKind::SelectionChanged {
            count: next.selection.count,
            empty: next.selection.empty,
        });
    }

    let prev_tool = prev
        .tool
        .as_ref()
        .map(|tool| (tool.key.as_str(), tool.points));
    let next_tool = next
        .tool
        .as_ref()
        .map(|tool| (tool.key.as_str(), tool.points));
    if let Some((key, points)) = next_tool {
        if prev_tool != next_tool {
            events.push(CadEventKind::ToolStep {
                tool: key.to_string(),
                step: points as u32,
            });
        }
    }

    match (
        prev.document_label.as_deref(),
        next.document_label.as_deref(),
    ) {
        (None, Some(label)) => events.push(CadEventKind::DocumentOpened {
            label: label.to_string(),
        }),
        (Some(old), Some(label)) if old != label => events.push(CadEventKind::DocumentOpened {
            label: label.to_string(),
        }),
        (Some(_), None) => events.push(CadEventKind::DocumentClosed),
        _ => {}
    }

    if let Some(error) = &next.error {
        if prev.error.as_deref() != Some(error.as_str()) {
            events.push(CadEventKind::ErrorRaised {
                error: error.clone(),
            });
        }
    }

    if prev.popup != next.popup {
        events.push(CadEventKind::PopupChanged {
            popup: next.popup.clone(),
        });
    }

    events
}
/// Derive the single `document-ready` event of an open pipeline (ADR-0030 D9).
///
/// Returns `Some` **only** on the `!prev.document_ready → next.document_ready`
/// transition, from `next.open_summary` when present (falling back to
/// `next.document_label`/`next.entity_count` and `vendor.status = "none"`), so
/// the event fires at most once per installed document.
///
/// It is deliberately **not** part of [`derive_batch`]: the batch diff is
/// unordered from the pipeline's point of view, while `document-ready` must come
/// after the same flush's `vendor-settled` (or alongside `document-opened` for a
/// document with no vendor records). The native and wasm carriers therefore call
/// this themselves after their vendor step — one shared derivation, never a
/// per-carrier copy.
pub fn derive_open_ready(prev: &CadStatus, next: &CadStatus) -> Option<CadEventKind> {
    if prev.document_ready || !next.document_ready {
        return None;
    }
    document_ready_event(next)
}
/// Build the `document-ready` event for an already-ready status.
///
/// Carriers use this in addition to [`derive_open_ready`] when a synchronous
/// open publishes and settles inside one flush (no intermediate
/// `documentReady: false` snapshot was observed): the `document-opened` batch is
/// the proof that a new document was installed, and this event must still follow
/// it exactly once.
pub fn document_ready_event(next: &CadStatus) -> Option<CadEventKind> {
    if !next.document_ready {
        return None;
    }
    let (label, entities, vendor) = match &next.open_summary {
        Some(summary) => (
            summary.label.clone(),
            summary.entities,
            DocumentReadyVendor {
                status: summary.vendor.status.clone(),
                applied: summary.vendor.applied,
                diagnostics: summary.vendor.diagnostics.clone(),
            },
        ),
        // No retained summary (the host did not project one): report the honest
        // installed label/count and state that no vendor pass ran.
        None => (
            next.document_label.clone().unwrap_or_default(),
            next.entity_count.unwrap_or(0),
            DocumentReadyVendor {
                status: CadVendorOpenStatus::NONE.to_string(),
                applied: 0,
                diagnostics: Vec::new(),
            },
        ),
    };
    Some(CadEventKind::DocumentReady {
        label,
        entities,
        vendor,
    })
}
/// The `command-*` events of one flush.
///
/// The bounded log makes "appended" ambiguous; see the module docs for the
/// longest-suffix-of-`prev`/prefix-of-`next` rule and its documented limitation.
pub(crate) fn command_events(prev: &CadStatus, next: &CadStatus) -> Vec<CadEventKind> {
    let prev_log = prev.command_log.as_slice();
    let next_log = next.command_log.as_slice();
    let appended = appended_entries(prev_log, next_log);

    let mut events = Vec::new();
    for (offset, entry) in appended.iter().enumerate() {
        match entry.kind {
            CadCommandLogKind::Command => {
                if let Some(command) = non_empty(entry.command.as_deref()) {
                    events.push(CadEventKind::CommandAdmitted {
                        command: command.to_string(),
                    });
                }
            }
            CadCommandLogKind::Error => {
                // A refusal is attributable only to the selector it **directly
                // follows inside this batch**. An error whose predecessor is not
                // in the batch (it predates the flush) or is not a named
                // admission is never labelled; `status.error` and the log still
                // carry it.
                let selector = offset
                    .checked_sub(1)
                    .and_then(|index| appended.get(index))
                    .filter(|predecessor| predecessor.kind == CadCommandLogKind::Command)
                    .and_then(|predecessor| non_empty(predecessor.command.as_deref()));
                let code = non_empty(entry.code.as_deref());
                if let (Some(command), Some(code)) = (selector, code) {
                    events.push(CadEventKind::CommandRejected {
                        command: command.to_string(),
                        code: code.to_string(),
                    });
                }
            }
            // A measurement result is a typed answer, not a lifecycle event.
            CadCommandLogKind::Result => {}
        }
    }
    events
}
/// The value only when it is a real, non-empty token.
pub(crate) fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}
/// The entries appended to a bounded log.
///
/// Finds the longest suffix of `prev` that is also a prefix of `next`; everything
/// after that overlap in `next` is appended. `next` wins when there is no overlap
/// (see the module docs for the limitation).
pub(crate) fn appended_entries<'a>(
    prev: &[CadCommandLogEntry],
    next: &'a [CadCommandLogEntry],
) -> &'a [CadCommandLogEntry] {
    let max = prev.len().min(next.len());
    for len in (0..=max).rev() {
        if prev[prev.len() - len..] == next[..len] {
            return &next[len..];
        }
    }
    next
}
