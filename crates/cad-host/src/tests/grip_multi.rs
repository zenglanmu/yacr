//! Multi-hot grip session contracts (`Shift`-click hot set, markers, multi-hot
//! `Stretch`/`Move`, and the named refusal of multi-hot
//! `Rotate`/`Scale`/`Mirror`).
//!
//! These drive the real `HostCore` pointer sequence and read back the
//! authoritative `cad-db` rows, history, selection, session state and overlay
//! inputs afterwards. Synthetic contracts only: no window, GPU or pixel evidence.
#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::grips::{
    GripId, GripKind, GripMode, REASON_GRIP_COPY_PENDING, REASON_GRIP_MULTI_MODE_PENDING,
};
use cad_domain::{EntityId, Point3, Revision};
include!("grip_multi_chunks/shift_click.rs");
include!("grip_multi_chunks/multi_hot.rs");
