//! Distance mates between a planar B-rep face and a parallel cylindrical or
//! conical face axis: the axis anchor's signed distance to the plane along the
//! plane normal is the value on the side the axis is currently on, and only
//! the second reference's component translates along the plane normal (no
//! rotation). An axis not parallel to the plane has no single axis-to-plane
//! distance and is refused under `assembly.mate.distance_reference`.
//! `MATEFLIP` moves the pair to the opposite side once and keeps the row's
//! toggled flag; the steady-state solver keeps the stored side on reopen and
//! on later solves. A zero distance puts the axis on the plane and refuses
//! `MATEFLIP` without writing. Planar-face/sphere-centre, sphere-centre/
//! sphere-centre and axis-or-edge/sphere-centre distances are covered in
//! `assembly_distance_point.rs`, `assembly_distance_center.rs` and
//! `assembly_distance_line_center.rs`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_face_axis_chunks/body_placement.rs");
include!("assembly_distance_face_axis_chunks/plane_axis.rs");
