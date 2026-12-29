//! Automatic title-block page numbers: `MAKEDRAWING`/`NEWSHEET`,
//! `LAYOUT COPY` and `LAYOUT DELETE` keep every sheet's Sheet field at
//! `SHEET <position>/<total>`.
//!
//! The rewrite is a plain TEXT edit of the anchored title row, so it rides the
//! creating command's transaction and undo record; a user-defined title (any
//! text not shaped `SHEET <d>/<d>`) and a layout without a title block are left
//! alone. `LAYOUT RENAME` never changes the number (it is positional).

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("sheet_number.rs");
include!("layout_delete.rs");
