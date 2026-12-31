//! Lossy Save As export: reverse-map the domain database to an acadrust document.
//!
//! This is a **Save As**, never a round-trip save. The domain database is a
//! resolved display model — `ByLayer` **linetype and lineweight** are flattened
//! and several kinds arrive pre-lossy — so the returned [`ExportReport`] records
//! every conversion and every drop explicitly. `ByLayer` **colour** is the
//! exception: it is preserved symbolically on import and written back
//! symbolically, so a layer colour survives the round trip, and block identity
//! is preserved by writing real `BLOCK_RECORD`s and `INSERT` records (see the
//! `insert` module). The caller (host/CLI) owns file I/O; this module only
//! produces bytes.
//!
//! [`ExportFormat::Dwg`] writes the same reverse-mapped document through
//! upstream `acadrust::DwgWriter` instead of `DxfWriter`. That path is
//! **experimental and lossy**, and its only evidence is a synthetic acadrust
//! self-roundtrip — never a claim that AutoCAD or any vendor opens the file.
//!
//! # ACIS payload and DXF container
//!
//! [`ExportRequest::acis_version`] selects the payload header version written
//! into a `3DSOLID` (ACIS 7.0 / SAT 700, the default, or ACIS 21.0 / ASM 21800)
//! and [`ExportRequest::dxf_target`] the DXF container (`R2010`, `R2013`,
//! `R2018`). The two are not free: the matrix is refused **before any writer
//! runs** with a stable code (`export.acis_asm_requires_r2013`,
//! `export.dwg_version_fixed`), and the accepted combinations are:
//!
//! * DXF `R2010` + ACIS 7.0 — inline SAT text (the historical output);
//! * DXF `R2013`/`R2018` + either payload version — a binary SAB/ASM blob in the
//!   `ACDSDATA` section;
//! * DWG (`AC1032` always, so `R2018` is the only accepted target) + either
//!   payload version — a binary SAB/ASM blob in the AcDs section.
//!
//! **Evidence boundary:** the ASM 21800 payload and every `AC1027`+ container
//! are read back only by our own ACIS reader. No third-party CAD application was
//! used to open them, so they are not a vendor-compatibility claim.

#![allow(unused_imports, unused_macros)]
mod accumulator;
mod acis;
mod adapter;
mod attribute;
mod body;
mod common;
mod constraints;
mod dimension;
mod entity;
mod field;
mod georeference;
mod groups;

// The export contract test asserts the variant name.
#[cfg(test)]
pub(crate) use entity::kind_name;
mod hatch;
mod insert;
mod multileader;
mod report;
mod solid_record;
mod table;
mod tables;
mod views;
mod xref_export;

pub use adapter::{AcadrustExporter, DESCRIPTOR_DWG, DESCRIPTOR_DXF};
pub use report::{
    ExportCounts, ExportDiagnostic, ExportFormat, ExportLimits, ExportOutcome, ExportReport,
    ExportSpace, MappingOutcome,
};

use acadrust::entities::acis::SatVersion;
use acadrust::{CadDocument, DxfVersion};
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{CadError, CadResult, Completeness, DocumentId, SpaceId, Transform3, UnitContext};
use serde::{Deserialize, Serialize};

use accumulator::ExportAccumulator;
use entity::{emit, EntityContext};
use groups::write_groups;

mod acis_version;
mod export_with_constraints;
#[cfg(test)]
mod tests;
mod write_header_variables;
mod write_layer_settings;
mod write_layer_states;
mod write_linetype_scale;
mod write_page_setups;
mod write_plot_style;
pub use acis_version::{export, AcisVersion, DxfTarget, ExportOptions, ExportRequest};
pub use export_with_constraints::export_with_constraints;
pub(crate) use export_with_constraints::{write_point_display_style, write_units};
pub(crate) use write_header_variables::write_header_variables;
pub(crate) use write_layer_settings::write_layer_settings;
pub(crate) use write_layer_states::write_layer_states;
pub(crate) use write_linetype_scale::{
    scale_list_dictionary, write_header_points, write_linetype_scale, write_scale_list,
};
pub(crate) use write_page_setups::write_page_setups;
pub(crate) use write_plot_style::write_plot_style;
