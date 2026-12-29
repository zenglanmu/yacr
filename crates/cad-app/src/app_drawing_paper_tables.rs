//! Static paper tables derived from stored rows: `WELDCUTLIST`, `SHEETLIST`,
//! `MATLIST`, `BIMTABLE` and `REVISIONTABLE`.
//!
//! Each command writes a grid of ordinary paper LINEs + TEXT cells at the typed
//! bottom-left coordinate, on layer 0, in one transaction / one undo step. The
//! rows are **derived**, never a second model:
//!
//! * `WELDCUTLIST` uses [`crate::weldment_cut_rows`] (profile/section, summed
//!   source-line length, member count);
//! * `SHEETLIST` lists `drawing.layouts()` (1-based index, name, entity count,
//!   sheet format token); the format column is derived from the layout's drawn
//!   standard frame via [`crate::current_sheet_format`], and a sheet with no
//!   recognisable standard border writes an empty cell;
//! * `MATLIST` lists `drawing.materials().iter()` (name, colour, transparency,
//!   texture). The `TEXTURE` cell holds the material's document texture key
//!   (`textures/<key>` form) verbatim, or one empty TEXT cell when the row has
//!   no texture: no placeholder key is synthesised. The first three columns stay
//!   `[55, 20, 25]` mm; the `TEXTURE` column widens with its longest key:
//!   `clamp(max(24.0, header_width, longest_key_width + 2.0), 24.0, 80.0)` mm,
//!   with the same glyph estimate as `REVISIONTABLE` (an ASCII glyph is
//!   `0.6 × 3.5 mm`). A canonical 36-character key is estimated at `75.6` mm,
//!   so its column becomes `77.6` mm and the full key sits inside the table's
//!   right border; a sheet with no texture keeps the `24` mm minimum.
//! * `BIMTABLE` lists the document's BIM components through the same projection
//!   as `cad_bim_query` (`BimIndex::rows`, every component, never paged or
//!   truncated): category, name, level, type and material, with a missing field
//!   written as an empty cell.
//! * `REVISIONTABLE` lists the document's revision rows (`session.revisions`):
//!   label (`REV`) and description (`DESCRIPTION`) by default, or four columns
//!   (`REV`, `DESCRIPTION`, `DATE`, `APPROVED`) when any row carries a non-empty
//!   date or approver; a missing detail cell is an empty TEXT cell. The row cap
//!   is 64. The rows are document metadata, so the table is a static snapshot
//!   and is not refreshed when `REVISION` later edits the rows. `REV` stays
//!   20 mm and `DESCRIPTION` stays 120 mm; each detail column (`DATE`,
//!   `APPROVED`) widens with its text: `clamp(max(24.0, header_width,
//!   longest_value_width + 2.0), 24.0, 64.0)` mm, where an ASCII glyph is
//!   estimated at `0.6 × 3.5 mm` and a non-ASCII glyph at `1.0 × 3.5 mm`. Short
//!   values therefore keep the original `[20, 120, 24, 24]` columns; long values
//!   up to 64 mm extend the table to the right from its fixed anchor.
//!
//! Every entity of one command shares a single `draw_order` value
//! ([`WELD_CUTLIST_ORDER`] 900, [`SHEET_LIST_ORDER`] 910, [`MAT_LIST_ORDER`]
//! 920, [`BIM_TABLE_ORDER`] 930, [`REVISION_TABLE_ORDER`] 940), so a re-run
//! deletes exactly its own previous table on the active sheet and never touches
//! the BOM band (`>= 1000`), notes (`800`) or symbols (`810`). The five bands
//! are disjoint, so one table command
//! cannot delete another.
//!
//! Refusals happen before the transaction: a non-paper active space
//! (`drawing.no_sheet`), non-finite coordinates (`drawing.tables.coordinates`),
//! an empty source (`drawing.tables.no_weldment` / `.no_sheets` /
//! `.no_materials` / `.no_bim`; `drawing.revisions_empty` for the revision
//! table), too many rows (`drawing.tables.cap`, never a
//! silent truncation) and a table wider than the sheet budget
//! (`drawing.tables.width`). `BIMTABLE` is a static snapshot of the document's
//! BIM rows: it creates no BIM row and no table object, so it does not
//! auto-update when the BIM data changes.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH,
    TextAlignV, TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};
include!("weld_cutlist.rs");
include!("weld_cut.rs");
