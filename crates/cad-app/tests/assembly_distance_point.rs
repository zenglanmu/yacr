//! Distance mates between a planar face and a spherical face centre: the
//! signed centre-to-plane distance is the value on the side the centre is
//! currently on, and only the second reference's component translates along
//! the plane normal (no rotation). The formula mirrors the plane/sphere
//! `MATE TANGENT` delta with the value in place of the radius.
//! `MATEFLIP` moves the pair to the opposite side once and keeps the row's
//! toggled flag; the steady-state solver keeps the stored side on reopen and
//! on later solves. A zero distance puts the centre on the plane and refuses
//! `MATEFLIP` without writing. A spherical centre with a cylindrical/conical
//! axis or a linear mesh edge is a line/centre distance
//! (`assembly_distance_line_center.rs`); a planar face with a parallel axis is
//! a face/axis distance (`assembly_distance_face_axis.rs`); two spherical
//! centres are a centre/centre distance (`assembly_distance_center.rs`).

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_point_chunks/body_placement.rs");
include!("assembly_distance_point_chunks/plane_sphere.rs");
