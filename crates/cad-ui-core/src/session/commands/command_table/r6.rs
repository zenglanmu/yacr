//! The round-6 BIM command rows: concrete cover settings, face-based wall/roof
//! creation and the work-plane session commands. Split out so `base.rs` stays
//! inside the code-size gate.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `COVER <distance> [name]`: the document's default concrete cover setting.
    ("COVER", CommandId::RebarCover),
    // `WALLBYFACE` / `ROOFBYFACE <thickness> [name]`: face-based exact solids.
    ("WALLBYFACE", CommandId::WallByFace),
    ("ROOFBYFACE", CommandId::RoofByFace),
    // `WORKPLANESET` / `WORKPLANESHOW`: session/view work-plane state.
    ("WORKPLANESET", CommandId::WorkPlaneSet),
    ("WORKPLANESHOW", CommandId::WorkPlaneShow),
];
