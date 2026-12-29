//! Symmetric mates between two linear references (mesh edges and/or
//! cylindrical face axes) across a planar symmetry face: the second line is
//! rotated to the nearer mirrored direction and translated perpendicular onto
//! the mirrored first line, free along the line. Every edge/axis combination
//! and an oblique plane are covered; settled re-solves and snapshot reopen are
//! no-ops at the fixed point; `MATEFLIP` and mixed, non-face, spherical-centre,
//! whole-component, wrong-count and moved-owner references refuse under
//! `assembly.mate.symmetric_reference` without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_symmetric_linear_chunks/line_cyl.rs");
include!("assembly_symmetric_linear_chunks/axis_symmetric.rs");
