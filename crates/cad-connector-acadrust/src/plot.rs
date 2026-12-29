//! Plot-settings import: read PLOTSETTINGS objects and each layout's embedded
//! plot data into the database's plot-settings table.
//!
//! This is deliberately a separate module from `entity.rs`: plot configuration
//! is document-level metadata, not entity geometry, and the two have no shared
//! state. The importer never invents a vendor configuration: a layout whose
//! file carries no plot data simply gets no record, and the database reports an
//! explicit documented default page at query time.
//!
//! Two sources are read, in priority order:
//!
//! 1. A standalone `ObjectType::PlotSettings` owned by (DXF group 330) the
//!    layout object. Its DXF group 1 `page_name` is the **page setup name** and
//!    is imported as the layout's `page_setup_name` binding — it is never used
//!    to guess which layout the object belongs to.
//! 2. The plot fields embedded in the layout's own `ObjectType::Layout` record,
//!    which is how native DWG stores the same data.
//!
//! Whichever source has a non-empty paper size wins; the values are copied
//! verbatim and their provenance is marked [`PlotProvenance::Imported`].
//!
//! Plot features this build reads but does not apply (a referenced CTB/STB plot
//! style table, a non-default shade-plot request) are never silently ignored:
//! they are modelled as [`UnsupportedPlotFeature`] and the caller turns each
//! into an explicit `import.*` diagnostic on the import report, so a drawing
//! carrying a plot style sheet reports `Unsupported` rather than success.

use acadrust::objects::{ObjectType, PlotPaperUnits as AcadUnits, PlotRotation as AcadRotation};
use acadrust::CadDocument;
use cad_db::{
    PlotMargins, PlotPaperUnits, PlotProvenance, PlotRotation, PlotSettingsRecord, PlotType,
};
use cad_domain::{CadResult, LayoutId};
use std::collections::HashMap;
include!("imported_plot.rs");
include!("rotation_codes.rs");
