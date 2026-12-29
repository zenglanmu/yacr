//! Concentric mates on conical B-rep faces: a cone contributes only its axis
//! (the reference-section anchor and unit direction, no radius), so two cones
//! or a cone and a cylinder become coaxial while the axial slide stays free,
//! flip reverses the axis, the row survives reopen, one mate is one undo
//! record, tangent accepts a conical face against a plane (covered by
//! `assembly_tangent_cone.rs`) and solves the cone/cone and cone/cylinder
//! pairs as well. Cone faces raise no new mate kind, field or snapshot minor.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_cone_concentric_chunks/conical_faces.rs");
include!("assembly_cone_concentric_chunks/flipped_conical.rs");
