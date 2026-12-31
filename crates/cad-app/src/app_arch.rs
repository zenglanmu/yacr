//! The architecture module's element commands (BIM application domain).
//!
//! `WALL` is the only command here that needs the exact-solid kernel: it
//! extrudes one straight footprint into a real `AcDb3dSolid` body. `LEVEL`,
//! `GRID` and `ROOM` are datum/annotation elements built from ordinary entities
//! (a datum line, a grid line and its bubble text, a closed room boundary and its
//! area label), so those three work on every carrier that can draw. Every
//! element carries its BIM identity (category + property sets) in the same
//! revision and the same undo step as its geometry; see
//! [`cad_db::DrawingDatabase::apply_entity_changes_with_bim`].
//!
//! # Honest limits
//!
//! * A wall is a **straight** extrusion along `+Z` from `z = 0`. Curved walls,
//!   joins and level attachment are not modelled: the psets record the values
//!   the command actually used.
//! * A carrier without a solid modeler refuses `WALL` with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * The BIM identity is `evidence: declared` because the command itself
//!   declares these values; it is not an imported IFC/Revit claim, and the
//!   source connector is `native`.
//! * Areas and lengths are drawing units (the document's unit context owns the
//!   display conversion), never silently relabelled as metres.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{
    BimElement, BimEvidence, BimPatch, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity,
};
use cad_domain::{BrepCurve, EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, SolidOperation, SolidOutcome, SolidProduct, SolidRequest, MAX_EXTRUDE_DISTANCE,
};

mod annotation_lines;
mod area_tag;
pub(crate) mod assembly;
mod assembly_view;
mod bolts;
mod building_pad;
mod by_face;
mod circulation;
mod color_fill_legend;
mod color_scheme;
mod copy_monitor;
mod curtain_by_face;
mod curtaingrid;
mod datum_points;
mod design_options;
mod equipment;
pub mod family_type_edit;
pub(crate) mod family_type_manage;
mod fitting;
mod footing;
mod foundation;
mod framing;
mod global_parameters;
mod keynote;
mod keynote_key;
mod keynote_leader;
mod legend_object;
mod legend_refresh;
mod level_edit;
mod link_ifc;
mod link_revit;
mod load_family_geom;
mod mass;
mod material_tag;
mod material_takeoff;
mod mep;
mod mullion;
mod opening;
mod opening_free;
mod opening_profile;
mod opening_profile_slab;
mod opening_slab;
mod phasing;
mod plate;
mod precast;
mod precast_connections;
mod project_info;
mod railing;
mod rebar;
mod rebar_cover;
mod region;
mod room_tag;
mod schedule_object;
mod schedule_refresh;
mod scope_box;
mod section_box;
pub mod set_type;
mod site_split;
mod slab;
mod spot_coordinate;
mod spot_elevation;
mod steel_automation;
mod steel_connection;
mod steel_modifiers;
mod systems;
mod tag;
mod toposurface;
mod translate;
mod view_filters;
mod view_templates;
mod welds;
mod work_plane;
mod worksharing;
include!("native_connector.rs");

pub(crate) use equipment::EquipmentKind;

impl Application {}
include!("insert_bim.rs");
include!("build_grid.rs");
include!("wall_footprint.rs");
