//! The style-table projections of `cad_status` (`textStyles`, `dimStyles`,
//! `mleaderStyles`).
//!
//! One row per stored `DIMSTYLE` / `MLEADERSTYLE` table entry; the values are
//! copied verbatim from the authoritative tables and the enum fields use their
//! canonical typed tokens. Nothing here derives a value or mutates a table.

use serde::Serialize;
include!("cad_text.rs");
include!("style.rs");
