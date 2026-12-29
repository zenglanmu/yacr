//! Symmetric mates: two planar B-rep faces mirrored across a third planar
//! B-rep face.
//!
//! The second (moved) face lands on the mirror of the first face across the
//! symmetry plane (anchor and normal mirrored); re-solving is a no-op and
//! de-duplicates, the symmetry plane may live on the first component or on a
//! third body, sliding the first face in its own plane carries the mirrored
//! face with it, rotating the moved face about its mirrored normal is not
//! constrained, the row survives snapshot reopen and re-solves, and the
//! command refuses two references, whole components/bodies, mixed face/linear
//! (cylindrical axis or mesh edge) references, a symmetry plane owned by the
//! moved second component, a scalar, `MATEFLIP` and viewer mode. (Two linear
//! references against a symmetry plane are covered by
//! `assembly_symmetric_linear.rs`; two spherical centres against a symmetry
//! plane are covered by `assembly_symmetric_center.rs`.)

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_symmetric_mate_chunks/add_sub.rs");
include!("assembly_symmetric_mate_chunks/symmetric_mate.rs");
