//! First-class MULTILEADER entity: the resolved style snapshot, the leader
//! roots/lines, the opaque `reserved` bag and the derived display geometry
//! (ADR 0019 decision C).
//!
//! [`MultiLeaderGeometry`] is the single builder of a multileader's display: it
//! is derived from `style + text + roots + lines` by
//! [`MultiLeaderGeometry::build_display`], and the only writers are
//! [`MultiLeaderGeometry::new`] / [`MultiLeaderGeometry::created`] (creation
//! path), [`MultiLeaderGeometry::created_with_options`] (the same creation rule
//! with the modelled creation options), [`MultiLeaderGeometry::from_import`]
//! (import path, which degrades honestly and never rejects),
//! [`MultiLeaderGeometry::transformed`] and [`MultiLeaderGeometry::with_text`]
//! (in-place annotation-text replacement for the text-edit channels). This
//! mirrors `HatchGeometry`, so a caller cannot store a display that disagrees
//! with the definition.
//!
//! The display derivation is a **verbatim move** of the pre-P7b importer's
//! `cad-connector-acadrust::dimension::multileader` synthesis: the same leader
//! paths (polyline or spline), the same arrowhead triangle, the same dogleg
//! formula and the same text placement. The acceptance for P7b-1 is display
//! equivalence with that `Compound` output, not a new rendering.

#![allow(unused_imports, unused_macros)]
use crate::dimension_synthesis::{
    add, arrowhead, is_finite_point, length, line_between, normalize, scale, sub,
};
use crate::multileader_angle::MLeaderTextAngle;
use crate::{
    CadError, CadResult, Point3, SemanticGeometry, StyleId, TextAlignH, TextAlignV, Transform3,
};

// The persisted restore constructor (ADR-0037 D8), split out for the code-size
// gate; a child module can reach the private fields without widening them.
mod persist;

// ---------------------------------------------------------------------------
// Enums mirrored from DXF (ADR 0019 C).
// ---------------------------------------------------------------------------

// The content kind and its per-kind payload live in `multileader_content.rs`
// (code-size gate); their display derivation is called from `build_display`
// below, so this module stays the one display owner.
pub use crate::multileader_content::{
    tolerance_frame_geometries, MLeaderBlockContent, MLeaderContent, MLeaderContentKind,
    MLeaderCreateContent, MLeaderToleranceContent, TOLERANCE_CELL_PADDING_FACTOR,
    TOLERANCE_CHAR_WIDTH_FACTOR, TOLERANCE_ROW_HEIGHT_FACTOR,
};

mod display_text_rotation;
mod m_leader_path_type;
mod new;
pub(crate) use display_text_rotation::{
    is_rigid, length3, path_geometry, plane_is_identity, rotation_delta,
};
pub use m_leader_path_type::{
    MLeaderBackground, MLeaderBreak, MLeaderColor, MLeaderColumns, MLeaderCreateOptions,
    MLeaderLine, MLeaderLineBreak, MLeaderLineExtras, MLeaderPathType, MLeaderReserved,
    MLeaderRoot, MLeaderRootExtras, MLeaderStyleValues, MLeaderText, MultiLeaderGeometry,
    MultiLeaderParts, PlaneFrame, CREATED_TEXT_ATTACHMENT_POINT, MAX_SPLINE_LEADER_POINTS,
};
