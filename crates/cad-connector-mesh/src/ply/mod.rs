//! PLY (Polygon File Format) 1.0 reader.
//!
//! The header grammar, scalar types and both binary endiannesses are handled
//! here directly. Property order is **not** assumed: every declared property of
//! `element vertex` is read in the declared order and `x`/`y`/`z`, the optional
//! `nx`/`ny`/`nz` normals and the optional `red,green,blue` / `r,g,b` colours
//! are selected by name. Unknown properties (and unknown elements) are consumed
//! with their exact declared width, which is what keeps a file with extra
//! attributes from silently shifting every later value.
//!
//! Strictness is deliberate:
//! * Unknown header directives, formats, scalar type names and malformed
//!   `property` lines are `CorruptData`, never guessed.
//! * Every declared element instance must be present in the payload. Running out
//!   of bytes names the element, instance and missing piece
//!   ([`ERR_TRUNCATED`]).
//! * Trailing non-whitespace bytes after the declared elements are rejected
//!   ([`ERR_TRAILING_BYTES`]).
//! * `x`/`y`/`z` must be finite; a non-finite coordinate cannot be repaired
//!   without inventing geometry.
//! * Faces with `n > 3` are fan-triangulated and reported ([`DIAG_NGON_FAN`] +
//!   `Partial`); `n < 3` is reported and skipped; degenerate triangles are
//!   dropped and reported.
//! * Declared vertex texture coordinates (`s`/`t`, `texture_u`/`texture_v`,
//!   `u`/`v`) are **not** imported — PLY carries no texture image bytes — and
//!   are reported ([`DIAG_TEXTURE_COORDS_NOT_IMPORTED`] + `Partial`) instead of
//!   disappearing as unknown properties (ADR-0038 D6).

#![allow(unused_imports, unused_macros)]
use cad_connector_core::{
    compute_identity, ImportPhase, ImportProgress, ImportProgressSink, ImportRequest,
    ImportedDrawing, Importer, NoopProgress,
};
use cad_domain::{CadError, CadResult};

use crate::publish;

mod parse;
pub(crate) use parse::parse;
mod as_f64;
mod diag_ngon_fan;
pub(crate) use as_f64::{
    ensure_element_fits, min_instance_width, parse_ascii_scalar, read_binary_scalar, read_instance,
    AsciiPayload, BinaryPayload, Payload, PropertyValue,
};
pub(crate) use diag_ngon_fan::{
    header_text, malformed, parse_header, Encoding, Header, HeaderElement, HeaderProperty,
    LineCursor, PropertyKind, ScalarType, ScalarValue,
};
pub use diag_ngon_fan::{
    PlyImporter, DIAG_COLORS_DROPPED, DIAG_DEGENERATE_TRIANGLE, DIAG_FACE_TOO_FEW_VERTICES,
    DIAG_NGON_FAN, DIAG_NORMALS_DROPPED, DIAG_TEXTURE_COORDS_NOT_IMPORTED, ERR_INDEX_RANGE,
    ERR_MALFORMED_HEADER, ERR_MISSING_END_HEADER, ERR_NON_FINITE, ERR_TRAILING_BYTES,
    ERR_TRUNCATED, ERR_UNSUPPORTED_FORMAT, ERR_UNSUPPORTED_PROPERTY_TYPE, PLY_MESH_TYPE_KEY,
};
