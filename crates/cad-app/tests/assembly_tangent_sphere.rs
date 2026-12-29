//! Tangent mates between a spherical B-rep face and a planar B-rep face:
//! the sphere contributes its placement-mapped centre and scaled radius, so
//! `MATE TANGENT` puts the signed centre-to-plane distance at the radius while
//! keeping the current side (the second component moves, either selection
//! order, no rotation). `MATEFLIP` moves the second component to the other side
//! once and keeps the row's toggled flag; the steady-state solver keeps the
//! current side on reopen and on later solves. Sphere–edge
//! tangent pairs are refused by name without writing, and a fabricated tangent
//! row with no plane/sphere or cylinder solution refuses the flip without
//! writing. (Sphere–sphere tangency is covered by `assembly_tangent_sphere_pair`
//! and sphere–cylinder tangency by `assembly_tangent_sphere_axis`, and sphere–cone
//! tangency by `assembly_tangent_cone_sphere`.)

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMate, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_sphere_chunks/body_placement.rs");
include!("assembly_tangent_sphere_chunks/plane_sphere.rs");
