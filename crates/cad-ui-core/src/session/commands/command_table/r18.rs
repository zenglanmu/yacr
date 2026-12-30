//! The round-20 BIM command rows: the static area-tag and space-tag
//! annotations.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `AREATAG <x> <y> <name...>`: one static model-space area-tag annotation.
    ("AREATAG", CommandId::AreaTag),
    // `SPACETAG <x> <y> <name...>`: one static model-space space-tag annotation.
    ("SPACETAG", CommandId::SpaceTag),
];
