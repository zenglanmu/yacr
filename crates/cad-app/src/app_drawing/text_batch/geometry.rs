//! `TCIRCLE` (estimated-bounds boundary), `TEXTMASK` (offset grouped wipeout)
//! and `TEXTUNMASK` (group-aware mask deletion).

#![allow(unused_imports, unused_macros)]
use super::shared::*;
use super::*;
use crate::command_payload::{TCircleSizeMode, TextMaskKind, TextMaskOptions, UtilityPayload};

mod text_mask;
mod text_unmask;
mod textmask_group_prefix;
pub(crate) use text_unmask::mask_lies_within_any;
pub(crate) use textmask_group_prefix::{
    allocate_textmask_names, textmask_groups_for, TEXTMASK_GROUP_PREFIX,
};
