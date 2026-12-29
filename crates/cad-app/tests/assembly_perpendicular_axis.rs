//! Perpendicular mates between cylindrical/conical B-rep face axes: only
//! rotation about the second anchor to the 90-degree direction closest to the
//! current second axis (or the opposite perpendicular after `MATEFLIP`), and
//! sphere-centre or mixed face/axis references are refused under
//! `assembly.mate.concentric_reference` without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_perpendicular_axis_chunks/sub_add.rs");
include!("assembly_perpendicular_axis_chunks/cylinder_axis.rs");
