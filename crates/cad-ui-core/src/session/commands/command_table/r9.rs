//! The round-9 BIM command rows: project worksets, local sync and reload
//! latest. The link-model commands are extended variants in `io.rs`.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `WORKSETS <name> [ASSIGN]`: set or add the active workset and optionally
    // assign the selection.
    ("WORKSETS", CommandId::Worksets),
    // `SYNC`: store the current drawing revision as the synced revision.
    ("SYNC", CommandId::Sync),
    // `RELOADLATEST`: undo recorded drawing steps back to the last synced
    // revision.
    ("RELOADLATEST", CommandId::ReloadLatest),
];
