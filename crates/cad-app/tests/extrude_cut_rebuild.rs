//! Downstream `BooleanSubtract` replay during feature-history rebuild:
//! a blind `EXTRUDECUT <depth>` keeps its recorded depth while a through-all
//! row keeps recomputing its reach from the current rebuilt body.
//!
//! A fake modeler pins the command-layer contract: the rebuilt cutter request's
//! distance, direction and profile placement. The real-kernel geometry of these
//! cuts is outside this fake-modeler file.

use std::sync::{Arc, Mutex};

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandOutcome, CommandPayload, ExtendedCommandId, FeatureEditInput,
    FeatureHistoryRow, PersistenceState, SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
include!("extrude_cut_rebuild_chunks/line_target.rs");
include!("extrude_cut_rebuild_chunks/editing_base.rs");
