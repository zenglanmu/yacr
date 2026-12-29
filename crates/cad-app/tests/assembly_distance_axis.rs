//! Distance mates between cylindrical/conical B-rep face axes: the second
//! component is translated along the common perpendicular of the two unit axes
//! (for parallel axes, along their perpendicular separation) so the shortest
//! axis-to-axis distance is the value on the side the second axis is on. The
//! axes keep their directions (no rotation). `MATEFLIP` moves the second
//! component to the other side once and keeps the row's toggled flag; the
//! steady-state solver keeps the stored side on reopen and on later solves. A
//! zero distance has no side and refuses `MATEFLIP`; parallel axes that share a
//! line have no unique separation direction and are refused without writing.
//! An axis and a spherical centre are a line/centre distance
//! (`assembly_distance_line_center.rs`); a planar face with a parallel axis is
//! a face/axis distance (`assembly_distance_face_axis.rs`); an axis and a
//! linear mesh edge are an axis/edge distance (`assembly_distance_axis_edge.rs`);
//! two spherical centres are a centre/centre distance
//! (`assembly_distance_center.rs`).

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_axis_chunks/body_placement.rs");
include!("assembly_distance_axis_chunks/parallel_cylinder.rs");
include!("assembly_distance_axis_chunks/flipped_axis.rs");
