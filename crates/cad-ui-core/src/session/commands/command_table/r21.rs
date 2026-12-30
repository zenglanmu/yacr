//! The round-23 BIM command row: the family type row lifecycle.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `FAMILYTYPE DELETE <family> <type>` /
    // `FAMILYTYPE RENAME <family> <type> <new-type>`: rename or delete one
    // loaded family type row.
    ("FAMILYTYPE", CommandId::FamilyType),
];
