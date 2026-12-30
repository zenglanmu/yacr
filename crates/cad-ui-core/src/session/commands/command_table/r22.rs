//! The round-25 BIM command row: document-level project information.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `PROJECTINFO LIST` / `PROJECTINFO SET <field> <value...>` /
    // `PROJECTINFO CLEAR <field>`: read or edit the document-level project
    // information.
    ("PROJECTINFO", CommandId::ProjectInfo),
];
