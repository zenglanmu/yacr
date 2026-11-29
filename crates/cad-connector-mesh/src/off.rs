//! OFF (Object File Format) reader.
//!
//! ASCII only. The plain `OFF` and colour `COFF` variants are read; every other
//! OFF-family prefix (`NOFF`, `CNOFF`, `STOFF`, `4OFF`, ...) is refused by name
//! with [`ERR_VARIANT_REFUSED`] rather than falling through to a generic error.
//!
//! The layout is:
//!
//! ```text
//! OFF
//! numVertices numFaces numEdges
//! x y z [r g b [a]]                 (per vertex)
//! n i0 i1 ... i(n-1) [faceColour]   (per face)
//! ```
//!
//! `numEdges` is accepted and ignored (it is not per-face data this reader uses).
//! A face with `n > 3` is fan-triangulated and reported ([`DIAG_NGON_FAN`] +
//! `Partial`); `n < 3` is reported and skipped. Indices outside the declared
//! vertex count, non-finite coordinates, fewer lines than the declared counts and
//! trailing non-comment data are all [`CadError::CorruptData`], never a silent
//! partial success.

#![allow(unused_imports, unused_macros)]
use cad_connector_core::{
    compute_identity, ImportPhase, ImportProgress, ImportProgressSink, ImportRequest,
    ImportedDrawing, Importer, NoopProgress, OFF_FAMILY_PREFIXES,
};
use cad_domain::{CadError, CadResult, Point3};

use crate::{publish, Note, ParsedMesh};

mod diag_ngon_fan;
mod parse;
pub(crate) use diag_ngon_fan::{
    coordinate, decide_color, lines, malformed, parse_count, parse_variant, ColorDecision, OffLine,
    Variant,
};
pub use diag_ngon_fan::{
    OffImporter, DIAG_ALPHA_DROPPED, DIAG_COLORS_DROPPED, DIAG_DEGENERATE_TRIANGLE,
    DIAG_FACE_COLOR_NOT_IMPORTED, DIAG_FACE_TOO_FEW_VERTICES, DIAG_NGON_FAN, ERR_INDEX_RANGE,
    ERR_MALFORMED_HEADER, ERR_NON_ASCII, ERR_NON_FINITE, ERR_TRAILING_DATA, ERR_TRUNCATED,
    ERR_VARIANT_REFUSED, OFF_MESH_TYPE_KEY,
};
pub(crate) use parse::{is_zero_area, parse, push_triangle};
