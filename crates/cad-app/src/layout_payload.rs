//! Typed input for the 2026-11-07 layout / viewport batch.
//!
//! Kept out of `command_payload.rs` (which is already at the file-size ceiling)
//! and out of the command enum for the same reason. Every variant is an
//! **input**, never behaviour: `crate::app_layout` validates it and then reads,
//! switches space, or performs the one-transaction layout/viewport write
//! documented in [`crate::command_id::layout`].

use cad_db::{PlotRotation, PlotType};
use cad_domain::Point3;
include!("layout_payload_wizard.rs");
