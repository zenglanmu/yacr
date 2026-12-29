//! Symmetric mates between two spherical B-rep face centres across a planar
//! symmetry face: the second sphere's centre is translated onto the mirror of
//! the first centre (`reflect(a) = a - n * (2 * dot(a - p, n))`), so only the
//! second component translates and never rotates. A settled pair (the second
//! centre already at the mirror) writes nothing, repeated solves and snapshot
//! reopen re-solve as no-ops, `MATEFLIP` refuses the row
//! (`mateflip.unsupported_kind: symmetric`) without writing, and mixed
//! centre/linear/face pairs, a non-face symmetry reference, a symmetry plane
//! owned by the moved second component, wrong reference counts, a scalar and
//! viewer mode are refused by name without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_symmetric_center_chunks/body_placement.rs");
include!("assembly_symmetric_center_chunks/center_plane.rs");
