//! Imported source surfaces (`tables/source-views.json`, `.ymodel` minor 58).
//!
//! A source surface is **metadata about the imported file's own view/sheet
//! structure**, not a Yacr named view. RVT projects carry hundreds of views,
//! sheets and viewports; this table records their identity so the project
//! browser can show them without inventing a camera or a `VIEW RESTORE` action.
//!
//! # What is stored
//!
//! * `view`: a `DBView*` record. `is_3d` is `true` only for a `DBView3d`;
//!   `has_camera` says whether the source record carried a readable camera.
//!   `restore` names the Yacr named view created from a camera **that also had a
//!   target**; a source view without a target stays informational.
//! * `sheet`: a sheet record with its number.
//! * `viewport`: a placed viewport; `parent` is the sheet's source id and
//!   `name` is its detail number (or the source view name when it has none).
//!
//! # Honest boundaries
//!
//! The row is a fact read from the source file plus, for a plan/section/drafting
//! view, a **derived** 2D camera and work plane (`view`, minor 59) that
//! `VIEWSOURCE` applies. The derivation is fitted from the source view's plane
//! and crop (or the decoded document bounds when the crop is off); it is not a
//! Revit-authored camera and the source view range, crop clipping and V/G
//! overrides are not applied. A row carries either a named-view link
//! (`restore`) or a derived camera (`view`), never both. A document with no
//! source rows writes no table and stays at its lower minor.

#![allow(unused_imports, unused_macros)]
use serde_json::{Map, Value};

use super::{
    camera_to_json, decode_camera, decode_work_plane, validate_camera, validate_work_plane,
    work_plane_to_json, ViewCamera, WorkPlane,
};
use crate::{CadError, CadResult};
include!("source_surface_cap.rs");
include!("source_surface_table.rs");
