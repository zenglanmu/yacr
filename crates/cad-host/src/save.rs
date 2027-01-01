//! Native save, lossy export and plot: the host-owned writing funnels.
//!
//! `SAVE` writes **only** the native `.ymodel` archive (ADR-0041 D1): it is the
//! one lossless, re-openable format, so the opened source's extension never
//! selects a different purpose. `EXPORT` is the explicit "write another format"
//! command: every lossy format goes through the connector registry — DXF, an
//! **experimental** DWG through upstream acadrust, and the neutral-mesh / IFC /
//! SketchUp / glTF lanes — with the **chosen target's extension** deciding the
//! writer. An export may overwrite the opened source (a deliberate user choice);
//! the atomic write's `.bak` is the protection (ADR-0041 D4).
#![allow(unused_imports, unused_macros)]
use super::*;
use crate::policy::{self, PlotFormat, SaveFormat};
use cad_domain::Completeness;
use cad_platform::SavePurpose;

pub mod resources;

pub use resources::{
    ResourceCandidate, ResourcePreview, ResourceReport, ResourceSkip, RESOURCE_BUDGET_ENTRY_BYTES,
    RESOURCE_BUDGET_TOTAL_BYTES,
};

mod capture_outcome;
mod export_ymodel;
mod pdf_layouts;
mod plot_outcome;
mod poll_pending_save;
pub(crate) use capture_outcome::CaptureOutcome;
pub use pdf_layouts::{PdfLayoutsExport, MAX_PDF_LAYOUT_PAGES};
pub(crate) use plot_outcome::{
    unix_seconds_now, PlotOutcome, SaveFailure, SaveOutcome, YmodelSaveOutcome,
};
