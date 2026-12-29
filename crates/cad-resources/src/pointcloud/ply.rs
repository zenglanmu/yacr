//! Stanford PLY point-cloud decoding (ASCII and binary little/big endian).
//!
//! Faces and other non-vertex elements are skipped for a point-cloud decode;
//! detection only claims a PLY when the header has no non-zero `face` element.

use super::*;
include!("ply_format.rs");
include!("decode_ply.rs");
