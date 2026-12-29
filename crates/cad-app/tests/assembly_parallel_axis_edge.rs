//! Parallel mates between an axis and a linear mesh edge in either order (plus
//! the existing face/edge/axis pairs): the second reference's component rotates
//! about the second anchor so its direction matches the first (or its negation
//! after `MATEFLIP`); only rotation, so the anchor and the offset stay put, the
//! first component never moves, one transaction / one undo step covers the
//! solve, steady states write nothing, and the flipped row survives reopen.
//! Planar-face/axis/edge and sphere-centre combinations stay refused under
//! `assembly.mate.parallel_reference` without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_parallel_axis_edge_chunks/body_placement.rs");
include!("assembly_parallel_axis_edge_chunks/axis_edge.rs");
