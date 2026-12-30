//! The round-17 BIM command rows: the leadered keynote and the spot elevation.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `KEYNOTELEADER <x> <y> <dx> <dy> <key>`: one static model-space keynote
    // text plus its leader line.
    ("KEYNOTELEADER", CommandId::KeynoteLeader),
    // `SPOTELEVATION <x> <y>`: one static model-space spot-elevation text
    // whose value comes from the active viewport work plane.
    ("SPOTELEVATION", CommandId::SpotElevation),
];
