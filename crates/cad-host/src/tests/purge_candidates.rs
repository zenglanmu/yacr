//! The purge-candidate host read and the named `PURGE` command at the host
//! boundary.
//!
//! The read answers the eight real categories (blocks, dimension styles,
//! groups, layers, linetypes, materials, multileader styles, text styles) with
//! the same eligibility rules `PURGE` itself uses and a stable order; no
//! document answers an empty list with revision 0.

use super::*;
use cad_app::PurgeTarget;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DimStyle, DrawingDatabase, DrawingDatabaseBuilder,
    GroupRow, GroupSeq, Layer, LayerAttributes, LineType, LinetypePattern, MLeaderStyle, Style,
};
use cad_domain::material::{Material, MaterialDocument, MaterialSeq};
include!("purge_candidates_chunks/purge_candidates.rs");
include!("purge_candidates_chunks/named_purge.rs");
