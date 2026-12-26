//! The document-level parameter list session bridge (ADR-0043 P1).
//!
//! What must hold: the generic host-read request answers the same rows the
//! session entry does, statuses come from the active configuration, a suppressed
//! row keeps its base value, and no document is an empty answer.

#![allow(unused_imports, unused_macros)]
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::param::{
    Expr, ParamBindings, ParamConfig, ParamConfigTable, ParamKind, ParamRow, ParamSeq, ParamTable,
};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    TransactionId,
};

use super::super::*;
use super::test_support::*;
use crate::host_read::{HostReadAnswer, HostReadRequest};
use crate::param::{ParamListResponse, PARAM_LIST_KIND};

use cad_app::{CommandId, RefusalId};
use cad_domain::param::{BinaryOp, ParamConst};

use super::super::commands::{
    invalid_dash_parameters_argument_reason, parse_dash_parameters_argument, parse_expression,
    DashParametersOps, ParamTarget, ARGUMENT_SELECTORS, DASH_PARAMETERS_SELECTOR,
};

mod circle;
mod param_config_parent;
mod param_config_rederive;
mod param_config_suppress;
mod typed_parameter_writes_round_trip_through_the_se;
pub(crate) use circle::{
    a_session_with_no_document_answers_an_empty_list, circle, empty_session, names, param_database,
    param_session, parse_expression_builds_the_domain_tree_with_precedence, plain_param_session,
    the_configuration_management_grammar_parses_names_and_parents,
    the_configuration_management_grammar_refuses_missing_and_extra_operands,
    the_dash_parameters_grammar_parses_every_option, the_dash_parameters_grammar_refuses_by_name,
    the_generic_host_read_answers_the_same_parameter_list,
    the_parameter_manager_names_are_real_commands_or_chrome_only,
    the_request_kind_is_the_documented_spelling,
    the_session_lists_the_active_configuration_statuses,
    the_typed_config_line_switches_the_active_configuration_and_the_base_table,
    the_unknown_option_reason_lists_the_configuration_forms,
};
pub(crate) use param_config_parent::{
    the_configparent_grammar_parses_names_parents_and_bare_none,
    the_configparent_grammar_refuses_missing_extra_and_empty_operands,
    the_typed_configparent_builds_a_three_level_chain,
    the_typed_configparent_keeps_quoted_names_and_a_literal_none_configuration,
    the_typed_configparent_links_inherits_and_none_clears_the_parent,
    the_typed_configparent_refuses_unknown_names_self_references_and_cycles,
    the_unknown_option_reason_lists_the_configparent_form,
};
pub(crate) use param_config_rederive::{
    the_active_configuration_parent_chain_edits_rederive_immediately,
    the_active_configuration_rederives_immediately_on_configset_and_configunset,
    the_active_configuration_suppressed_binding_keeps_last_good_and_unsuppress_rederives,
};
pub(crate) use param_config_suppress::{
    configuration_suppression_wins_over_an_override_and_child_override_re_enables_it,
    the_configuration_suppression_grammar_parses_config_names_and_targets,
    the_configuration_suppression_grammar_refuses_missing_and_extra_operands,
    the_typed_configsuppress_and_configunsuppress_round_trip_and_project_suppression,
    the_typed_configsuppress_refuses_unknown_configurations_and_parameters,
    the_unknown_option_reason_lists_the_suppression_forms,
};
pub(crate) use typed_parameter_writes_round_trip_through_the_se::{
    the_bare_dash_parameters_report_is_admitted_and_read_only,
    typed_parameter_writes_refuse_by_name_and_change_nothing,
    typed_parameter_writes_round_trip_through_the_session,
};
