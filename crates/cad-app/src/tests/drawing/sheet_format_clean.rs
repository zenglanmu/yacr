//! `SHEETFORMAT <current format>`: zero-write unchanged only when the sheet is
//! clean; an overlapping, duplicated, partial or stale-title sheet of the same
//! recognised format is cleaned by the same migration.
//!
//! Cleanliness (r162): the layer-0 paper template lines matching any of the 70
//! standard template segments (5 formats x 14) must be exactly the target's 14
//! segments, each once; every title field must have zero or exactly one TEXT on
//! its standard anchors (the 5 format widths), and when present it must sit at
//! the target anchor. Non-template lines, other layers, model-space rows,
//! viewports and off-anchor text do not affect the check and are kept.
//!
//! The title migration keeps idempotency: source is the first TEXT at the old
//! format's anchor, else the first already at the target anchor, else the first
//! at any standard anchor; every other standard-anchor TEXT for that field is
//! deleted as stale. A field with no standard-anchor text is left alone.

use super::*;
use crate::drawing_title::{paper_text, DrawingTitleField};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
include!("clean_sheet.rs");
include!("clean_sheet_missing.rs");
