//! The round-16 BIM command rows: global parameters, the section box, the
//! scope-box view crop and the room tag.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `GLOBALPARAM ADD|SET|DELETE|LIST`: the document's global-parameter
    // formulas stored in `tables/global-parameters.json`.
    ("GLOBALPARAM", CommandId::GlobalParam),
    // `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`: one static 3D section-box
    // wireframe reference frame.
    ("SECTIONBOX", CommandId::SectionBox),
    // `SCOPECROP <name...>`: crop the active 2D plan viewport to a named scope
    // box's XY rectangle (view state only).
    ("SCOPECROP", CommandId::ScopeCrop),
    // `ROOMTAG <x> <y> <name...>`: one static model-space room-tag annotation.
    ("ROOMTAG", CommandId::RoomTag),
];
