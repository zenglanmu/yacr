//! Frontend wire protocol shared by the UI hosts.
//!
//! Two commands are exposed to the frontend:
//! - `probe_status` returns a [`ProbeStatus`] snapshot.
//! - `probe_input` accepts a [`ProbeInput`] and returns a [`ProbeInputAck`].
//!
//! The probe is **not** a CAD feature. Inputs only move the probe marker block
//! and are acknowledged; nothing about CAD entities, tools or measurement is
//! claimed here. An input is never silently dropped: a rejected input is still
//! acknowledged with `accepted = false` and a stable `reason`.
//!
//! These types are a frozen wire contract: the field names, serde renames and
//! omission rules are byte-stable so the JavaScript frontend keeps working.
//!
//! ## `cad_open_popup` acknowledgement addendum (2026-10-22, WP3)
//!
//! Popups are in-DOM overlays in the single UI tree, so `cad_open_popup` no
//! longer creates a window. Its acknowledgement keeps the frozen fields
//! `{ accepted, kind, popup_label, existing }` and **adds** one optional field:
//!
//! ```json
//! { "accepted": true, "kind": "about", "popup_label": "popup-1",
//!   "existing": false,
//!   "payload": { "kind": "about", "version": "0.1.2", "build": "release" } }
//! ```
//!
//! * `payload` is present only on a **fresh open** of a kind that carries one
//!   (`about`, `textEdit`); it is omitted (`skip_serializing_if`) for `options`
//!   and for `existing: true`, so a consumer that ignores it sees the old shape
//!   byte-for-byte.
//! * its own `kind` tag repeats the requested kind; the UI rejects a payload
//!   whose tag does not match instead of rendering guessed content.
//! * `textEdit`'s payload is host-derived from the current single selection
//!   (`{kind:"textEdit",text,multiline}`); the caller still supplies no content.
//!
//! `cad_status.popup` remains the open/closed source of truth
//! (`{kind,label,modal}` or `null`); the acknowledgement only carries the
//! content the newly rendered overlay needs.

#![allow(unused_imports, unused_macros)]
use serde::{Deserialize, Serialize};

mod new;
#[cfg(test)]
mod tests;
mod unit_period;
pub(crate) use new::{clamp01, first_non_finite, wrap01};
pub use unit_period::{
    InputKind, InputTracker, ProbeDevice, ProbeInput, ProbeInputAck, ProbeStatus, BUTTON_MIDDLE,
    BUTTON_PRIMARY, BUTTON_SECONDARY, PINCH_UNKNOWN_PHASE,
};
pub(crate) use unit_period::{UNIT_PERIOD, WHEEL_STEP};
