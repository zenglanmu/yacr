//! Tangent mates between two cylindrical B-rep faces (external tangency) in
//! either selection order: the second axis is rotated parallel to the first,
//! moved to the radial offset `r1 + r2` on the current side while keeping its
//! axial position, a re-solve is a no-op, the row survives reopen and re-solves,
//! `MATEFLIP` switches to the internal offset `|r1 - r2|` (and back), and the
//! command refuses whole components/bodies, axis/edge, planar/planar,
//! face/edge, mixed references, scalars and viewer mode.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_cylinder_chunks/cylinders_made.rs");
include!("assembly_tangent_cylinder_chunks/coaxial_cylinders.rs");
