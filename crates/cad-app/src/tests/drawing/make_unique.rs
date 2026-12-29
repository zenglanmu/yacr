//! `MAKEUNIQUE` contract tests.
//!
//! Pins: exactly one model-space reference; the clone's fresh-id members keep
//! their geometry / layer / draw order and move into `SpaceId::Block(new)`;
//! nested references keep their existing block; only the selected reference is
//! retargeted and keeps transform/layer/draw order/instance attribute values;
//! one transaction / one undo step; and every named refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, DynamicBlockState,
    DynamicBlockVisibility, Layer, Layout,
};
use cad_domain::{AttributeValue, BlockId as DbBlockId, SpaceId as DbSpaceId, SubElementId};
include!("makeunique_clones.rs");
include!("makeunique_derived.rs");
