//! MULTILEADER annotation **content**: the kind (DXF entity `172`) and the
//! payload each kind carries (block content, tolerance frame).
//!
//! Split out of `multileader.rs` for the code-size gate. There is exactly **one**
//! display derivation for every kind: [`MultiLeaderGeometry::build_display`]
//! calls [`MLeaderContent::display`], and nothing else synthesises a
//! multileader's content geometry.
//!
//! ## What each kind carries
//!
//! | kind | DXF entity `172` | stored payload | DXF payload groups |
//! |---|---|---|---|
//! | [`MLeaderContentKind::None`] | `0` | none | — |
//! | [`MLeaderContentKind::Block`] | `1` | [`MLeaderBlockContent`] | `CONTEXT_DATA 341` (block handle), `14`/`15`/`16` (normal/location/scale), `46` (rotation), `177` (connection); entity `344`, `10`, `43`, `176` |
//! | [`MLeaderContentKind::Text`] | `2` | [`MLeaderText`](crate::MLeaderText) | `CONTEXT_DATA 304`/`12`/`41`/`42` |
//! | [`MLeaderContentKind::Tolerance`] | `3` | [`MLeaderToleranceContent`] | `CONTEXT_DATA 304` (the `\|`-separated frame string), `12`, `41` (cell height) |
//!
//! The MText string and the tolerance string share the `CONTEXT_DATA` text
//! fields: DXF has no separate tolerance payload (the ezdxf group layout and
//! acadrust 0.6.8's `MultiLeaderAnnotContext` both carry exactly one
//! `text_string`/`text_height` pair), so the tolerance kind is
//! `content_type = 3` **plus** the text fields.
//!
//! ## Declared limits
//!
//! * **Block content** draws through the ordinary block-instance path
//!   ([`SemanticGeometry::Insert`]); the block's base point is placed at the
//!   content point, exactly like a block reference, so the provider expands the
//!   one definition it already has. A content block whose handle does not resolve
//!   to a known definition keeps the kind (and is reported by the display)
//!   instead of being silently dropped.
//! * **Tolerance content** draws the same feature-control frame the `TOLERANCE`
//!   command builds ([`tolerance_frame_geometries`] is their one shared rule):
//!   one closed border polyline, one divider line per compartment boundary and
//!   one `TEXT` per compartment. AutoCAD's anchor for a tolerance frame attached
//!   to a leader is **unverified against a vendor file**; this build puts the
//!   frame's lower-left corner on the stored content point (the `TOLERANCE`
//!   command's own convention).
//! * `CONTEXT_DATA 47` (the block-content transform matrix), `14` (block content
//!   normal), `93` (block colour) and the block-attribute records have no model
//!   home here; the importer names the attribute loss and the general
//!   colour/property deviation covers the rest.

#![allow(unused_imports, unused_macros)]
use crate::dimension_synthesis::is_finite_point;
use crate::{
    BlockId, CadError, CadResult, Point3, SemanticGeometry, StyleId, TextAlignH, TextAlignV,
    Transform3,
};

// ---------------------------------------------------------------------------
// The kind.
// ---------------------------------------------------------------------------

mod m_leader_content_kind;
mod tolerance_frame_geometries;
pub use m_leader_content_kind::{
    MLeaderBlockContent, MLeaderContent, MLeaderContentKind, MLeaderToleranceContent,
    TOLERANCE_CELL_PADDING_FACTOR, TOLERANCE_CHAR_WIDTH_FACTOR, TOLERANCE_ROW_HEIGHT_FACTOR,
};
pub use tolerance_frame_geometries::{tolerance_frame_geometries, MLeaderCreateContent};
