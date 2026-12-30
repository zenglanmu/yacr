//! The 2026-11-07 view/space batch: `REDRAW`, `REGEN`, `VIEW`, `VIEWGO`,
//! `VIEWBACK`, `VIEWFORWARD` and `VPOINT`.
//!
//! Every function here mutates **session view state only**: the viewport camera,
//! the 2D/3D mode, the plan work plane, the active drawing space, the bounded
//! `ZOOM PREVIOUS` history or the session's named-view store. None of them
//! writes the drawing, bumps its revision, creates a `cad-history` entry or opens
//! a transaction.
//!
//! `REDRAW`/`REGEN` are explicit refresh stamps rather than camera changes: the
//! former advances [`Viewport::refresh_generation`] and the session generation,
//! the latter advances [`Viewport::regen_generation`] and
//! [`SessionState::regen_generation`] so a host can invalidate its derived scene
//! cache. Neither pushes a `ZOOM PREVIOUS` snapshot, because the view does not
//! change.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_domain::Point3;

use crate::camera::{add, cross, dot3, length3, normalize3, scale3, sub};
use crate::{CommandPayload, VPointInput, ViewCommand, ViewSnapshot};

mod callout;
mod duplicate_view;
mod elevation;
mod redraw;
mod scope_crop;
mod view_range;
mod vpoint;
mod walk;
pub(crate) use vpoint::{
    camera_refusal, checked_view_name, payload_free, rotate_about, unknown_view, up_for,
    view_outcome,
};

/// A `<code>: <detail>` invalid-input refusal (same shape as `app_arch`).
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
