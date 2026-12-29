//! Parallel mates between cylindrical/conical B-rep face axes: only rotation
//! about the second anchor (same direction, or negated after `MATEFLIP`), and
//! sphere-centre or planar-face/axis/edge mixed references are refused under
//! `assembly.mate.parallel_reference` without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_parallel_axis_chunks/sub_add.rs");
include!("assembly_parallel_axis_chunks/cylinder_axis.rs");
