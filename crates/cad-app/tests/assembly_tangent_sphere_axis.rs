//! Tangent mates between a spherical B-rep face and a cylindrical B-rep face:
//! the sphere contributes its placement-mapped centre and scaled radius and the
//! cylinder its placement-mapped axis, unit direction and scaled radius, so
//! `MATE TANGENT` translates the second component along the radial direction
//! from the axis to the sphere centre until the centre-to-axis distance is
//! `r_sphere + r_cylinder` (`2 + 3 = 5` here), keeping the current radial side,
//! the axis direction and the axial position free, with no rotation (either
//! selection order). A sphere centre on the axis uses the deterministic
//! perpendicular (`+Y` for a `+Z` axis). `MATEFLIP` has no other side for a
//! sphere/cylinder tangent and refuses without writing; the steady-state solver
//! keeps the current side, so a saved row survives reopen at the radius sum.
//! Sphere–edge tangent pairs are still refused by name without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_sphere_axis_chunks/body_placement.rs");
include!("assembly_tangent_sphere_axis_chunks/sphere_cylinder.rs");
