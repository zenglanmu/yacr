//! Tangent mates between a conical B-rep face and a planar B-rep face: a plane
//! is tangent to a cone along one ruling when it passes through the cone apex
//! and its normal makes `dot(normal, axis) = side * sin(half angle)` with the
//! cone axis. `MATE TANGENT` moves the second component (either selection
//! order): a second cone rotates about its apex and translates the apex onto
//! the plane, a second plane rotates about its anchor and translates through
//! the apex. `MATEFLIP` moves to the mirror tangent family and back; the
//! steady-state solver keeps the current family, the row survives reopen and
//! one mate is one undo record. A cone against an edge, and a cone with an
//! invalid half angle, are refused by name without writing; two valid cones are
//! solved in either order by the common tangent-plane family of
//! `mate_tangent_cone_pair.rs`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_cone_chunks/body_placement.rs");
include!("assembly_tangent_cone_chunks/plane_cone.rs");
include!("assembly_tangent_cone_chunks/cone_against.rs");
