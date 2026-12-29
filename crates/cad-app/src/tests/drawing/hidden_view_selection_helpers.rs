//! Shared builders and assertions for the `DRAWVIEW ... HIDDEN` copy-layer
//! selection contract tests (`hidden_view_selection`).

#![allow(unused_imports, unused_macros)]
use super::view_curves_helpers::*;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout, PaperViewport};
include!("box_mesh.rs");
include!("bounds_rows.rs");
