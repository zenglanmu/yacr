//! Payload round-trip and field-completeness tests (ADR-0037 D8, D10).
//!
//! Two contracts are asserted here:
//!
//! 1. **The fixed point.** For every one of the 22 semantic geometry variants,
//!    `encode → JSON text → parse → decode → encode` produces an equal JSON
//!    value. That is the L1 round-trip at the payload level: a decoded payload
//!    re-encodes to the same bytes, including the derived display caches Phase 1
//!    stores verbatim.
//! 2. **The descriptor is the field set.** The encoded object's keys (minus
//!    `class`) equal the class's descriptor fields exactly, so a field added to
//!    the codec without the registry (or the reverse) fails.
//!
//! The samples live in [`samples`] (split out for the code-size ceiling); they
//! are built through the restore constructors wherever the validating
//! constructors would refuse synthetic data.

#![allow(unused_imports, unused_macros)]
mod samples;

use std::collections::BTreeSet;

use serde_json::Value;

use super::{decode, encode, id_ref_value};
use crate::dimension::DisplaySource;
use crate::ymodel::descriptor::{by_type_key, ClassDescriptor};
use crate::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DimensionDefinition,
    DimensionGeometry, DimensionKind, DimensionPoints, HatchFill, HatchGeometry, HatchPattern,
    HatchPatternLine, HatchPatternType, HatchPlane, HatchStyle, ImageAdjust, MLeaderContent,
    MLeaderToleranceContent, Mesh, MultiLeaderGeometry, Point3, Precision, SemanticGeometry,
    TextAlignH, Transform3,
};
use samples::*;

mod a_hand_written_minor_three_mesh_payload_decodes;
mod attribute_multiline;
mod attribute_text_generation;
mod dimension_assoc;
mod dimension_jog_break;
mod dimension_text_format;
mod hatch_assoc;
mod table_cell_format;
mod texture_key;
pub(crate) use a_hand_written_minor_three_mesh_payload_decodes::{
    a_hand_written_minor_three_mesh_payload_decodes_with_no_pbr,
    a_non_finite_stored_measurement_is_persisted_verbatim,
    a_pbr_object_with_an_unknown_field_is_refused, byte_payloads_are_lowercase_hex_only,
    id_refs_must_belong_to_the_declared_family, non_finite_scalars_use_the_escape_inside_a_payload,
    only_the_three_texture_fields_may_be_absent, table_display_appearance_must_match_geometry_len,
    text_mirror_flag_is_omitted_when_false_and_round_trips_when_true,
    uv_texture_and_pbr_round_trip_through_the_payload,
};
pub(crate) use texture_key::{
    a_mesh_without_uvs_texture_or_pbr_decodes_to_the_bare_state,
    all_twenty_two_variants_are_a_payload_fixed_point, assert_keys_match, assert_round_trips,
    insert_attributes_round_trip_and_absent_means_empty, missing_and_extra_fields_are_refused,
    mleader_with_content, nested_alternatives_round_trip, origin, p, samples,
    unknown_class_is_refused, z_axis, TEXTURE_KEY,
};
