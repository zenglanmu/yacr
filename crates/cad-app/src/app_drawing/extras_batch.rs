//! The 2026-11-07 extras batch write paths: `SKETCH`, `TRACE`, `MOCORO` and
//! `LINETYPE`.
//!
//! Every write validates its whole input **before** opening a transaction and
//! then commits one transaction / one undo step. `SKETCH`/`TRACE` create one
//! LWPOLYLINE on the session's active layer (no `SKETCH`/`TRACE` entity type
//! exists — see [`crate::command_id::extras`]); `MOCORO` reuses the existing
//! MOVE/COPY/ROTATE/SCALE write paths; and `LINETYPE SET` reuses
//! `SETENTITYPROPERTY` (the one entity-property write path). `LINETYPE LIST` is
//! read-only.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{LinetypeCommand, MocoroCommand};

mod mocoro_label;
mod refusal;
mod sketch;
pub(crate) use mocoro_label::{mocoro_label, validate_mocoro};
pub(crate) use refusal::{refusal, rerouted};
