//! Angle mates between cylindrical/conical B-rep face axes: rotate the second
//! component about its axis anchor to the requested angle from the first axis,
//! keeping the side the second axis is currently on (or mirroring to the other
//! side once after `MATEFLIP`). Sphere-centre or mixed face/axis references are
//! refused under `assembly.mate.concentric_reference` without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_angle_axis_chunks/sub_add.rs");
include!("assembly_angle_axis_chunks/cylinder_axis.rs");
