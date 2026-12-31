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
//! * `DIMREGEN`/`DIMDISASSOCIATE` are explicit no-op diagnostics (R58: this
//!   build records bounded associative dimensions for radial, diameter,
//!   arc-length and jogged large-radius subtypes and rebuilds them on source
//!   edits through the shared write path, but these two commands still do not
//!   re-run the rebuild or clear a record — declared gaps).
//! * `DIMJOGLINE`/`DIMBREAK` are unconditional named refusals: the domain has no
//!   jog field and no dimension-line break record. They never delete or trim the
//!   dimension.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{DimensionStyleValues, TextAlignH};

mod dim_text_edit;
mod min_dimension_edit_extent;
pub(crate) use dim_text_edit::{report_outcome, unchanged_outcome};
pub(crate) use min_dimension_edit_extent::{
    add, angular_justify_anchor, batch_payload, describe_dimension_kind, dimtedit_alignment,
    direction_of, dot, drawing_of, invalid, justify_text_anchor, plane_z, rebuild_dimension,
    resolve_dimension, resolve_selected_dimensions, scale_point, sub, unsupported,
    SelectedDimension, MIN_DIMENSION_EDIT_EXTENT,
};
