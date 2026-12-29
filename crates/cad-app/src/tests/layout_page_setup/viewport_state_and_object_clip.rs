//! Layout viewport P1 contracts: `MVIEW LOCK|UNLOCK` / `HIDEPLOT ON|OFF`,
//! writable `viewport_locked` / `viewport_hide_plot` property rows, and the
//! `VPCLIP OBJECT` / `VPCLIP DELETE` boundary.
//!
//! Every accepted write is exactly one revision and one undo step; the
//! hide-plot flag is asserted to change the narrow plot rule's output (the
//! `cad-representation` plot builder), and every refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout, PaperViewport};
use cad_domain::{SemanticGeometry, SpaceId};
include!("mview_hides.rs");
include!("property_rows.rs");
