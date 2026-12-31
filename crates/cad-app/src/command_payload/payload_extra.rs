//! Payload structs split out of `command_payload.rs` to keep that file inside the
//! code-size limit. The enum still owns the variants; this module owns the data.

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult, LayerId, Point3, SelectionRef};

use super::xplode::XPlodeSettings;
use crate::grips::GripId;

mod arch;
mod assembly;
pub use assembly::{AssemblyDeleteInput, AssemblyInput, AssemblyRenameInput};
mod assembly_view;
pub use assembly_view::AssemblyViewInput;
mod mullion;
pub use mullion::MullionInput;
mod mullion_h;
pub use mullion_h::MullionHInput;
mod component_pattern;
mod curtaingrid;
pub use curtaingrid::CurtainGridInput;
mod family_type;
pub use family_type::FamilyTypeInput;
mod dash_layer;
mod datum_axis;
mod datum_plane;
mod design_center_insert;
mod design_table_import;
mod dim_arc_jog;
mod dimension_batch;
mod display_payload;
mod draft_check;
mod draw3;
mod edge_color_payload;
mod explode;
mod feature_order;
mod geographiclocation;
mod hatch_edit_payload;
mod hole;
mod image;
mod leader;
mod link_ifc;
mod link_revit;
mod load_family;
mod load_family_geom;
mod mirror_component;
mod paper_table;
mod param;
mod project_info;
pub use project_info::ProjectInfoInput;
mod point_cloud;
mod qdim_payload;
mod revision;
mod scene_payload;
mod section_payload;
mod sheet_format;
mod splinedit;
mod table;
mod text3d_payload;
mod ucs;
mod view_payload;
mod walk_payload;
mod wblock;
mod xclip;
mod xref_runtime;

pub use arch::*;
pub use component_pattern::*;
pub use dash_layer::*;
pub use datum_axis::*;
pub use datum_plane::*;
pub use design_center_insert::*;
pub use design_table_import::*;
pub use dim_arc_jog::{DimArcCommand, DimJoggedCommand};
pub use dimension_batch::*;
pub use display_payload::*;
pub use draft_check::*;
pub use draw3::*;
pub use edge_color_payload::*;
pub use explode::*;
pub use feature_order::*;
pub use geographiclocation::*;
pub use hatch_edit_payload::*;
pub use hole::*;
pub use image::*;
pub use leader::*;
pub use link_ifc::*;
pub use link_revit::*;
pub use load_family::*;
pub use load_family_geom::*;
pub use mirror_component::*;
pub use paper_table::*;
pub use param::*;
pub use point_cloud::*;
pub use qdim_payload::*;
pub use revision::*;
pub use scene_payload::*;
pub use section_payload::*;
pub use sheet_format::*;
pub use splinedit::*;
pub use table::*;
pub use text3d_payload::*;
pub use ucs::{PlanCommand, UcsCommand, UcsIconCommand};
pub use view_payload::*;
pub use walk_payload::*;
pub use wblock::*;
pub use xclip::*;
pub use xref_runtime::*;

mod utility;
pub use utility::*;

/// The typed construction inputs of the seven 3D primitive commands.
mod solid;
pub use solid::*;

mod dimension_kind;
pub use dimension_kind::SketchDimensionKind;

mod entity_property_write;
mod offset_mode;
mod validate_predicate;
pub use entity_property_write::{
    ChangePropertiesRequest, EntityPropertyWrite, FilterExpression, FilterLogic, FilterRequest,
    JoinMode, JoinOptions, PeditEditCommand, PeditEditOption, PeditOption, PeditVertexAction,
    PeditVertexCommand, QSelectRequest, SelectionApply, SelectionOperator, SelectionPredicate,
    SelectionProperty, SelectionScope, SelectionToolPayload,
};
pub use offset_mode::{
    AnnotationBatchPayload, DimensionChainCommand, GripStretchCommand, GroupCommand,
    GroupEditCommand, HatchOriginCommand, LayerStateCommand, LinetypeCommand, MatchPropSettings,
    MirrorOptions, MocoroCommand, NamedObjectKind, OffsetGapType, OffsetLayer, OffsetMode,
    OffsetOptions, OrdinateAxis, OrdinateDimensionCommand, PurgeTarget, RenameCommand,
    SelectSimilarSettings, SetByLayerSettings, TextFitCommand, VPointInput,
};
pub use validate_predicate::{
    validate_expression, validate_predicate, AssemblyInsertComponent, ReplaceComponentInput,
    StretchPolygonCommand,
};
