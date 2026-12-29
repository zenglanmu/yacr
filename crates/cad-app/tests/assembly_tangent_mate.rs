//! Tangent mates between one cylindrical B-rep face and one planar B-rep face
//! in either selection order: the axis is made parallel to the plane at one
//! radius on the current side, sliding in the plane and along the axis stays
//! free, a re-solve is a no-op, the row survives reopen and re-solves,
//! `MATEFLIP` moves the cylinder to the opposite side of the plane (and back),
//! and the command refuses whole components/bodies, planar-planar, edge-edge,
//! face-edge, mixed references, scalars and viewer mode. A tangent mate
//! between two cylindrical faces is covered by `assembly_tangent_cylinder.rs`
//! and `assembly_tangent_flip.rs`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_mate_chunks/add_sub.rs");
include!("assembly_tangent_mate_chunks/tangent_mate.rs");
