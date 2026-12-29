//! `INSERT` create-command contract tests (bounded v1: existing blocks only).
//!
//! The command creates **one** `SemanticGeometry::Insert` reference through the
//! shared typed create funnel. The block table is read-only: no definition is
//! added, removed or modified. The transform is the importer's own
//! `T(insertion) · T(−base_point)`, so the block's stored base point lands on the
//! picked insertion point.

use super::*;
include!("insert_places.rs");
include!("insert_accepts.rs");
