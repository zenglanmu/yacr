//! Point Cloud Library (PCD) decoding: `DATA ascii` and `DATA binary`.
//!
//! `binary_compressed` is explicitly refused as unsupported compression.

use super::*;
include!("pcd_type.rs");
include!("decode_pcd.rs");
