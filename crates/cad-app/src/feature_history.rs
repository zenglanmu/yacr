//! Applied part-feature history (`tables/feature-history.json`, minor 38).
//!
//! `tables/features.json` attaches **one parametric definition per element**, so
//! it cannot express a chain such as extrude → cut on the same body. This module
//! records what the part actually ran instead: one row per successful
//! `EXTRUDE`/`EXTRUDECUT`/`SHELL` command with its evaluation order, target body
//! and input elements, plus the operation's scalar (extrusion distance, cut
//! depth or computed wall) when it has one.
//!
//! The rows are **history, not a parametric evaluator**: the geometry is already
//! committed, and the tree projects the rows without re-running them. Recording is
//! session metadata (like assembly mates); save writes it, and open installs it
//! back. Undo removes the target body but not the row, so projection and save both
//! filter rows whose target no longer exists — an undone feature disappears, and a
//! redo (which restores the same entity id) brings it back without a second row.

use cad_db::{DrawingDatabase, FeatureOperation};
use cad_domain::{EntityId, SemanticGeometry};
use serde_json::{json, Value};
include!("feature_history_cap.rs");
include!("json_reconcile.rs");

#[cfg(test)]
mod tests;
