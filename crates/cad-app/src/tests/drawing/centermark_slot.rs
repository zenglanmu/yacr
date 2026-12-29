//! `CENTERMARK SLOT CENTER|ENDS`: straight-slot centre marks on model space,
//! active sheets and projected drawing-copy layers. The historical CIRCLE/ARC
//! `CENTERMARK` path is untouched and never auto-detects a slot; every
//! malformed slot argument or non-slot selection is zero-write.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::command_payload::DashLayerOps;
use crate::tests::inquiry::app_from_builder;
include!("slot_ends.rs");
include!("slot_center.rs");
