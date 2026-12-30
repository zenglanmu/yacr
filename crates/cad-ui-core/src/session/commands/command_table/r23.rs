//! The round-26 BIM command row: the static assembly grouping marker.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `ASSEMBLY <name...>`: create one static model-space assembly grouping
    // marker for the selected BIM elements.
    ("ASSEMBLY", CommandId::Assembly),
];
