//! The three selection-based text commands (2026-11-07):
//! [`crate::CommandId::Torient`] (`TORIENT`), [`crate::CommandId::TCase`]
//! (`TCASE`) and [`crate::CommandId::Txt2MText`] (`TXT2MTXT`).
//!
//! All three read the **current session selection** at apply time
//! ([`SessionState::selection`]); there is no interactive "Select objects"
//! prompt (the declared divergence in [`crate::command_id::text_commands`]).
//! The bare selectors travel as [`CommandPayload::None`]; only the typed
//! argument form `TORIENT <angle>` carries an angle payload, and it is parsed by
//! `cad_ui_core::session`. `TORIENT Reverse` has a payload-only form
//! ([`CommandPayload::TorientReverse`]): the model can represent it exactly as a
//! 180° rotation, while a true mirror (negative scale) is not modelled and is
//! never faked.
//!
//! ## Shared rules
//!
//! * Every refusal happens before a transaction exists, so a refused command
//!   writes nothing: no revision bump, no `ChangeSet`, no undo entry.
//! * A successful rewrite is **one** transaction / one undo step, with the
//!   committed rows read back so the undo patch carries the exact stored value.
//! * An update keeps the entity id, layer, space, draw order and `type_key`;
//!   only the documented field changes.
//! * No change at all is a successful `*.unchanged` diagnostic and opens no
//!   transaction (never an empty undo entry).
//!
//! Text geometry is [`SemanticGeometry::Text`]; MTEXT is the same variant with
//! `object.type_key == "AcDbMText"` (the authority in
//! [`super::text_policy`]). MTEXT stores paragraph breaks as the raw `\P`
//! sequence, which the case transformer copies verbatim.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::TextCaseMode;
use cad_domain::MLeaderContentKind;

mod most_readable_limit;
mod torient;
pub(crate) use most_readable_limit::{
    apply_text_case, case_mode_name, is_parameterized_escape, kind_name, most_readable_rotation,
    not_reset, refusal, unchanged, TorientMode, MOST_READABLE_LIMIT,
};
