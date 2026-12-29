//! Coincident mates between linear references: two cylindrical/conical B-rep
//! axes, or an axis and a linear mesh edge in either order. The second
//! supporting line becomes collinear with the first (direction aligned, or
//! reversed when the row is flipped) while the axial slide stays free, only the
//! second component moves, one transaction / one undo step covers the solve,
//! and already-collinear pairs write nothing. `MATEFLIP` reverses the second
//! direction once and the solver keeps it; the persisted row survives reopen.
//! Spherical-centre, planar/axis and mixed face/edge pairs stay refused under
//! `assembly.mate.concentric_reference` / `reference_mix`, and edge/edge keeps
//! the existing face/edge path.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_coincident_line_chunks/body_placement.rs");
include!("assembly_coincident_line_chunks/axis_coincident.rs");
include!("assembly_coincident_line_chunks/coincident_refuses.rs");
