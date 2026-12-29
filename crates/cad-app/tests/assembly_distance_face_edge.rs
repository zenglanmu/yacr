//! Distance mates between a planar B-rep face and a parallel linear mesh edge:
//! the edge anchor's signed distance to the plane along the plane normal is
//! the value on the side the edge is currently on, and only the second
//! reference's component translates along the plane normal (no rotation). An
//! edge not parallel to the plane has no single edge-to-plane distance and is
//! refused under `assembly.mate.distance_reference`. `MATEFLIP` moves the pair
//! to the opposite side once and keeps the row's toggled flag; the
//! steady-state solver keeps the stored side on reopen and on later solves. A
//! zero distance puts the edge on the plane and refuses `MATEFLIP` without
//! writing. Planar-face/parallel-axis, planar-face/sphere-centre and
//! edge/edge distances are covered in `assembly_distance_face_axis.rs`,
//! `assembly_distance_point.rs` and `assembly_distance_edge.rs`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_face_edge_chunks/plane_edge.rs");
include!("assembly_distance_face_edge_chunks/plane_edge_distance.rs");
