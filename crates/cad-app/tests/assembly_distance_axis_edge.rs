//! Distance mates between a cylindrical/conical B-rep face axis and a linear
//! mesh edge: the second component is translated along the common perpendicular
//! of the two unit supporting lines (for parallel lines, along their
//! perpendicular separation) so the shortest line-to-line distance is the value
//! on the side the second reference is on. References keep their directions
//! (no rotation), segment endpoints do not bound the distance, and either
//! selection order translates the second component's body. `MATEFLIP` moves the
//! second component to the other side once and keeps the row's toggled flag;
//! the steady-state solver keeps the stored side on reopen and later solves. A
//! zero distance refuses `MATEFLIP`; collinear/coincident pairs (no unique
//! separation direction) and planar faces with non-parallel axes or edges (no
//! line-to-plane distance) are refused under `assembly.mate.distance_reference`
//! without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_axis_edge_chunks/body_placement.rs");
include!("assembly_distance_axis_edge_chunks/skew_axis.rs");
include!("assembly_distance_axis_edge_chunks/axis_edge.rs");
