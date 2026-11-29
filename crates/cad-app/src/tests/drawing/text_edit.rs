//! TEXTEDIT contract tests (ADR 0020 amendment options A + B).
//!
//! Pins the write path the ADR mandates: re-read the addressed entity, replace
//! **only** its string through one `update_entity`, one transaction / one undo
//! step, preserving style/height/rotation/position/alignment. Every refusal is
//! named and writes nothing (no revision bump, no undo entry) — including a
//! target that is not a directly addressable `Text` and a stale ref.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_domain::{StyleId, TextAlignH, TextAlignV};

use cad_domain::{
    MLeaderContent, MLeaderLine, MLeaderPathType, MLeaderReserved, MLeaderRoot, MLeaderStyleValues,
    MLeaderText, MLeaderTextAngle, MultiLeaderGeometry, MultiLeaderParts, PlaneFrame,
};

mod content_less_leader;
mod rotation;
pub(crate) use content_less_leader::{
    content_less_leader, leader_state, mtext_converts_every_newline_form_to_paragraph_breaks,
    mtext_passes_every_other_control_code_through_verbatim,
    text_keeps_other_control_codes_verbatim, text_of,
    text_refuses_a_newline_draft_and_writes_nothing,
    textedit_on_a_multileader_writes_one_transaction_and_a_consistent_display,
    textedit_preserves_the_wrap_boundary, textedit_refuses_a_content_less_multileader_by_name,
};
pub(crate) use rotation::{
    mtext_app, stored_entity, stored_text, text_app, text_app_with, text_geometry,
    textedit_is_work_only, textedit_refuses_non_text_and_stale_targets_by_name_without_writing,
    textedit_replaces_only_the_string_in_one_transaction_and_one_undo_step,
    textedit_revalidates_the_target_at_apply_time, HEIGHT, ROTATION,
};
