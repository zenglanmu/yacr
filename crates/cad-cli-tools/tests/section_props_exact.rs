//! `SECTIONPROPS` exact-integration cases: arc-bounded hatch loops, bulged
//! polylines, sampled ellipses, splines and rational splines.

mod common;

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, HatchFill, HatchGeometry, HatchPatternType, HatchPlane, HatchStyle,
    InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef, SemanticGeometry, SpaceId,
};
use common::section_props_helpers::*;
include!("section_props_exact_chunks/section_props.rs");
include!("section_props_exact_chunks/section_props_integrates.rs");
