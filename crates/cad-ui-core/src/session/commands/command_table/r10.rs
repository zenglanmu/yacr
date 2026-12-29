//! The round-10 BIM command rows: non-rectangular wall openings, freestanding
//! openings and family type parameter editing.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`:
    // one non-rectangular opening cut into the selected wall.
    ("OPENINGPROFILE", CommandId::OpeningProfile),
    // `OPENINGFREE <x> <y> <z> <width> <depth> <height>`: one freestanding
    // opening box cut out of the selected exact bodies.
    ("OPENINGFREE", CommandId::OpeningFree),
    // `FAMILYTYPEEDIT <family> <type> <parameter> <value>`: edit one parameter
    // of a loaded BIM family type.
    ("FAMILYTYPEEDIT", CommandId::FamilyTypeEdit),
];
