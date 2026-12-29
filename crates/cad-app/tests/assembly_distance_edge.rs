//! Distance mates between two linear mesh edges: the second component is
//! translated along the common perpendicular of the two unit edge directions
//! (for parallel edges, along their perpendicular separation) so the shortest
//! supporting-line distance is the value on the side the second edge is on.
//! Edges keep their directions (no rotation) and the segment endpoints do not
//! bound the distance — the references are infinite supporting lines, so a
//! skew pair uses the common perpendicular and a parallel pair uses their
//! perpendicular separation. `MATEFLIP` moves the second component to the other
//! side once and keeps the row's toggled flag; the steady-state solver keeps
//! the stored side on reopen and on later solves. A zero distance has no other
//! side and refuses `MATEFLIP`; collinear/coincident edges have no unique
//! separation direction and are refused without writing. A linear mesh edge
//! and a spherical centre are a line/centre distance
//! (`assembly_distance_line_center.rs`); a planar face and a parallel linear
//! edge are a face/edge distance (`assembly_distance_face_edge.rs`); an axis
//! and an edge are an axis/edge distance (`assembly_distance_axis_edge.rs`);
//! a planar face and a non-parallel edge and the other mixed combinations
//! stay refused under `assembly.mate.distance_reference`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_edge_chunks/parallel_edges.rs");
include!("assembly_distance_edge_chunks/skew_edges.rs");
