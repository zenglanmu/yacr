//! MULTILEADER path, arrowhead, dogleg and annotation-content synthesis.
//!
//! Submodule of [`crate::dimension`].
//!
//! The entity migrates into the first-class [`SemanticGeometry::MultiLeader`]
//! variant for **every** content kind: MText (`172 = 2`), content-less
//! (`172 = 0`), block (`172 = 1`) and tolerance (`172 = 3`). The variant's
//! owner-derived display lives in `cad-domain`'s `multileader` modules, and this
//! module only maps the source record onto the domain definition — it synthesises
//! no display geometry of its own.
//!
//! ## Declared dependency limit (tolerance content)
//!
//! acadrust 0.6.8's DXF reader maps entity `172 = 3` (tolerance) to
//! `LeaderContentType::None` (its `read_multileader` matches only `1` and `2`,
//! although the same crate's `LeaderContentType::from(i16)` knows `3`). The
//! tolerance kind is therefore resolved from the **style** record (`170 = 3`,
//! which that reader does map) plus the `CONTEXT_DATA` text payload: a leader
//! whose entity kind reads as "none", whose style declares tolerance and which
//! carries a non-empty text string is a tolerance leader. That is the only
//! encoding DXF has (there is no separate tolerance payload — the frame string
//! lives in the text fields), and it is what this build itself writes, so a
//! created tolerance leader reloads as a tolerance leader.
//!
//! Residual: a **vendor** file whose entity says `172 = 3` while its
//! `MLEADERSTYLE 170` says MText is indistinguishable from `172 = 0` after the
//! reader collapses both to "none"; it is imported as text/none content and the
//! frame markup only survives inside the string. That loss is upstream, not a
//! property of this mapping.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::mleader_style::domain_text_angle;
use acadrust::entities::{
    MultiLeaderPathType as AcadPathType, MultiLeaderPropertyOverrideFlags, TextAttachmentPointType,
    TextAttachmentType,
};

mod entity_content_kind;
mod multileader_semantics;
pub(crate) use entity_content_kind::{
    background_params, column_params, custom_arrowhead_reasons, domain_breaks, domain_color,
    domain_path_type, entity_content_kind, handle_value, style_content_kind, style_object,
    CUSTOM_ARROWHEAD_REASON,
};
