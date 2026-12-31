//! Layer, text-style, linetype and dimension-style tables for the DXF export.
//!
//! Entities reference layers/styles/linetypes/dim styles by name, so every table
//! entry an exported entity can name must exist before the entities are added.
//! Missing text-style names are substituted with `Standard` (with a diagnostic),
//! never written as a dangling reference.
//!
//! # DIMSTYLE rows: the table pass writes the row, the entity pass the snapshot
//!
//! Every stored [`cad_db::DimStyle`] row is written here, so a row created by
//! `DIMSTYLE NEW` (or edited by `DIMSTYLE MODIFY`) survives SAVE → OPEN even
//! when no dimension references it yet. A dimension then writes (replaces) the
//! record for the style **it names** from its own resolved snapshot
//! ([`super::dimension`]): DXF has exactly one DIMSTYLE record per name, so a
//! non-retroactive table edit cannot be represented separately from the entity
//! that still carries the old values. That conflict is reported, never silent.

use acadrust::tables::{
    DimStyle as DxfDimStyle, Layer as DxfLayer, LineType as DxfLineType, LineTypeElement, TextStyle,
};
use acadrust::{CadDocument, Color as DxfColor, LineWeight as DxfLineWeight, Transparency};
use cad_db::{
    DimStyle as DbDimStyle, DrawingDatabase, LayerAttributes, LayerLineWeight,
    LineType as DbLineType,
};
use cad_domain::Unit;

use super::report::{ExportDiagnostic, ExportFormat, ExportOutcome, ExportReport};
use super::xref_export::XrefDefinitions;
use crate::style::is_continuous_linetype;
include!("unit_insunits.rs");
include!("ensure_text.rs");
