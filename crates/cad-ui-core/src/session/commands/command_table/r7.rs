//! The round-7 BIM command rows: phasing settings, face-based curtain systems
//! and the steel member end modifiers. Split out so `base.rs` stays inside the
//! code-size gate.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `PHASING <name>`: the document's active project phase.
    ("PHASING", CommandId::Phasing),
    // `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]`:
    // a mullion grid on a selected planar face, with an optional panel fill
    // thickness.
    ("CURTAINBYFACE", CommandId::CurtainByFace),
    // `SHORTEN` / `MITER <START|END> <value>`: steel member end modifiers.
    ("SHORTEN", CommandId::Shorten),
    ("MITER", CommandId::Miter),
];
