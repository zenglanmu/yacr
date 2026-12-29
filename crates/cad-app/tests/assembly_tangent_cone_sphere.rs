//! Tangent mates between a conical B-rep face and a spherical B-rep face:
//! `f = rho_c cos(theta) - u_c sin(theta)` (positive outside) equals
//! `side * r_s` (`+1` outside, `-1` inside; the current `f` sign picks the
//! family and `MATEFLIP` switches once). `MATE TANGENT` translates the second
//! component by the gradient `g = cos(theta) e - sin(theta) d`; the tangency
//! point `T = C - side r_s g` must stay on the positive nappe. Cone/edge stays
//! refused; two conical faces are solved by `mate_tangent_cone_pair.rs`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_cone_sphere_chunks/body_placement.rs");
include!("assembly_tangent_cone_sphere_chunks/sphere_cone.rs");
include!("assembly_tangent_cone_sphere_chunks/tangent_refuses.rs");
