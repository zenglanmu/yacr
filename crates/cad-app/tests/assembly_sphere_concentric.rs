//! Concentric mates on spherical B-rep faces: sphere–sphere centres coincide;
//! sphere–cylinder / sphere–cone puts the sphere centre on an axis (either
//! order), no rotation, with remaining freedom kept. One transaction/undo,
//! survives reopen, MATEFLIP refuses without writing. Spheres with planes,
//! edges, tori or whole components refuse by name; tori stay unsupported.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_sphere_concentric_chunks/body_placement.rs");
include!("assembly_sphere_concentric_chunks/sphere_faces.rs");
