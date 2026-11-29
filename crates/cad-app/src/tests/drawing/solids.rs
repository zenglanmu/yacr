//! ADR-0036 phase C1: the seven primitive commands create exact solid bodies.
//!
//! The contracts here use a **fake** [`SolidModeler`]: a hand-built planar
//! unit-box `BrepData` (six plane faces with `Line` loops, outward wound) so the
//! real `cad-kernel-adapter` tessellator produces a closed facet set. The kernel
//! itself is not linked into `cad-app`; the real modeler is exercised by
//! `cad-kernel-solidcore`'s own tests and by the `cad-cli-tools` integration
//! contract (`tests/solid_command.rs`).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, PrimitiveKind, PrimitiveSpec, SolidModeler,
    SolidOperation, SolidOutcome, SolidProduct, SolidRequest, SolidResult, SolidTessellator,
    SolidUnsupportedReason, TessellationMesh, TessellationOutcome, TessellationRequest,
    TessellationResult,
};
use std::sync::{Arc, Mutex};

// The typed option constructions (`Cube`/`Center`/`Length`, `Diameter`, `2P`,
// `Top radius`) and the `ELEV` plan rule; split out to stay inside the
// code-size gate.
mod options;
// `PYRAMID`'s typed regular n-gon base and its `Top radius` truncation.
mod pyramid;

// ---- the fake modeler -----------------------------------------------------

mod an_unsupported_modeler_answer_is_a_stable_refusa;
mod answer;
mod registration;
pub(crate) use an_unsupported_modeler_answer_is_a_stable_refusa::{
    a_failed_kernel_answer_is_a_stable_refusal_with_no_commit,
    an_unsupported_modeler_answer_is_a_stable_refusal_with_no_commit,
    box_takes_opposite_corners_and_normalises_to_the_min_corner,
    cone_refuses_equal_radii_and_points_at_cylinder,
    cone_takes_a_frustum_top_radius_from_the_top_point,
    elev_never_translates_an_explicitly_placed_solid, nurbs_top_box,
    primitive_kind_tags_are_stable, primitives_with_a_non_positive_height_or_radius_are_refused,
    pyramid_refuses_a_non_coplanar_base, pyramid_rejects_a_rectangular_base_and_an_off_centre_apex,
    the_seven_primitives_map_their_points_onto_the_seam_specs,
    torus_rejects_a_minor_radius_that_is_not_smaller_than_the_major,
    wedge_normalises_reversed_base_corners_to_the_same_body, wedge_refuses_a_non_coplanar_base,
    wedge_spec, StubTessellator,
};
pub(crate) use answer::{
    a_carrier_without_a_modeler_refuses_by_name_and_writes_nothing,
    a_wrong_point_count_or_zero_extent_is_invalid_input_and_writes_nothing,
    an_untessellatable_body_reports_the_structured_tessellation_reason, app_with_modeler,
    box_creates_one_exact_solid_body_with_display_and_one_undo_step, entity_count, invalid_input,
    mirror_entities_copies_a_solid_body_across_a_vertical_plane, p, plane_face, solid_command,
    unit, unit_box, unsupported_surface_body, vcross, vlen, vsub, Answer, FakeModeler,
};
pub(crate) use registration::solid_body_uses_the_injected_mesher_and_keeps_the_neutral_refusal_without_one;
