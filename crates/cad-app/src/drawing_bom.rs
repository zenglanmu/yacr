//! Editable drawing bill-of-materials state (`tables/drawing-bom.json`).
//!
//! `DRAWBOM` derives the first table from the model's block references. Once
//! inserted, the table is a small document-owned row set: `BOMSET` changes one
//! row's quantity or part name and `BOMDELETE` removes a row. The paper geometry
//! is regenerated from these rows in one transaction; the table itself is
//! session metadata written at the snapshot boundary (like mates), so an undo of
//! the paper geometry does not undo the row edit (documented limitation).
//!
//! The table also carries a small column template (`BOMTEMPLATE`): the three
//! header labels, their column widths and the cell text height. A non-default
//! template is written to `tables/drawing-bom-template.json` (minor 40) so an
//! older document keeps its 39 tier.

#![allow(unused_imports, unused_macros)]
use cad_domain::LayoutId;
use serde_json::{json, Value};

mod bom_cap;
mod validate;
pub(crate) use bom_cap::builtin_header_ok;
pub use bom_cap::{
    total_width, BomColumn, BomCopyInput, BomDerivedColumn, BomDerivedInput, BomInsertInput,
    BomMoveInput, BomRow, BomSetInput, BomSortField, BomSortInput, BomTemplate, BomTemplateInput,
    BomTemplatePreset, BomTemplatePresetInput, BOM_CAP, BOM_COLUMN_CAP, DEFAULT_DERIVED_WIDTH,
    DEFAULT_EXTRA_WIDTH,
};
pub use validate::DrawingBomTable;
