//! The round-11 BIM command rows: non-rectangular slab openings, the static
//! schedule and the static legend.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth>
    // <CIRCLE|ELLIPSE>`: one non-rectangular opening cut into the selected
    // floor/roof slab.
    ("OPENINGPROFILESLAB", CommandId::OpeningProfileSlab),
    // `SCHEDULE <x> <y> [title]`: one static model-space category/count
    // schedule.
    ("SCHEDULE", CommandId::Schedule),
    // `LEGEND <x> <y> [title]`: one static model-space family/type legend.
    ("LEGEND", CommandId::Legend),
];
