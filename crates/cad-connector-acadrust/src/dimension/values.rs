//! Resolved DIMSTYLE values used to draw a synthesized dimension, and the
//! acadrust -> database DIMSTYLE table mapping (ADR 0017 B.1/B.2).
//!
//! Submodule of [`crate::dimension`]. The domain owns the entity-level snapshot
//! ([`DimensionStyleValues`]); the database owns the style table
//! ([`cad_db::DimStyle`]). This module reads an acadrust `DimStyle`, maps it to
//! the table entry (full B.2(a) + B.2(b)), and resolves the snapshot the
//! synthesis consumes — so the importer, the database default and the creation
//! path share one resolution.

use super::*;
use acadrust::tables::DimStyle;
include!("db_dim.rs");
include!("imported_ext.rs");
