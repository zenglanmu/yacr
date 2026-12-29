//! `EXTRUDECUT [<depth>]`: the bare through-all cut and the blind-depth form.
//!
//! A **fake** modeler pins the command-layer contract: the extrusion request's
//! direction, distance and profile heights, the two-call cutter/subtract
//! sequence, one revision, one undo entry and one applied-history row. The
//! real-kernel geometry of a blind cut is outside this fake-modeler file; the
//! real-kernel through-all test lives in `cad-cli-tools/tests/solid_extrude_cut.rs`.

use std::sync::{Arc, Mutex};

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandOutcome, CommandPayload, ExtendedCommandId, PersistenceState,
    SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
include!("extrude_cut_depth_chunks/bare_extrudecut.rs");
include!("extrude_cut_depth_chunks/profile_top.rs");
