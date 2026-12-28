//! `MAKEDRAWING`: one drawing sheet with a title block and one projected view.
//!
//! SolidWorks' "Make Drawing from Part" creates a sheet, a title block and a
//! model view. This bounded command does exactly that much with the models this
//! build already has:
//!
//! * one new paper layout (`SheetN`) with a **real paper viewport**: the existing
//!   renderer clips and projects model geometry into it, so the view is drawn, not
//!   a stored placeholder;
//! * a geometric title block and view frame drawn as ordinary paper-space LINE
//!   rows, so they persist and plot through the same element table;
//! * the camera is fitted to the new sheet and the session switches to it.
//!
//! Everything lands in **one** revision and one undo step through the validated
//! combined layout/entity batch. The view fits the model bounds at a uniform
//! scale (never rotated), which is the only transform the layout renderer
//! supports. Text inside the title block, projected/section/detail views and
//! annotation/BOM tools are **not** implemented; they stay explicit pending rows
//! in the drawing profile.

#![allow(unused_imports, unused_macros)]
use crate::app_drawing::{layout_row, next_transaction_id};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layout, LayoutRow, PaperViewport, Style, StyleTableChanges,
};
use cad_domain::{
    Completeness, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, Transform3,
};
use cad_history::{drawing_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

mod draw_title;
mod ellipse_dimension;
mod frame;
mod parallel_dimension;
mod sheet_format;
mod sheet_w;
pub(crate) use ellipse_dimension::{
    ellipse_major_dimension_entities, plan_ellipse_major_dimension,
    plan_ellipse_major_dimension_with_diameter, EllipseMajorPlanned,
};
pub(crate) use frame::{
    detail_band_split, layout_view_region, projected_view_clips, sheet_size, standard_view_clips,
    two_band_split, view_region,
};
pub(crate) use parallel_dimension::{plan_parallel_line_dimension, ParallelLinesPlanned};
pub use sheet_format::current_sheet_format;
pub(crate) use sheet_w::{
    diameter_dimension_entities, invalid, line_entity, linear_dimension_entities, model_bounds,
    radius_dimension_entities,
};
