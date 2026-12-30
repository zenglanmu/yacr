//! The round-18 BIM command rows: the keynote library, the type selector and
//! the spot-coordinate annotation.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `KEYNOTEKEY ADD <key> <text...>|DELETE <key>|LIST`: manage the document's
    // keynote library rows (`tables/keynote-library.json`).
    ("KEYNOTEKEY", CommandId::KeynoteKey),
    // `SETTYPE <family> <type>`: switch the selected BIM elements to a loaded
    // family type definition.
    ("SETTYPE", CommandId::SetType),
    // `SPOTCOORDINATE <x> <y>`: one static model-space spot-coordinate text.
    ("SPOTCOORDINATE", CommandId::SpotCoordinate),
];
