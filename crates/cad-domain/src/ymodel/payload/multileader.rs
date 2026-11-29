//! The `cad:MultiLeader` payload (ADR-0037 D8).
//!
//! A multileader stores its resolved style snapshot, style name, raw override
//! mask, annotation content (none / block / text / tolerance), the text record,
//! the leader roots and lines, the verbatim `reserved` bag, the plane frame
//! **and the derived display geometry**.
//!
//! Phase 1 persists `display` verbatim: every other write path rebuilds it, and
//! `new` additionally rejects definitions it cannot draw. Restoring through
//! either would replace stored display data on the first save (ADR-0037 D8) and
//! could reject a legacy row, so the reader calls
//! `MultiLeaderGeometry::from_persisted`, which takes every field as stored.

#![allow(unused_imports, unused_macros)]
use serde_json::{Map, Value};

use super::{fields, id_ref_value, object, PayloadError};
use crate::ymodel::id::IdKind;
use crate::ymodel::json::{self, ObjectReader};
use crate::{
    BlockId, MLeaderBackground, MLeaderBlockContent, MLeaderBreak, MLeaderColor, MLeaderColumns,
    MLeaderContent, MLeaderLine, MLeaderLineBreak, MLeaderLineExtras, MLeaderPathType,
    MLeaderReserved, MLeaderRoot, MLeaderRootExtras, MLeaderStyleValues, MLeaderText,
    MLeaderTextAngle, MLeaderToleranceContent, MultiLeaderGeometry, PlaneFrame, SemanticGeometry,
    StyleId,
};

// ---------------------------------------------------------------------------
// The entity.
// ---------------------------------------------------------------------------

mod encode_multileader;
mod encode_root_extras;
pub(crate) use encode_multileader::{
    decode_content, decode_line, decode_multileader, decode_path_type, decode_reserved,
    decode_root, decode_style, decode_text, decode_text_angle, encode_content, encode_line,
    encode_multileader, encode_path_type, encode_reserved, encode_root, encode_style, encode_text,
    encode_text_angle,
};
pub(crate) use encode_root_extras::{
    decode_background, decode_break, decode_breaks, decode_color, decode_columns,
    decode_line_break, decode_line_extras, decode_plane, decode_root_extras, encode_background,
    encode_break, encode_color, encode_columns, encode_line_break, encode_line_extras,
    encode_plane, encode_root_extras,
};
