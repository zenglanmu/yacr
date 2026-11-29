//! The mechanical FeatureManager tree read (ADR-0053 mechanical stage).
//!
//! These contracts pin the projection, not a renderer: features come first in
//! evaluation order with the honest `schema_only` status (this build has the
//! schema half of ADR-0043 P2 only), bodies follow by entity id with `ready` /
//! `unavailable` reflecting the exact B-rep, and a host with no document answers
//! an explicit empty tree.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::{ConstraintRelation, SketchConstraint};
use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, FeatureDefinition,
    FeatureDefinitions, FeatureOperation, Layer,
};
use cad_domain::param::ParamBindings;
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId,
    ObjectId, Point3, Precision, Revision, SemanticGeometry, SpaceId,
};

mod a_suppressed_feature_hides_its_body_and_filters;
mod body_entity;
pub(crate) use a_suppressed_feature_hides_its_body_and_filters::{
    a_multi_body_rollback_marks_only_the_matching_targets,
    a_rollback_marker_marks_downstream_applied_rows,
    a_suppressed_feature_hides_its_body_and_filters_downstream_rows,
    weld_beads_project_with_leg_and_member_members, weld_symbols_project_as_their_own_rows,
    weldment_cut_list_projects_grouped_rows, weldment_end_caps_project_next_to_their_members,
    weldment_end_trims_project_as_their_own_rows, weldment_gussets_project_as_their_own_rows,
    weldment_members_project_as_their_own_folder_rows,
};
pub(crate) use body_entity::{
    a_model_space_line_set_projects_one_sketch_node,
    applied_feature_history_projects_before_schema_features_with_applied_status,
    assembly_components_and_mates_project_into_the_tree,
    bodies_follow_by_id_and_report_their_exactness, body_entity, circle_entity, feature,
    features_come_first_in_evaluation_order_and_are_schema_only, line_entity, no_document_core,
    no_document_is_an_explicit_empty_tree, tree_core,
};
