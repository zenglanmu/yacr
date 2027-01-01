//! Entity-to-semantic-geometry dispatch, proxy-graphics replay and the shared
//! style-id/linetype/font lookups used while converting.
//!
//! Submodule of [`crate::entity`].

#![allow(unused_imports, unused_macros)]
use super::*;

#[allow(clippy::module_inception)]
mod convert;
mod mtext_unmodelled;
mod named_partial;
pub(crate) use mtext_unmodelled::{
    map_mtext_line_spacing, text_generation_flags, DEGENERATE_LINE_SPACING_FACTOR,
    MTEXT_UNMODELLED, TEXT_GENERATION_FLAG_REASON, UPSIDE_DOWN_TEXT_REASON,
};
