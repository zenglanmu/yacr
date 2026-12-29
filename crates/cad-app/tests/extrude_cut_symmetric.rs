//! `EXTRUDECUT SYMMETRIC <total>`: the centred blind cut payload.
//!
//! A **fake** modeler pins the command-layer contract: the cutter is shifted
//! down by `total / 2` and extruded `total` along `+Z` so it straddles the
//! profile plane, the two-call cutter/subtract sequence, one revision, one undo
//! entry and one applied-history row (`value = Some(total)`, `symmetric =
//! true`). Invalid totals are refused before the kernel or any write. The
//! real-kernel geometry lives in
//! `cad-cli-tools/tests/solid_extrude_cut_symmetric.rs`.

use std::sync::{Arc, Mutex};

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandOutcome, CommandPayload, ExtendedCommandId, PersistenceState,
    SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
include!("extrude_cut_symmetric_chunks/symmetric_total.rs");
include!("extrude_cut_symmetric_chunks/bare_symmetric.rs");
