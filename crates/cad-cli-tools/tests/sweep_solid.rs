//! `SWEEP` through the real `solidcore` modeler: a rectangle along a straight
//! path becomes an exact solid; a bent path is refused and points at FOLLOWME.
//!
//! Linux x86-64 contract only (no GPU/window/carrier); other platforms are NOT
//! VERIFIED.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh, ObjectId, Point3,
    Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};
include!("sweep_solid_chunks/rectangle_swept.rs");
include!("sweep_solid_chunks/planar_face.rs");
