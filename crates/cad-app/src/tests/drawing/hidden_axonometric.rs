//! `DRAWVIEW ISO|DIMETRIC|TRIMETRIC ... HIDDEN`: the MAKE2D HLR pass on
//! axonometric view frames (`ViewAxes` takes the `u`/`v`/depth rows of
//! `projection_rotation`), paired visible/hidden layers, DASHED linetype,
//! scale/rotate, appending/bands/limits, selection, budgets, undo/redo and
//! persistence. The historical non-HIDDEN axonometric paths stay unchanged.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;

use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabaseBuilder, Layer};
include!("iso_hidden.rs");
include!("standard_hidden.rs");
