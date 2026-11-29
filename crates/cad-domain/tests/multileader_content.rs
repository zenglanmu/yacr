//! MULTILEADER **content kinds**: block content and tolerance content are
//! stored, derived into display primitives and refused by name when their
//! payload cannot be drawn.
//!
//! These tests pin the domain half of the feature: the creation rule, the stored
//! payload, and the display derivation each kind produces (the DXF half lives in
//! `cad-connector-acadrust` and the typed command in `cad-app`).

#![allow(unused_imports, unused_macros)]
use cad_domain::{
    BlockId, CadError, MLeaderBlockContent, MLeaderContent, MLeaderContentKind,
    MLeaderCreateContent, MLeaderLine, MLeaderPathType, MLeaderReserved, MLeaderRoot,
    MLeaderStyleValues, MLeaderText, MLeaderTextAngle, MLeaderToleranceContent,
    MultiLeaderGeometry, MultiLeaderParts, PlaneFrame, Point3, SemanticGeometry, StyleId,
};

#[path = "multileader_content/multileader_content_a_rigid_transform_moves_the_block_and_tolera.rs"]
mod multileader_content_a_rigid_transform_moves_the_block_and_tolera;
#[path = "multileader_content/multileader_content_an_unresolved_block_content_keeps_the_kind_a.rs"]
mod multileader_content_an_unresolved_block_content_keeps_the_kind_a;
#[path = "multileader_content/multileader_content_point.rs"]
mod multileader_content_point;
pub(crate) use multileader_content_a_rigid_transform_moves_the_block_and_tolera::a_rigid_transform_moves_the_block_and_tolerance_content;
pub(crate) use multileader_content_an_unresolved_block_content_keeps_the_kind_a::{
    a_tolerance_frame_without_any_compartment_draws_nothing_and_says_so,
    an_unresolved_block_content_keeps_the_kind_and_reports_the_loss,
    block_content_refuses_a_non_finite_or_collapsing_scale,
    mtext_and_content_less_creation_are_unchanged_by_the_content_channel,
    tolerance_content_refuses_an_empty_frame_and_a_non_finite_height,
    tolerance_content_stores_the_frame_and_draws_border_dividers_and_cells,
};
pub(crate) use multileader_content_point::{
    a_non_zero_base_point_lands_on_the_content_point,
    a_zero_base_point_placement_is_the_identity_base_factor,
    an_imported_block_without_a_base_point_draws_nothing_and_says_so,
    block_content_stores_its_identity_and_draws_one_block_instance,
    block_content_without_a_base_point_is_refused_by_name, block_insert, created, created_result,
    origin, point, style, the_block_placement_composes_rotation_and_scale_before_the_base_offset,
    the_four_content_kinds_use_the_dxf_codes,
};
