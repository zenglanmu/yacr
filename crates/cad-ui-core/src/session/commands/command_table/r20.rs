//! The round-22 BIM command row: the in-place legend refresh.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `LEGENDREFRESH <name...>`: rebuild one static model-space family/type
    // legend in place.
    ("LEGENDREFRESH", CommandId::LegendRefresh),
];
