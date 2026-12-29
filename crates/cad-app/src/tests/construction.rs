//! `CONSTRUCTION` command, profile exclusion and snapshot round-trip contracts.
//!
//! One `render_attributes.construction` flag per top-level model-space 2D
//! sketch curve/point: display/sketch metadata only, one revision/undo step, and
//! feature profile/profile-path builders skip construction rows.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, EntityRenderAttributes, Layer};
include!("construction_chunks/construction_toggles.rs");
include!("construction_chunks/loft_skips.rs");
