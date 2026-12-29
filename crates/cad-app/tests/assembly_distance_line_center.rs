//! Distance mates between a linear reference (a cylindrical/conical B-rep face
//! axis or a linear mesh edge) and a spherical B-rep face centre: the
//! perpendicular point-to-supporting-line distance is the value, only the
//! second reference's component translates, and `MATEFLIP` targets the other
//! side of the line once. A centre on the line uses the deterministic
//! perpendicular (`cross(d, X)`, or `cross(d, Y)` when `d` is nearly parallel
//! to X); a `+Z` axis yields `+Y` and a `+X` edge yields `+Z`. A zero value
//! puts the centre on the line and refuses `MATEFLIP` without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_line_center_chunks/body_placement.rs");
include!("assembly_distance_line_center_chunks/center_axis.rs");
