//! Distance mates between two spherical B-rep face centres: each sphere
//! contributes its placement-mapped centre, so `MATE DISTANCE <value>`
//! translates the second component only, along the current centre-to-centre
//! line, until the centre distance is the value (coincident centres separate
//! along `+X` deterministically). There is no second side for a point-point
//! distance, so `MATEFLIP` refuses the row without writing. A settled pair is
//! a no-op and a saved row re-solves to the same distance on reopen. A
//! spherical centre with a cylindrical/conical axis or a linear mesh edge is a
//! line/centre distance (`assembly_distance_line_center.rs`).

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_center_chunks/sphere_centres.rs");
include!("assembly_distance_center_chunks/coincident_centres.rs");
