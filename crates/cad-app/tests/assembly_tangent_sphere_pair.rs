//! Tangent mates between two spherical B-rep faces: each sphere contributes its
//! placement-mapped centre and scaled radius, so `MATE TANGENT` translates the
//! second component along the current centre-to-centre line until the centre
//! distance is `r1 + r2` (external tangency; the centres take `+X` when they
//! coincide), without rotating either component. `MATEFLIP` switches the row to
//! internal tangency `|r1 - r2|` (equal radii are refused without writing) and
//! back. The steady-state solver keeps the stored flag, so a saved internal row
//! survives reopen. Sphere–edge tangent pairs are still refused by name
//! without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_sphere_pair_chunks/spheres_become.rs");
include!("assembly_tangent_sphere_pair_chunks/mateflip_switches.rs");
