//! `MATEFLIP` on tangent mates: a cylinder/plane tangent moves to the opposite
//! side of the plane at distance = radius (either selection order, axis stays
//! parallel, in-plane/axial slides stay free), two cylinders switch between
//! external `r1 + r2` and internal `|r1 - r2|` tangency on the same radial
//! side, the flipped flag persists and re-solves after reopen, undo restores
//! the geometry but keeps the session flag, and a tangent with no flipped
//! solution (a cone first against a cylinder second, equal-radius cylinders,
//! unresolvable or non-tangent references) is refused before any write; two
//! conical faces and a cylinder/cone pair (cylinder first) flip to a second
//! steady tangent-plane family.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMate, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_tangent_flip_chunks/add_sub.rs");
include!("assembly_tangent_flip_chunks/plane_cylinder.rs");
include!("assembly_tangent_flip_chunks/cylinder_against.rs");
