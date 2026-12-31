//! The round-26/27 BIM command rows: the static assembly grouping marker and
//! its delete/list management commands.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `ASSEMBLY <name...>`: create one static model-space assembly grouping
    // marker for the selected BIM elements.
    ("ASSEMBLY", CommandId::Assembly),
    // `ASSEMBLYDELETE <name...>`: delete one stored assembly grouping marker
    // and its BIM block.
    ("ASSEMBLYDELETE", CommandId::AssemblyDelete),
    // `ASSEMBLYLIST`: read-only report of the stored assembly markers.
    ("ASSEMBLYLIST", CommandId::AssemblyList),
    // `ASSEMBLYRENAME <old> <new>`: rename one stored assembly marker.
    ("ASSEMBLYRENAME", CommandId::AssemblyRename),
    // `MULLION <x> <y> <z> <height> <width> <depth> [name...]`: create one
    // exact vertical mullion solid.
    ("MULLION", CommandId::Mullion),
    // `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`: create one
    // exact horizontal mullion solid.
    ("MULLIONH", CommandId::MullionH),
    // `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
    // [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
    // [NAME <name...>]`: create one exact curtain-wall grid of mullion solids.
    ("CURTAINGRID", CommandId::CurtainGrid),
    // `ASSEMBLYVIEW <name...>`: create one named view from a stored assembly
    // grouping marker.
    ("ASSEMBLYVIEW", CommandId::AssemblyView),
];
