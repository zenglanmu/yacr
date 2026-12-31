//! The 2026-11-07 dimension-editing batch: `DIMSTYLE` (`-DIMSTYLE`),
//! `DIMTEDIT`, `DIMEDIT`, `DIMOVERRIDE`, `DIMREGEN`, `DIMDISASSOCIATE`, `QDIM`,
//! `DIMJOGLINE` and `DIMBREAK`.
//!
//! The full contract, including every declared boundary, lives in
//! [`crate::command_id::dimension_edit`]. In short:
//!
//! * `DIMSTYLE LIST`/`CURRENT` are read-only reports of the stored DIMSTYLE
//!   table; `DIMSTYLE SET` writes the session's current style and the write forms
//!   are post-import table writes (one transaction / one undo step);
//!   post-import style-table write API.
//! * `DIMTEDIT`/`DIMEDIT`/`DIMOVERRIDE` reuse the existing
//!   [`DimensionGeometry`] entity: they rebuild it through the shared synthesis
//!   from a mutated definition / style snapshot / text override and write every
//!   changed entity in **one transaction / one undo step**.
//! * `QDIM` creates one `DimensionKind::Aligned` dimension per selected straight
//!   `LINE`, also in one transaction / one undo step.
//! * `DIMREGEN` (R59 real write) rebuilds every associated dimension in the
//!   current document from its current source CIRCLE/ARC and degrades missing
//!   sources by clearing only the record; `DIMDISASSOCIATE` (R59 real write)
//!   clears the record of every selected associated dimension. Both are one
//!   transaction / one undo step and Work-only.
//! * `DIMJOGLINE`/`DIMBREAK` (R60) are bounded real writes: the domain stores
//!   the optional `jog` / `breaks` line-decoration records (`DimensionGeometry`
//!   payload minor 127), the synthesis draws the jog symbol / splits the display
//!   lines at the gaps, and one transaction / one undo step records the result.
//!   Only a linear or aligned dimension is supported; measurement and text are
//!   unchanged and the dimensions/crossing objects are never deleted or trimmed.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{DimensionStyleValues, TextAlignH};

mod dim_jog_break;
mod dim_text_edit;
mod min_dimension_edit_extent;
pub(crate) use dim_text_edit::{report_outcome, unchanged_outcome};
pub(crate) use min_dimension_edit_extent::{
    add, angular_justify_anchor, batch_payload, describe_dimension_kind, dimtedit_alignment,
    direction_of, dot, drawing_of, invalid, justify_text_anchor, plane_z, rebuild_dimension,
    resolve_dimension, resolve_selected_dimensions, scale_point, sub, unsupported,
    SelectedDimension, MIN_DIMENSION_EDIT_EXTENT,
};
